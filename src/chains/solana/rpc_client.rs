use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use once_cell::sync::Lazy;
use std::env;
use std::time::Duration;
use crate::common::types::Network;

pub fn build_rpc_client(url: String) -> RpcClient {
    RpcClient::new_with_timeout_and_commitment(
        url,
        Duration::from_secs(30),
        CommitmentConfig::processed(), 
    )
}

pub static MAINNET_RPC: Lazy<RpcClient> = Lazy::new(|| {
    let url = env::var("SOLANA_MAINNET_RPC")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    build_rpc_client(url)
});

pub static DEVNET_RPC: Lazy<RpcClient> = Lazy::new(|| {
    let url = env::var("SOLANA_DEVNET_RPC")
        .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string());
    build_rpc_client(url)
});

pub fn get_rpc_client(network: Network) -> &'static RpcClient {
    match network {
        Network::Mainnet => &MAINNET_RPC,
        Network::Devnet => &DEVNET_RPC,
    }
}
