#[cfg(feature = "meteora")]
use std::str::FromStr;
use spl_token;
use crate::common::types::Network;
use spdlog::prelude::*;
use tokio::time::{timeout, Duration};
use anchor_lang::prelude::*;
use rust_sdk::quote_exact_in::get_quote;
use solana_sdk::{
    pubkey::Pubkey, 
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
    instruction::{Instruction, AccountMeta},
};
use crate::chains::{
    solana::rpc_client::get_rpc_client,
    solana::blockhash_cache::get_blockhash_cache,
};
use cp_amm::{
    state::Pool,
    instructions::swap::SwapParameters2,
};


const METEORA_PROGRAM_ID: &str = "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG";
const POOL_AUTHORITY: &str = "HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC";
const WSOL_MINT: &str = "So11111111111111111111111111111111111111112";


#[derive(Debug, Clone, PartialEq)]
enum SwapType {
    SOLtoSPL,
    SPLtoSOL,
    SPLtoSPL,
}


/// Get WSOL mint as Pubkey (panics if invalid, but constant is valid)
fn wsol_mint() -> Pubkey {
    Pubkey::from_str(WSOL_MINT).expect("Invalid WSOL mint")
}


/// Parse mint from token account data (first 32 bytes)
fn parse_mint_from_account(account: &solana_sdk::account::Account) -> anyhow::Result<Pubkey> {
    if account.data.len() < 32 {
        return Err(anyhow::anyhow!("Account data too short to contain mint"));
    }
    Pubkey::try_from(&account.data[0..32])
        .map_err(|e| anyhow::anyhow!("Failed to parse mint: {}", e))
}


// ============================== Helper Functions ================================


// RPC helper: Get account with timeout and proper error handling
async fn rpc_get_account(
    pubkey: &Pubkey,
    network: Network,
    account_name: &str,
) -> anyhow::Result<Option<solana_sdk::account::Account>> {
    let rpc = get_rpc_client(network);
    
    match timeout(Duration::from_secs(5), rpc.get_account(pubkey)).await {
        Ok(Ok(account)) => Ok(Some(account)),
        Ok(Err(e)) => {
            if e.to_string().contains("AccountNotFound") {
                Ok(None)
            } else {
                Err(anyhow::anyhow!("Failed to get {} account: {}", account_name, e))
            }
        }
        Err(_) => Err(anyhow::anyhow!("Failed to get {} account: timeout", account_name)),
    }
}


// Helper to create ATA instruction
fn create_ata_instruction(
    user_wallet: &Keypair,
    ata: &Pubkey,
    mint: &Pubkey,
    token_program: &Pubkey,
) -> Instruction {
    Instruction {
        program_id: anchor_spl::associated_token::ID,
        accounts: vec![
            AccountMeta::new(user_wallet.pubkey(), true),
            AccountMeta::new(*ata, false),
            AccountMeta::new_readonly(user_wallet.pubkey(), false),
            AccountMeta::new_readonly(*mint, false),
            AccountMeta::new_readonly(solana_sdk::system_program::ID, false),
            AccountMeta::new_readonly(*token_program, false),
        ],
        data: vec![],
    }
}


// Create WSOL transfer and sync instructions
fn create_wsol_transfer_instructions(
    user_wallet: &Keypair,
    wsol_ata: &Pubkey,
    amount: u64,
) -> anyhow::Result<Vec<Instruction>> {
    let transfer_data = {
        let mut data = vec![2u8, 0u8, 0u8, 0u8]; // Transfer discriminator (u32=2)
        data.extend_from_slice(&amount.to_le_bytes());
        data
    };

    Ok(vec![
        Instruction {
            program_id: solana_sdk::system_program::ID,
            accounts: vec![
                AccountMeta::new(user_wallet.pubkey(), true),
                AccountMeta::new(*wsol_ata, false),
            ],
            data: transfer_data,
        },
        spl_token::instruction::sync_native(&spl_token::ID, wsol_ata)?,
    ])
}


