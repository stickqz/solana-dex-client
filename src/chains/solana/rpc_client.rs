use solana_client::nonblocking::rpc_client::RpcClient;
use once_cell::sync::Lazy;
use std::env;
use crate::common::types::Network;

pub static MAINNET_RPC: Lazy<RpcClient> = Lazy::new(|| {
    let url = env::var("SOLANA_MAINNET_RPC")
        .unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".to_string());
    RpcClient::new(url)
});

pub static DEVNET_RPC: Lazy<RpcClient> = Lazy::new(|| {
    let url = env::var("SOLANA_DEVNET_RPC")
        .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string());
    RpcClient::new(url)
});

pub fn get_rpc_client(network: Network) -> &'static RpcClient {
    match network {
        Network::Mainnet => &MAINNET_RPC,
        Network::Devnet => &DEVNET_RPC,
    }
}
