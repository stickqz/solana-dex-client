use anyhow::Result;
use solana_sdk::{signature::Keypair, signer::Signer};
use crate::dexes::solana::{orca, pumpswap};
use crate::chains::solana::{rpc_client, transaction_builder};
use crate::common::types::Network;

pub async fn handle_solana_swap(
    dex: &str,
    network: Network,
    pool_address: &str,
    input_mint: &str,
    output_mint: &str,
    amount_in: u64,
    input_decimals: u8,
    output_decimals: u8,
    slippage_bps: u16,
    user_wallet: &Keypair,
) -> Result<String> {
    // Get DEX-specific signed transaction
    let transaction = match dex {
        #[cfg(feature = "orca")]
        "orca" => orca::build_swap_instruction(
            pool_address,
            input_mint,
            output_mint,
            amount_in,
            input_decimals,
            output_decimals,
            slippage_bps,
            user_wallet,
        ).await?,
        #[cfg(feature = "pumpswap")]
        "pumpswap" => pumpswap::build_swap_instruction(
            pool_address,
            input_mint,
            output_mint,
            amount_in,
            input_decimals,
            output_decimals,
            slippage_bps,
            user_wallet,
        ).await?,
        _ => return Err(anyhow::anyhow!("Unsupported DEX: {}", dex)),
    };

    // Get RPC client for the network
    let client = rpc_client::get_rpc_client(network);
    
    // Send the signed transaction
    let signature = transaction_builder::send_transaction(
        client,
        &transaction
    ).await?;
    
    Ok(signature.to_string())
}