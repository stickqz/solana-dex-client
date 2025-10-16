use solana_sdk::{
    transaction::Transaction,
    instruction::Instruction,
    signature::{Keypair, Signer, Signature},
    hash::Hash,
};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_client::rpc_config::RpcSendTransactionConfig;
use solana_sdk::commitment_config::CommitmentLevel;

#[allow(dead_code)]
pub fn build_and_sign_transaction(
    instructions: Vec<Instruction>,
    payer: &Keypair,
    recent_blockhash: Hash,
) -> anyhow::Result<Transaction> {
    let mut tx = Transaction::new_with_payer(
        &instructions,
        Some(&payer.pubkey())
    );
    tx.sign(&[payer], recent_blockhash);
    Ok(tx)
}

#[allow(dead_code)]
pub async fn send_transaction(
    client: &RpcClient,
    transaction: &Transaction,
) -> anyhow::Result<Signature> {
    client
        .send_and_confirm_transaction(transaction)
        .await
        .map_err(|e| anyhow::anyhow!("Transaction failed: {}", e))
}

pub async fn send_transaction_fast(
    client: &RpcClient,
    transaction: &Transaction,
) -> anyhow::Result<Signature> {
    let config = RpcSendTransactionConfig {
        skip_preflight: false, // Keep preflight for safety
        preflight_commitment: Some(CommitmentLevel::Processed),
        ..Default::default()
    };
    
    client
        .send_transaction_with_config(transaction, config)
        .await
        .map_err(|e| anyhow::anyhow!("Transaction send failed: {}", e))
}
