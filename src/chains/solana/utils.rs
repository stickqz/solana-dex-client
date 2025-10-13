use solana_sdk::signature::Keypair;

pub fn parse_keypair_from_base58(private_key: &str) -> Result<Keypair, String> {
    // Keypair::from_base58_string can panic on invalid input, so we use a try-catch approach
    std::panic::catch_unwind(|| Keypair::from_base58_string(private_key))
        .map_err(|_| format!("Failed to parse keypair from base58: invalid format"))
}
