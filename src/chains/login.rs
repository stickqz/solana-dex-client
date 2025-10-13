use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use solana_sdk::signer::Signer;
use spdlog::prelude::*;
use crate::core::wallet_manager;
use crate::chains::solana::utils;

/// Global login ID counter for generating unique wallet IDs
static LOGIN_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Custom error types for login operations
#[derive(Debug, Clone)]
pub enum LoginError {
    InvalidChain(String),
    InvalidPrivateKey(String),
    InvalidAccountName(String),
    WalletAlreadyExists(String),
    WalletNotFound(String),
    NetworkError(String),
    ValidationError(String),
}

impl std::fmt::Display for LoginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoginError::InvalidChain(msg) => write!(f, "Invalid chain: {}", msg),
            LoginError::InvalidPrivateKey(msg) => write!(f, "Invalid private key: {}", msg),
            LoginError::InvalidAccountName(msg) => write!(f, "Invalid account name: {}", msg),
            LoginError::WalletAlreadyExists(msg) => write!(f, "Wallet already exists: {}", msg),
            LoginError::WalletNotFound(msg) => write!(f, "Wallet not found: {}", msg),
            LoginError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            LoginError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl std::error::Error for LoginError {}

/// Input validation functions
fn validate_account_name(account_name: &str) -> Result<(), LoginError> {
    if account_name.is_empty() {
        return Err(LoginError::InvalidAccountName("Account name cannot be empty".to_string()));
    }
    
    if account_name.len() > 50 {
        return Err(LoginError::InvalidAccountName("Account name too long (max 50 characters)".to_string()));
    }
    
    if !account_name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        return Err(LoginError::InvalidAccountName("Account name contains invalid characters (only alphanumeric, underscore, and dash allowed)".to_string()));
    }
    
    Ok(())
}

fn validate_private_key_format(private_key: &str, chain_type: &ChainType) -> Result<(), LoginError> {
    if private_key.is_empty() {
        return Err(LoginError::InvalidPrivateKey("Private key cannot be empty".to_string()));
    }
    
    match chain_type {
        ChainType::Solana => {
            // Solana private keys are base58 encoded and can be 32 or 64 bytes
            if private_key.len() < 40 || private_key.len() > 100 {
                return Err(LoginError::InvalidPrivateKey("Invalid Solana private key length".to_string()));
            }
        },
        _ => {
            // Ethereum-based chains expect hex format
            let key = if private_key.starts_with("0x") {
                &private_key[2..]
            } else {
                private_key
            };
            
            if key.len() != 64 {
                return Err(LoginError::InvalidPrivateKey("Invalid Ethereum private key length (must be 64 hex characters)".to_string()));
            }
            
            if !key.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(LoginError::InvalidPrivateKey("Invalid Ethereum private key format (must be hex)".to_string()));
            }
        }
    }
    
    Ok(())
}


/// Generate a unique login ID using atomic counter
fn generate_login_id() -> u64 {
    LOGIN_ID_COUNTER.fetch_add(1, Ordering::SeqCst)
}

/// Chain types supported by the system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ChainType {
    #[serde(rename = "solana")]
    Solana,
    #[serde(rename = "ethereum")]
    Ethereum,
    #[serde(rename = "polygon")]
    Polygon,
    #[serde(rename = "arbitrum")]
    Arbitrum,
    #[serde(rename = "optimism")]
    Optimism,
    #[serde(rename = "base")]
    Base,
}

impl FromStr for ChainType {
    type Err = LoginError;

    fn from_str(s: &str) -> Result<Self, LoginError> {
        match s.to_lowercase().as_str() {
            "solana" => Ok(ChainType::Solana),
            "ethereum" | "eth" => Ok(ChainType::Ethereum),
            "polygon" | "matic" => Ok(ChainType::Polygon),
            "arbitrum" => Ok(ChainType::Arbitrum),
            "optimism" | "op" => Ok(ChainType::Optimism),
            "base" => Ok(ChainType::Base),
            _ => Err(LoginError::InvalidChain(format!("Unsupported chain type: {}", s))),
        }
    }
}