async fn handle_wrap_sol(
    swap_type: &SwapType,
    user_wallet: &Keypair,
    amount: u64,
    network: Network,
) -> anyhow::Result<(Vec<Instruction>, bool)> {
    if !matches!(swap_type, SwapType::SOLtoSPL) {
        return Ok((Vec::new(), false));
    }
    
    let wsol_mint = wsol_mint();
    let wsol_ata = anchor_spl::associated_token::get_associated_token_address_with_program_id(
        &user_wallet.pubkey(),
        &wsol_mint,
        &spl_token::ID,
    );
    
    let wsol_account_exists = rpc_get_account(&wsol_ata, network, "WSOL").await?.is_some();
    let mut ixs = Vec::new();
    
    if !wsol_account_exists {
        info!("WSOL account does not exist, creating it");
        ixs.push(create_ata_instruction(user_wallet, &wsol_ata, &wsol_mint, &spl_token::ID));
        ixs.extend(create_wsol_transfer_instructions(user_wallet, &wsol_ata, amount)?);
        Ok((ixs, true))
    } else {
        info!("WSOL account already exists, only adding SOL transfer");
        ixs.extend(create_wsol_transfer_instructions(user_wallet, &wsol_ata, amount)?);
        Ok((ixs, false))
    }
}


fn build_meteora_swap_instruction(
    pool_pubkey: &Pubkey,
    pool_authority: &Pubkey,
    pool: &Pool,
    user_input_account: &Pubkey,
    user_output_account: &Pubkey,
    token_a_vault: &Pubkey,
    token_b_vault: &Pubkey,
    output_mint: &Pubkey,
    input_token_program: &Pubkey,
    output_token_program: &Pubkey,
    is_a_to_b: bool,
    amount: u64,
    minimum_amount_out: u64,
    meteora_program_id: &Pubkey,
    event_authority: &Pubkey,
    user_wallet: &Keypair,
) -> anyhow::Result<Instruction> {
    // Build instruction data with discriminator and swap parameters
    let mut ix_data = Vec::new();
    ix_data.extend_from_slice(&[0x41, 0x4b, 0x3f, 0x4c, 0xeb, 0x5b, 0x5b, 0x88]); // swap2 discriminator
    
    let swap_params = SwapParameters2 {
        amount_0: amount,              // Exact amount in
        amount_1: minimum_amount_out,  // Minimum amount out (slippage protection)
        swap_mode: 0,                  // SwapMode::ExactIn
    };
    ix_data.extend_from_slice(&swap_params.try_to_vec()?);
    
    // Determine referral token account for swap fees
    let referral_account_address = if is_a_to_b || *output_mint != wsol_mint() {
        *user_output_account
    } else {
        *user_input_account
    };
    
    // Determine token programs for pool tokens A and B
    let (token_a_program, token_b_program) = if is_a_to_b {
        (*input_token_program, *output_token_program)
    } else {
        (*output_token_program, *input_token_program)
    };
    
    // Build accounts list
    let accounts = vec![
        AccountMeta::new_readonly(*pool_authority, false),           // 0. pool_authority
        AccountMeta::new(*pool_pubkey, false),                       // 1. pool
        AccountMeta::new(*user_input_account, false),                // 2. input_token_account
        AccountMeta::new(*user_output_account, false),               // 3. output_token_account
        AccountMeta::new(*token_a_vault, false),                     // 4. token_a_vault
        AccountMeta::new(*token_b_vault, false),                     // 5. token_b_vault
        AccountMeta::new_readonly(pool.token_a_mint, false),         // 6. token_a_mint
        AccountMeta::new_readonly(pool.token_b_mint, false),         // 7. token_b_mint
        AccountMeta::new_readonly(user_wallet.pubkey(), true),       // 8. payer (signer)
        AccountMeta::new_readonly(token_a_program, false),           // 9. token_a_program
        AccountMeta::new_readonly(token_b_program, false),           // 10. token_b_program
        AccountMeta::new(referral_account_address, false),           // 11. referral_token_account (optional)
        AccountMeta::new_readonly(*event_authority, false),          // 12. event_authority
        AccountMeta::new_readonly(*meteora_program_id, false),       // 13. program
    ];
    
    let swap_ix = Instruction {
        program_id: *meteora_program_id,
        accounts: accounts,
        data: ix_data,
    };
    
    info!("Swap instruction created successfully with {} accounts", swap_ix.accounts.len());
    
    Ok(swap_ix)
}


