use dashmap::DashMap;
use solana_sdk::signature::Keypair;
use once_cell::sync::Lazy;
use std::sync::Arc;

// Key: (login_id, account_name) - using u64 login IDs for better uniqueness
static WALLETS: Lazy<DashMap<(u64, String), Arc<Keypair>>> = Lazy::new(DashMap::new);

pub fn store_wallet(login_id: u64, account: String, keypair: Keypair) {
    WALLETS.insert((login_id, account), Arc::new(keypair));
}

pub fn get_wallet(login_id: u64, account: &str) -> Option<Arc<Keypair>> {
    WALLETS.get(&(login_id, account.to_string()))
        .map(|entry| entry.value().clone())
}

pub fn remove_wallet(login_id: u64, account: &str) {
    WALLETS.remove(&(login_id, account.to_string()));
}

// New function to remove wallet by account name only
pub fn remove_wallet_by_account(account: &str) -> bool {
    let account_str = account.to_string();
    
    // Find and remove the wallet entry for this account
    // Since each account should only have one active wallet, we can iterate and remove
    let mut removed = false;
    WALLETS.retain(|(_, stored_account), _| {
        if *stored_account == account_str {
            removed = true;
            false // Remove this entry
        } else {
            true // Keep this entry
        }
    });
    
    removed
}

// New function to get wallet by account name only (for cases where login_id is unknown)
pub fn get_wallet_by_account(account: &str) -> Option<(u64, Arc<Keypair>)> {
    let account_str = account.to_string();
    
    // Find the wallet entry for this account
    for entry in WALLETS.iter() {
        let ((login_id, stored_account), keypair) = entry.pair();
        if *stored_account == account_str {
            return Some((*login_id, keypair.clone()));
        }
    }
    
    None
}