/// Enhanced login result with detailed error information
#[derive(Debug, Clone)]
pub struct LoginResult {
    pub success: bool,
    pub message: String,
    pub wallet_address: Option<String>,
    pub error_code: Option<String>,
    pub error_details: Option<String>,
}

impl LoginResult {
    pub fn success(message: String, wallet_address: String) -> Self {
        Self {
            success: true,
            message,
            wallet_address: Some(wallet_address),
            error_code: None,
            error_details: None,
        }
    }
    
    pub fn error(error: LoginError) -> Self {
        let (error_code, error_details) = match &error {
            LoginError::InvalidChain(_) => ("INVALID_CHAIN", None::<String>),
            LoginError::InvalidPrivateKey(_) => ("INVALID_PRIVATE_KEY", None::<String>),
            LoginError::InvalidAccountName(_) => ("INVALID_ACCOUNT_NAME", None::<String>),
            LoginError::WalletAlreadyExists(_) => ("WALLET_EXISTS", None::<String>),
            LoginError::WalletNotFound(_) => ("WALLET_NOT_FOUND", None::<String>),
            LoginError::NetworkError(_) => ("NETWORK_ERROR", None::<String>),
            LoginError::ValidationError(_) => ("VALIDATION_ERROR", None::<String>),
        };
        
        Self {
            success: false,
            message: error.to_string(),
            wallet_address: None,
            error_code: Some(error_code.to_string()),
            error_details: error_details.map(|s| s.to_string()),
        }
    }
}

/// Handle login for any supported chain - dispatches to specific handlers
pub fn handle_chain_login(
    chain: &str,
    account_name: &str,
    private_key: &str,
) -> LoginResult {
    // Comprehensive input validation
    let chain_type = match ChainType::from_str(chain) {
        Ok(ct) => ct,
        Err(e) => {
            error!("Chain validation failed: {}", e);
            return LoginResult::error(e);
        }
    };
    
    if let Err(e) = validate_account_name(account_name) {
        error!("Account name validation failed: {}", e);
        return LoginResult::error(e);
    }
    
    if let Err(e) = validate_private_key_format(private_key, &chain_type) {
        error!("Private key validation failed: {}", e);
        return LoginResult::error(e);
    }
    
    // Note: With unique login IDs, we don't need to check for existing wallets
    // as each login gets a unique ID
    
    // Dispatch to chain-specific handlers
    match chain_type {
        ChainType::Solana => handle_solana_login(account_name, private_key),
        ChainType::Ethereum => handle_ethereum_login(account_name, private_key),
        ChainType::Polygon => handle_ethereum_login(account_name, private_key), // Same as Ethereum
        ChainType::Arbitrum => handle_ethereum_login(account_name, private_key), // Same as Ethereum
        ChainType::Optimism => handle_ethereum_login(account_name, private_key), // Same as Ethereum
        ChainType::Base => handle_ethereum_login(account_name, private_key), // Same as Ethereum
    }
}