async fn resolve_token_vaults(
    pool: &Pool,
    network: Network,
) -> anyhow::Result<(Pubkey, Pubkey)> {
    let mut token_a_vault = pool.token_a_vault;
    let mut token_b_vault = pool.token_b_vault;
    
    info!("Token vaults - A: {}, B: {}", token_a_vault, token_b_vault);
    
    let vault_a_account = rpc_get_account(&token_a_vault, network, "vault A")
        .await?
        .ok_or_else(|| anyhow::anyhow!("Vault A account not found"))?;
    
    let vault_b_account = rpc_get_account(&token_b_vault, network, "vault B")
        .await?
        .ok_or_else(|| anyhow::anyhow!("Vault B account not found"))?;
    
    let vault_a_mint = parse_mint_from_account(&vault_a_account)?;
    let vault_b_mint = parse_mint_from_account(&vault_b_account)?;
    
    info!("Vault A mint: {}, Pool A mint: {}", vault_a_mint, pool.token_a_mint);
    info!("Vault B mint: {}, Pool B mint: {}", vault_b_mint, pool.token_b_mint);
    
    // If vaults are swapped (vault A doesn't hold token A, but vault B does), swap them
    if vault_a_mint != pool.token_a_mint && vault_b_mint == pool.token_a_mint {
        info!("Vaults are swapped! Swapping token_a_vault and token_b_vault");
        std::mem::swap(&mut token_a_vault, &mut token_b_vault);
    }
    
    Ok((token_a_vault, token_b_vault))
}


async fn verify_sufficient_balance(
    user_input_account: &Pubkey,
    amount: u64,
    swap_type: &SwapType,
    network: Network,
) -> anyhow::Result<()> {
    if matches!(swap_type, SwapType::SOLtoSPL) {
        info!("Skipping balance check for SOL → SPL swap (wrap instructions will fund the account)");
        return Ok(());
    }
    
    match rpc_get_account(user_input_account, network, "input token").await? {
        Some(account) => {
            info!("Checking balance for amount {} in account: {}", amount, user_input_account);

            let current_balance = u64::from_le_bytes([
                account.data[64], account.data[65], account.data[66], account.data[67],
                account.data[68], account.data[69], account.data[70], account.data[71],
            ]);

            info!("Current balance: {}", current_balance);
            
            if current_balance < amount {
                return Err(anyhow::anyhow!(
                    "Insufficient balance. Required: {}, Available: {}", 
                    amount, current_balance
                ));
            }
            
            info!("Sufficient balance confirmed");
            Ok(())
        },
        None => {
            info!("Input token account will be created - balance check skipped");
            Ok(())
        }
    }
}


// Verify token account ownership and mint match expectations
fn verify_token_account(
    account: &solana_sdk::account::Account,
    expected_program: &Pubkey,
    expected_mint: &Pubkey,
    account_name: &str,
) -> anyhow::Result<()> {
    if account.owner != *expected_program {
        return Err(anyhow::anyhow!(
            "{} token account owned by wrong program. Expected: {}, Got: {}", 
            account_name, expected_program, account.owner
        ));
    }
    
    let account_mint = parse_mint_from_account(account)
        .map_err(|e| anyhow::anyhow!("Failed to parse {} account mint: {}", account_name, e))?;
    
    if account_mint != *expected_mint {
        return Err(anyhow::anyhow!(
            "{} token account has wrong mint. Expected: {}, Got: {}", 
            account_name, expected_mint, account_mint
        ));
    }
    
    info!("{} token account verified (mint: {})", account_name, account_mint);
    Ok(())
}

// Ensure token accounts exist and create them if they don't
async fn ensure_token_accounts_exist(
    user_wallet: &Keypair,
    user_input_account: &Pubkey,
    user_output_account: &Pubkey,
    input_mint: &Pubkey,
    output_mint: &Pubkey,
    input_token_program: &Pubkey,
    output_token_program: &Pubkey,
    swap_type: &SwapType,
    network: Network,
) -> anyhow::Result<Vec<Instruction>> {
    let mut ixs = Vec::new();
    
    // Handle input account
    if !matches!(swap_type, SwapType::SOLtoSPL) {
        info!("Checking if input token account exists: {}", user_input_account);
        
        match rpc_get_account(user_input_account, network, "input token").await? {
            Some(account) => {
                info!("Input token account exists");
                verify_token_account(&account, input_token_program, input_mint, "Input")?;
            },
            None => {
                info!("Input token account does not exist, creating: {}", user_input_account);
                ixs.push(create_ata_instruction(
                    user_wallet, user_input_account, input_mint, input_token_program
                ));
            }
        }
    } else {
        info!("Input account will be created by wrap instructions (SOLtoSPL swap) - skipping ATA creation");
    }
    
    // Handle output account
    info!("Checking if output token account exists: {}", user_output_account);
    match rpc_get_account(user_output_account, network, "output token").await? {
        Some(account) => {
            info!("Output token account exists");
            verify_token_account(&account, output_token_program, output_mint, "Output")?;
        },
        None => {
            info!("Output token account does not exist, creating: {}", user_output_account);
            ixs.push(create_ata_instruction(
                user_wallet, user_output_account, output_mint, output_token_program
            ));
        }
    }
    
    if !ixs.is_empty() {
        info!("ATA creation instructions added: {} instructions", ixs.len());
    }
    
    Ok(ixs)
}


