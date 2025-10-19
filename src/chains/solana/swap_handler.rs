use anyhow::Result;
use solana_sdk::signature::Keypair;
use crate::dexes::solana::{orca, pumpswap, meteora};
use crate::chains::solana::{rpc_client, transaction_builder};
use crate::common::types::Network;

pub async fn handle_solana_swap(
    dex: &str,
    network: Network,
    pool_address: &str,
    input_mint: &str,
    output_mint: &str,
    amount: u64,
    input_decimals: u8,
    output_decimals: u8,
    slippage_bps: u16,
    is_a_to_b: bool,
    user_wallet: &Keypair,
) -> Result<String> {
    // Get DEX-specific signed transaction
    let transaction = match dex {
        #[cfg(feature = "orca")]
        "orca" => orca::build_swap_instruction(
            pool_address,
            input_mint,
            output_mint,
            amount,
            input_decimals,
            output_decimals,
            slippage_bps,
            is_a_to_b,
            user_wallet,
        ).await?,
        #[cfg(feature = "pumpswap")]
        "pumpswap" => pumpswap::build_swap_instruction(
            pool_address,
            input_mint,
            output_mint,
            amount,
            input_decimals,
            output_decimals,
            slippage_bps,
            is_a_to_b,
            user_wallet,
        ).await?,
        #[cfg(feature = "meteora")]
        "meteora" => meteora::build_swap_instruction(
            pool_address,
            input_mint,
            output_mint,
            amount,
            input_decimals,
            output_decimals,
            slippage_bps,
            is_a_to_b,
            user_wallet,
            network,
        ).await?,
        _ => return Err(anyhow::anyhow!("Unsupported DEX: {}", dex)),
    };

    // Get RPC client for the network
    let client = rpc_client::get_rpc_client(network);
    
    // Send the signed transaction using fire-and-forget for HFT optimization
    let signature = transaction_builder::send_transaction_fast(
        client,
        &transaction
    ).await?;
    
    Ok(signature.to_string())
}