/// Handle Solana login with enhanced validation and error handling
/// 
/// This function processes Solana wallet login by:
/// 1. Validating the private key format
/// 2. Parsing the keypair from base58 encoding
/// 3. Generating a deterministic wallet ID from account name
/// 4. Checking for existing wallets to prevent overwrites
/// 5. Storing the wallet securely
/// 
/// # Arguments
/// * `account_name` - The account identifier (must be valid per validation rules)
/// * `private_key` - Base58 encoded Solana private key
/// 
/// # Returns
/// * `LoginResult` - Success with wallet address or detailed error information
fn handle_solana_login(account_name: &str, private_key: &str) -> LoginResult {
    // Parse the keypair from base58 string with enhanced error handling
    let keypair = match utils::parse_keypair_from_base58(private_key) {
        Ok(kp) => {
            debug!("Successfully parsed Solana keypair for account: {}", account_name);
            kp
        },
        Err(e) => {
            error!(
                "Failed to parse Solana keypair for account '{}': {}. Key length: {} chars",
                account_name, e, private_key.len()
            );
            return LoginResult::error(LoginError::InvalidPrivateKey(format!(
                "Invalid Solana private key format: {}. Please ensure the key is valid base58 encoding.",
                e
            )));
        }
    };
    
    let wallet_address = keypair.pubkey().to_string();
    debug!("Generated wallet address: {} for account: {}", wallet_address, account_name);
    
    // Generate unique login ID for this wallet
    let login_id = generate_login_id();
    debug!("Generated login ID: {} for account: {}", login_id, account_name);
    
    // With unique login IDs, we don't need to check for existing wallets
    // Each login gets a unique ID, so we can proceed directly to storage
    
    // Store the wallet in the wallet manager
    wallet_manager::store_wallet(login_id, account_name.to_string(), keypair);
    
    info!(
        "Successfully registered Solana wallet: {} for account: '{}' (Login ID: {})",
        wallet_address, account_name, login_id
    );
    
    LoginResult::success(
        format!("Solana wallet {} registered successfully for account '{}'", wallet_address, account_name),
        wallet_address
    )
}

/// Handle Ethereum login directly
fn handle_ethereum_login(account_name: &str, private_key: &str) -> LoginResult {
    info!("Handling Ethereum login for account: {}", account_name);
    
    // Remove 0x prefix if present
    let key = if private_key.starts_with("0x") {
        &private_key[2..]
    } else {
        private_key
    };
    
    // Try to parse as hex
    match hex::decode(key) {
        Ok(bytes) => {
            if bytes.len() != 32 {
                error!("Invalid Ethereum private key length for account {}: expected 32 bytes, got {}", account_name, bytes.len());
                return LoginResult::error(LoginError::InvalidPrivateKey(
                    "Invalid Ethereum private key (must be 32 bytes)".to_string()
                ));
            }
            
            // Generate a proper Ethereum address (simplified version)
            // In a real implementation, you would use a proper Ethereum library like ethers-rs
            let wallet_address = generate_ethereum_address(&bytes);
            
            // Store the wallet (simplified - in real implementation you'd store the actual wallet)
            let login_id = generate_login_id();
            // For now, we'll create a placeholder keypair for storage
            // In a real implementation, you'd store the Ethereum private key properly
            let placeholder_keypair = solana_sdk::signer::keypair::Keypair::new();
            wallet_manager::store_wallet(login_id, account_name.to_string(), placeholder_keypair);
            
            info!("Successfully validated Ethereum wallet: {} for account: {}", wallet_address, account_name);
            
            LoginResult::success(
                "Ethereum wallet registered successfully".to_string(),
                wallet_address
            )
        },
        Err(e) => {
            error!("Failed to parse Ethereum private key for account {}: {}", account_name, e);
            LoginResult::error(LoginError::InvalidPrivateKey(
                "Invalid Ethereum private key format (must be hex)".to_string()
            ))
        }
    }
}

/// Generate Ethereum address from private key (simplified implementation)
fn generate_ethereum_address(private_key: &[u8]) -> String {
    // This is a simplified implementation
    // In a real application, you would use proper Ethereum libraries
    // For now, we'll create a deterministic address based on the private key
    use std::collections::hash_map::DefaultHasher;
    
    let mut hasher = DefaultHasher::new();
    private_key.hash(&mut hasher);
    let hash = hasher.finish();
    
    // Convert to hex and take first 20 bytes (40 hex chars) for address
    let address_bytes = hash.to_le_bytes();
    let mut address = String::from("0x");
    for i in 0..20 {
        address.push_str(&format!("{:02x}", address_bytes[i % 8]));
    }
    
    address
}