async fn calculate_swap_quote(
    pool: &Pool,
    amount: u64,
    is_a_to_b: bool,
    slippage_bps: u16,
    network: Network,
) -> anyhow::Result<(u64, u64)> {
    let current_timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    let rpc = get_rpc_client(network);
    let current_slot = timeout(Duration::from_secs(5), rpc.get_slot())
        .await
        .map_err(|_| anyhow::anyhow!("Failed to get current slot: timeout"))?
        .map_err(|e| anyhow::anyhow!("Failed to get current slot: {}", e))?;
    
    let quote = get_quote(pool, current_timestamp, current_slot, amount, is_a_to_b, false)
        .map_err(|e| anyhow::anyhow!("Failed to get quote: {}", e))?;
    
    let minimum_amount_out = quote.output_amount * (10000 - slippage_bps as u64) / 10000;
    info!("Quote: {} out, min {} ({} bps slippage)", quote.output_amount, minimum_amount_out, slippage_bps);
    
    Ok((quote.output_amount, minimum_amount_out))
}


async fn validate_pool_and_parse(
    pool_address: &str,
    network: Network,
) -> anyhow::Result<(Pubkey, Pool, Pubkey, Pubkey)> {
    let pool_pubkey = Pubkey::from_str(pool_address)
        .map_err(|e| anyhow::anyhow!("Invalid pool address '{}': {}", pool_address, e))?;
    
    // Use longer timeout for pool validation
    let rpc = get_rpc_client(network);
    let account_info = timeout(
        Duration::from_secs(30),
        rpc.get_account(&pool_pubkey)
    ).await
    .map_err(|_| anyhow::anyhow!("Failed to get pool account: timeout"))?
    .map_err(|e| anyhow::anyhow!("Failed to get pool account: {}", e))?;
    
    let meteora_program_id = Pubkey::from_str(METEORA_PROGRAM_ID)
        .map_err(|e| anyhow::anyhow!("Failed to parse Meteora program ID: {}", e))?;
    
    if account_info.owner != meteora_program_id {
        return Err(anyhow::anyhow!("Account {} is not owned by Meteora program", pool_address));
    }

    let pool_authority = Pubkey::from_str(POOL_AUTHORITY)
        .map_err(|e| anyhow::anyhow!("Failed to parse pool authority: {}", e))?;
    
    if account_info.data.len() < 8 {
        return Err(anyhow::anyhow!("Pool account data too short"));
    }
    
    let pool_data = account_info.data[8..].to_vec();
    let pool = *bytemuck::from_bytes::<Pool>(&pool_data);
    
    Ok((pool_pubkey, pool, meteora_program_id, pool_authority))
}


async fn handle_unwrap_sol(
    user_wallet: &Keypair,
    input_mint: &str,
    output_mint: &str,
    _wsol_account_created: bool,
) -> anyhow::Result<Vec<Instruction>> {
    if input_mint != WSOL_MINT && output_mint != WSOL_MINT {
        return Ok(Vec::new());
    }
    
    let wsol_ata = anchor_spl::associated_token::get_associated_token_address_with_program_id(
        &user_wallet.pubkey(),
        &wsol_mint(),
        &spl_token::ID,
    );
    
    Ok(vec![spl_token::instruction::close_account(
        &spl_token::ID,
        &wsol_ata,
        &user_wallet.pubkey(),
        &user_wallet.pubkey(),
        &[],
    )?])
}


// =============================================================================

