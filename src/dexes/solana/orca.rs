#[cfg(feature = "orca")]
use orca_whirlpools::{
    set_whirlpools_config_address, WhirlpoolsConfigInput,
};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{
    pubkey::Pubkey, 
    signature::Keypair, 
    signer::Signer,
    transaction::Transaction,
};
use std::str::FromStr;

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
    println!("Orca swap not yet implemented");
    Err(anyhow::anyhow!("Orca swap not yet implemented"))
}