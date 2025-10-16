use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "op", content = "data")]
pub enum RequestMessage {
    #[serde(rename = "login")]
    Login {
        udp_id: String,
        chain: String,
        account_name: String,
        private_key: String,      // Base58 encoded (same for all networks)
    },
    
    #[serde(rename = "logout")]
    Logout {
        udp_id: String,
        chain: String,
        account_name: String,
    },
    
    #[serde(rename = "swap")]
    Swap {
        udp_id: String,
        chain: String,
        network: String,
        account_name: String,
        dex: String,
        input_mint: String,
        output_mint: String,
        amount: u64,
        input_decimals: u8,       // NEW: Input token decimals
        output_decimals: u8,      // NEW: Output token decimals
        slippage_bps: u16,
        pool_address: String,     // NEW: Pool address for swap
        is_a_to_b: bool,
    },
}
