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
use solana_client::nonblocking::rpc_client::RpcClient;
use std::str::FromStr;
use crate::chains::solana::rpc_client::{get_rpc_client, DEVNET_RPC};
use crate::common::types::Network;
use spdlog::prelude::*;
use tokio::time::{timeout, Duration};

pub async fn build_swap_instruction(
    pool_address: &str,
    input_mint: &str,
    _output_mint: &str,
    amount_in: u64,
    _input_decimals: u8,
    _output_decimals: u8,
    slippage_bps: u16,
    user_wallet: &Keypair,
) -> anyhow::Result<Transaction> {
    // Set the Whirlpools configuration address for devnet
    info!("Setting whirlpools config");
    set_whirlpools_config_address(WhirlpoolsConfigInput::SolanaDevnet)
        .map_err(|e| anyhow::anyhow!("Failed to set whirlpools config: {}", e))?;

    // Get RPC client for devnet
    info!("Getting RPC client");
    let rpc = get_rpc_client(Network::Devnet);

    // Parse addresses
    info!("Parsing pool address");
    let whirlpool_address = Pubkey::from_str(pool_address)
        .map_err(|e| anyhow::anyhow!("Invalid pool address: {}", e))?;
    
    let mint_address = Pubkey::from_str(input_mint)
        .map_err(|e| anyhow::anyhow!("Invalid input mint address: {}", e))?;


    let pool_account = rpc.get_account(&whirlpool_address).await;
    info!("pool account: {:?}", pool_account);

    // Generate swap instructions using Orca SDK
    let swap_result = timeout(
        Duration::from_secs(10), // 10 second timeout
        swap_instructions(
            rpc,
            whirlpool_address,
            amount_in,
            mint_address,
            SwapType::ExactIn,
            Some(slippage_bps),
            Some(user_wallet.pubkey()),
        )
    ).await
    .map_err(|_| anyhow::anyhow!("Orca swap_instructions timed out after 10 seconds"))?
    .map_err(|e| anyhow::anyhow!("Failed to generate swap instructions: {}", e))?;

    println!("Quote estimated token out: {:?}", swap_result.quote);
    println!("Number of Instructions: {}", swap_result.instructions.len());

    // Get recent blockhash
    let recent_blockhash = rpc.get_latest_blockhash()
        .await
        .map_err(|e| anyhow::anyhow!("Failed to get recent blockhash: {}", e))?;

    // Create transaction with swap instructions
    let mut transaction = Transaction::new_with_payer(
        &swap_result.instructions,
        Some(&user_wallet.pubkey()),
    );
    transaction.message.recent_blockhash = recent_blockhash;

    // Collect all required signers
    let mut signers = vec![user_wallet];
    
    // Add additional signers from the swap result
    let additional_signer_refs: Vec<&Keypair> = swap_result.additional_signers.iter().collect();
    signers.extend(additional_signer_refs);

    println!("Signing transaction with {} signers", signers.len());
    println!("Signers: user wallet + {} additional", swap_result.additional_signers.len());

    // Sign the transaction with all required signers
    transaction.sign(&signers, recent_blockhash);

    println!("Transaction created and signed successfully");
    
    Ok(transaction)
}