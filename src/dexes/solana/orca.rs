#[cfg(feature = "orca")]
use orca_whirlpools::{
    swap_instructions, SwapType, set_whirlpools_config_address, WhirlpoolsConfigInput,
};
use solana_sdk::{
    pubkey::Pubkey, 
    signature::Keypair, 
    signer::Signer,
    transaction::Transaction,
};
use std::str::FromStr;
use crate::chains::solana::rpc_client::get_rpc_client;
use crate::chains::solana::blockhash_cache::get_blockhash_cache;
use crate::common::types::Network;
use spdlog::prelude::*;
use tokio::time::{timeout, Duration};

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
) -> anyhow::Result<Transaction> {
    // Parse addresses
    info!("Parsing pool address");
    let whirlpool_address = Pubkey::from_str(pool_address)
        .map_err(|e| anyhow::anyhow!("Invalid pool address: {}", e))?;
    
    let mint_address = Pubkey::from_str(input_mint)
    .map_err(|e| anyhow::anyhow!("Invalid input mint address: {}", e))?;

    // Set the Whirlpools configuration address for devnet
    info!("Setting whirlpools config");
    set_whirlpools_config_address(WhirlpoolsConfigInput::SolanaDevnet)
        .map_err(|e| anyhow::anyhow!("Failed to set whirlpools config: {}", e))?;

    // Get RPC client for devnet
    info!("Getting RPC client");
    let rpc = get_rpc_client(Network::Devnet);

    // Generate swap instructions using Orca SDK
    let swap_result = timeout(
        Duration::from_secs(5), // 5 second timeout
        swap_instructions(
            rpc,
            whirlpool_address,
            amount,
            mint_address,
            SwapType::ExactIn,
            Some(slippage_bps),
            Some(user_wallet.pubkey()),
        )
    ).await
    .map_err(|_| anyhow::anyhow!("Orca swap_instructions timed out after 5 seconds"))?
    .map_err(|e| anyhow::anyhow!("Failed to generate swap instructions: {}", e))?;

    println!("Quote estimated token out: {:?}", swap_result.quote);
    println!("Number of Instructions: {}", swap_result.instructions.len());

    // Get recent blockhash from cache (eliminates RPC call)
    let blockhash_cache = get_blockhash_cache(Network::Devnet);
    let recent_blockhash = blockhash_cache.get_blockhash()
        .map_err(|e| anyhow::anyhow!("Failed to get cached blockhash: {}", e))?;

    // Pre-allocate signers vector and collect all required signers
    let mut signers = Vec::with_capacity(1 + swap_result.additional_signers.len());
    signers.push(user_wallet);
    signers.extend(swap_result.additional_signers.iter());

    println!("Signing transaction with {} signers", signers.len());
    println!("Signers: user wallet + {} additional", swap_result.additional_signers.len());

    // Create and sign transaction
    let mut transaction = Transaction::new_with_payer(
        &swap_result.instructions,
        Some(&user_wallet.pubkey()),
    );
    transaction.message.recent_blockhash = recent_blockhash;
    transaction.sign(&signers, recent_blockhash);

    println!("Transaction created and signed successfully");

    Ok(transaction)
}