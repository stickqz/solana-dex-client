use tokio::net::UdpSocket;
use solana_sdk::signature::Signature;
use std::sync::Arc;
use dashmap::DashMap;
use tokio::time::{sleep, Duration};
use serde::Serialize;
use chrono::Utc;

type PendingTransactions = Arc<DashMap<String, PendingTx>>;

#[derive(Clone)]
struct PendingTx {
    signature: Signature,
    network: crate::common::types::Network,
    account_name: String,
    dex: String,
    chain: String,
}

static PENDING_TXS: once_cell::sync::Lazy<PendingTransactions> = 
    once_cell::sync::Lazy::new(|| Arc::new(DashMap::new()));

#[derive(Serialize)]
pub struct OrderUpdate {
    pub chain: String,
    pub network: String,
    pub account_name: String,
    pub dex: String,
    pub signature: String,
    pub status: String,
    pub timestamp: String,
    pub slot: Option<u64>,
}

pub fn register_transaction(
    signature: Signature,
    network: crate::common::types::Network,
    account_name: String,
    dex: String,
    chain: String,
) {
    PENDING_TXS.insert(
        signature.to_string(),
        PendingTx {
            signature,
            network,
            account_name,
            dex,
            chain,
        },
    );
}

pub async fn start_order_update_service() -> Result<(), Box<dyn std::error::Error>> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    let socket = Arc::new(socket);
    
    loop {
        let pending: Vec<_> = PENDING_TXS.iter().map(|e| (e.key().clone(), e.value().clone())).collect();
        
        for (sig_str, tx_info) in pending {
            let socket = Arc::clone(&socket);
            
            tokio::spawn(async move {
                if let Err(e) = check_and_broadcast_status(
                    &tx_info,
                    &sig_str,
                    &socket
                ).await {
                    eprintln!("Error checking transaction status: {}", e);
                }
            });
        }
        
        sleep(Duration::from_secs(2)).await;
    }
}

async fn check_and_broadcast_status(
    tx_info: &PendingTx,
    sig_str: &str,
    socket: &Arc<UdpSocket>,
) -> Result<(), Box<dyn std::error::Error>> {
    let client = crate::chains::solana::rpc_client::get_rpc_client(tx_info.network);
    
    match client.get_signature_status(&tx_info.signature).await? {
        Some(result) => {
            let status = if result.is_ok() {
                "confirmed"
            } else {
                "failed"
            };
            
            let slot = client.get_slot().await.ok();
            
            let update = OrderUpdate {
                chain: tx_info.chain.clone(),
                network: format!("{:?}", tx_info.network).to_lowercase(),
                account_name: tx_info.account_name.clone(),
                dex: tx_info.dex.clone(),
                signature: sig_str.to_string(),
                status: status.to_string(),
                timestamp: Utc::now().to_rfc3339(),
                slot,
            };
            
            let json = serde_json::to_string(&update)?;
            socket.send_to(
                json.as_bytes(),
                format!("127.0.0.1:{}", crate::common::constants::ORDER_UPDATES_PORT)
            ).await?;
            
            // Remove from pending after confirmation/failure
            PENDING_TXS.remove(sig_str);
        }
        None => {
            // Still pending, check again next iteration
        }
    }
    
    Ok(())
}
