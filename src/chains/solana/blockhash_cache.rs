use solana_sdk::hash::Hash;
use solana_client::nonblocking::rpc_client::RpcClient;
use once_cell::sync::Lazy;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tokio::time;
use spdlog::prelude::*;
use crate::common::types::Network;
use super::rpc_client::{MAINNET_RPC, DEVNET_RPC};

#[derive(Debug, Clone)]
struct CachedBlockhash {
    hash: Hash,
    timestamp: Instant,
}

impl CachedBlockhash {
    fn new(hash: Hash) -> Self {
        Self {
            hash,
            timestamp: Instant::now(),
        }
    }

    fn is_expired(&self) -> bool {
        // Blockhashes are valid for ~60 seconds, refresh every 30 seconds for safety
        self.timestamp.elapsed() > Duration::from_secs(30)
    }
}

pub struct BlockhashCache {
    cached_hash: Arc<RwLock<Option<CachedBlockhash>>>,
    rpc_client: &'static RpcClient,
    network: Network,
}

impl BlockhashCache {
    pub fn new(rpc_client: &'static RpcClient, network: Network) -> Self {
        Self {
            cached_hash: Arc::new(RwLock::new(None)),
            rpc_client,
            network,
        }
    }

    pub fn get_blockhash(&self) -> anyhow::Result<Hash> {
        let cache = self.cached_hash.read().unwrap();
        if let Some(cached) = cache.as_ref() {
            if !cached.is_expired() {
                return Ok(cached.hash);
            }
        }
        drop(cache);

        // Cache miss or expired, try to fetch synchronously
        // This is a fallback when the background refresh hasn't populated the cache yet
        let rpc_client = self.rpc_client;
        let rt = tokio::runtime::Handle::current();
        match std::thread::spawn(move || {
            rt.block_on(rpc_client.get_latest_blockhash())
        }).join() {
            Ok(Ok(hash)) => {
                // Update cache with the fetched hash
                let mut cache = self.cached_hash.write().unwrap();
                *cache = Some(CachedBlockhash::new(hash));
                Ok(hash)
            },
            Ok(Err(e)) => Err(anyhow::anyhow!("Failed to fetch blockhash: {}", e)),
            Err(_) => Err(anyhow::anyhow!("Failed to fetch blockhash: thread join error")),
        }
    }


    pub fn start_refresh_loop(&self) -> tokio::task::JoinHandle<()> {
        let cached_hash = Arc::clone(&self.cached_hash);
        let rpc_client = self.rpc_client;
        let network = self.network;

        tokio::spawn(async move {
            let mut interval = time::interval(Duration::from_millis(250)); // Refresh every 250ms
            interval.set_missed_tick_behavior(time::MissedTickBehavior::Skip);

            info!("Starting blockhash refresh loop for {:?}", network);

            loop {
                interval.tick().await;
                
                match rpc_client.get_latest_blockhash().await {
                    Ok(hash) => {
                        let mut cache = cached_hash.write().unwrap();
                        *cache = Some(CachedBlockhash::new(hash));
                        // trace!("Updated blockhash cache for {:?}: {}", network, hash);
                    }
                    Err(e) => {
                        error!("Failed to refresh blockhash for {:?}: {}", network, e);
                        // Continue trying, don't crash the refresh loop
                    }
                }
            }
        })
    }
}

// Global blockhash caches
pub static MAINNET_BLOCKHASH_CACHE: Lazy<BlockhashCache> = Lazy::new(|| {
    BlockhashCache::new(&MAINNET_RPC, Network::Mainnet)
});

pub static DEVNET_BLOCKHASH_CACHE: Lazy<BlockhashCache> = Lazy::new(|| {
    BlockhashCache::new(&DEVNET_RPC, Network::Devnet)
});

pub fn get_blockhash_cache(network: Network) -> &'static BlockhashCache {
    match network {
        Network::Mainnet => &MAINNET_BLOCKHASH_CACHE,
        Network::Devnet => &DEVNET_BLOCKHASH_CACHE,
    }
}