pub async fn build_swap_instruction(
    pool_address: &str,
    input_mint: &str,
    output_mint: &str,
    amount: u64,
    _input_decimals: u8,
    _output_decimals: u8,
    slippage_bps: u16,
    is_a_to_b: bool,
    user_wallet: &Keypair,
    network: Network,
) -> anyhow::Result<Transaction> {
    
    info!("Starting DAMM v2 Meteora swap for pool: {}", pool_address);

    // Detect swap type based on mint addresses
    let swap_type = match (input_mint == WSOL_MINT, output_mint == WSOL_MINT) {
        (true, _) => SwapType::SOLtoSPL,
        (_, true) => SwapType::SPLtoSOL,
        _ => SwapType::SPLtoSPL,
    };
    info!("Swap type: {:?}", swap_type);

    let (wrap_ixs, wsol_account_created) = handle_wrap_sol(&swap_type, user_wallet, amount, network).await?;
    
    let unwrap_ixs = handle_unwrap_sol(user_wallet, input_mint, output_mint, wsol_account_created).await?;

    let (pool_pubkey, pool, meteora_program_id, pool_authority) = 
        validate_pool_and_parse(pool_address, network).await?;
    
    let input_mint_pubkey = Pubkey::from_str(input_mint)
        .map_err(|e| anyhow::anyhow!("Invalid input mint address '{}': {}", input_mint, e))?;
    
    let output_mint_pubkey = Pubkey::from_str(output_mint)
        .map_err(|e| anyhow::anyhow!("Invalid output mint address '{}': {}", output_mint, e))?;
    
    // Get token programs from mint accounts
    let input_token_account = rpc_get_account(&input_mint_pubkey, network, "input mint").await?
        .ok_or_else(|| anyhow::anyhow!("Input mint account not found"))?;

    let output_token_account = rpc_get_account(&output_mint_pubkey, network, "output mint").await?
        .ok_or_else(|| anyhow::anyhow!("Output mint account not found"))?;
    
    let input_token_program = input_token_account.owner;
    let output_token_program = output_token_account.owner;
    
    // Derive user token accounts and event authority
    let user_input_token_account = anchor_spl::associated_token::get_associated_token_address_with_program_id(
        &user_wallet.pubkey(),
        &input_mint_pubkey,
        &input_token_program
    );
    
    let user_output_token_account = anchor_spl::associated_token::get_associated_token_address_with_program_id(
        &user_wallet.pubkey(),
        &output_mint_pubkey,
        &output_token_program
    );
    
    let (event_authority, _bump) = Pubkey::find_program_address(
        &[b"__event_authority" as &[u8]], 
        &meteora_program_id
    );
    
    let (_quote_output, minimum_amount_out) = 
        calculate_swap_quote(&pool, amount, is_a_to_b, slippage_bps, network).await?;
    
    let ata_ixs = ensure_token_accounts_exist(
        user_wallet,
        &user_input_token_account,
        &user_output_token_account,
        &input_mint_pubkey,
        &output_mint_pubkey,
        &input_token_program,
        &output_token_program,
        &swap_type,
        network,
    ).await?;

    verify_sufficient_balance(&user_input_token_account, amount, &swap_type, network).await?;
        
    let (token_a_vault, token_b_vault) = resolve_token_vaults(&pool, network).await?;
    
    let swap_ix = build_meteora_swap_instruction(
        &pool_pubkey,
        &pool_authority,
        &pool,
        &user_input_token_account,
        &user_output_token_account,
        &token_a_vault,
        &token_b_vault,
        &output_mint_pubkey,
        &input_token_program,
        &output_token_program,
        is_a_to_b,
        amount,
        minimum_amount_out,
        &meteora_program_id,
        &event_authority,
        user_wallet,
    )?;
    
    // Assemble and sign transaction
    let blockhash_cache = get_blockhash_cache(network);
    let recent_blockhash = blockhash_cache.get_blockhash()
        .map_err(|e| anyhow::anyhow!("Failed to get cached blockhash: {}", e))?;
    
    let wrap_count = wrap_ixs.len();
    let ata_count = ata_ixs.len();
    let unwrap_count = unwrap_ixs.len();
    
    let mut all_ixs = Vec::new();
    all_ixs.extend(wrap_ixs);
    all_ixs.extend(ata_ixs);
    all_ixs.push(swap_ix);
    all_ixs.extend(unwrap_ixs);
    
    info!("Transaction created with {} instructions (wrap: {}, ATA: {}, unwrap: {})", 
        all_ixs.len(), wrap_count, ata_count, unwrap_count
    );
    
    let mut transaction = Transaction::new_with_payer(
        &all_ixs,
        Some(&user_wallet.pubkey()),
    );
    transaction.message.recent_blockhash = recent_blockhash;
    transaction.sign(&[user_wallet], recent_blockhash);
    
    Ok(transaction)
}
