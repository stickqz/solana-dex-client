use tokio::net::UdpSocket;
use anyhow::{Result, anyhow};
use spdlog::prelude::*;

mod common;
mod core;
mod chains;
mod dexes;

use std::str::FromStr;
use common::constants::*;
use common::types::*;
use core::request_helpers::RequestMessage;
use core::response_helpers::*;
use chains::login::handle_chain_login;
use chains::swap_router::route_swap_by_chain;

#[tokio::main]
async fn main() -> Result<()> {
    core::logger::initialize_logger();
    dotenv::dotenv().ok();
    
    info!("Initializing Solana RPC clients and blockhash caches...");
    
    // Start blockhash cache refresh loops for both networks
    let _mainnet_cache_task = chains::solana::blockhash_cache::MAINNET_BLOCKHASH_CACHE.start_refresh_loop();
    let _devnet_cache_task = chains::solana::blockhash_cache::DEVNET_BLOCKHASH_CACHE.start_refresh_loop();
    
    // Test RPC connectivity with optimized clients
    let _ = chains::solana::rpc_client::MAINNET_RPC.get_latest_blockhash().await;
    let _ = chains::solana::rpc_client::DEVNET_RPC.get_latest_blockhash().await;
    
    info!("RPC clients and blockhash caches initialized");
    
    // Start order update service
    // tokio::spawn(async {
    //     if let Err(e) = core::order_updates::start_order_update_service().await {
    //         error!("Order update service error: {}", e);
    //     }
    // });
    
    let socket = UdpSocket::bind(format!("0.0.0.0:{}", REQUEST_LISTEN_PORT)).await?;
    let mut buf = [0; 4096];
    
    info!("DEX Client listening on port {}", REQUEST_LISTEN_PORT);
    
    loop {
        let (len, _addr) = socket.recv_from(&mut buf).await?;
        let data = buf[..len].to_vec();
        
        tokio::spawn(async move {
            if let Err(e) = handle_request(&data).await {
                error!("Request handling error: {}", e);
            }
        });
    }
}

async fn handle_request(data: &[u8]) -> Result<()> {
    info!("Received {} bytes of data", data.len());

    // Validate data size
    if data.len() > 4096 {
        return Err(anyhow::anyhow!("Request too large: {} bytes", data.len()));
    }
    
    // Validate UTF-8 before JSON parsing
    let data_str = std::str::from_utf8(data)
        .map_err(|e| anyhow::anyhow!("Invalid UTF-8: {}", e))?;

    info!("Parsing JSON: {}", data_str);

    let req: RequestMessage = serde_json::from_slice(data)?;

    println!("Received request: {:?}", req);
    
    match req {
        RequestMessage::Login { udp_id, chain, account_name, private_key } => {
            handle_login(udp_id, chain, account_name, private_key).await
        },
        RequestMessage::Logout { udp_id, chain, account_name } => {
            handle_logout(udp_id, chain, account_name).await
        },
        RequestMessage::Swap {
            udp_id, chain, network, account_name, dex,
            input_mint, output_mint, amount,
            input_decimals, output_decimals,
            slippage_bps, pool_address, is_a_to_b
        } => {
            handle_swap(
                udp_id, chain, network, account_name, dex,
                input_mint, output_mint, amount,
                input_decimals, output_decimals,
                slippage_bps, pool_address, is_a_to_b
            ).await
        },
    }
}

async fn handle_login(
    udp_id: String,
    chain: String,
    account_name: String,
    private_key: String,
) -> Result<()> {
    let result = handle_chain_login(&chain, &account_name, &private_key);
    let status = if result.success { "success" } else { "error" };
    let response = create_login_response(
        udp_id,
        chain,
        account_name,
        status,
        &result.message
    );
    info!("Login response: {:?}", response);
    send_json_response_udp(&response, "127.0.0.1", RESPONSE_UDP_PORT).await?;
    
    Ok(())
}

async fn handle_logout(
    udp_id: String,
    chain: String,
    account_name: String,
) -> Result<()> {
    // Remove wallet by account name - this will find and remove the correct login_id
    let removed = core::wallet_manager::remove_wallet_by_account(&account_name);
    
    let (status, message) = if removed {
        ("success", "Wallet removed successfully")
    } else {
        ("error", "Wallet not found")
    };
    
    let response = create_login_response(
        udp_id,
        chain,
        account_name,
        status,
        message
    );
    send_json_response_udp(&response, "127.0.0.1", RESPONSE_UDP_PORT).await?;
    Ok(())
}

async fn handle_swap(
    udp_id: String,
    chain: String,
    network: String,
    account_name: String,
    dex: String,
    input_mint: String,
    output_mint: String,
    amount: u64,
    input_decimals: u8,
    output_decimals: u8,
    slippage_bps: u16,
    pool_address: String,
    is_a_to_b: bool,
) -> Result<()> {
    // Get wallet by account name
    let (_, keypair) = core::wallet_manager::get_wallet_by_account(&account_name)
        .ok_or_else(|| anyhow!("Wallet not found. Please login first"))?;
    info!("Wallet retrieved successfully");

    // Parse chain and network
    let chain_enum = Chain::from_str(&chain)
        .map_err(|_| anyhow!("Invalid chain: {}", chain))?;
    let net = Network::from_str(&network)
        .ok_or_else(|| anyhow!("Invalid network: {}", network))?;
    info!("Chain and network parsed successfully");

    // Route swap to appropriate chain handler
    let signature = route_swap_by_chain(
        chain_enum,
        &dex,
        net,
        &pool_address,
        &input_mint,
        &output_mint,
        amount,
        input_decimals,
        output_decimals,
        slippage_bps,
        is_a_to_b,
        &keypair,
    ).await?;
    info!("route_swap_by_chain completed successfully");

    // Register transaction for monitoring
    // core::order_updates::register_transaction(
    //     signature.parse()?, // Convert string back to Signature
    //     net,
    //     account_name.clone(),
    //     dex.clone(),
    //     chain.clone(),
    // );

    let response = create_swap_response(
        udp_id,
        chain,
        account_name,
        dex,
        signature,
        "success",
        "Swap transaction submitted"
    );
    send_json_response_udp(&response, "127.0.0.1", RESPONSE_UDP_PORT).await?;

    Ok(())
}