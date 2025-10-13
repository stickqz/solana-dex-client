use solana_sdk::{
    transaction::Transaction,
    instruction::Instruction,
    signature::{Keypair, Signer, Signature},
    hash::Hash,
};
use solana_client::nonblocking::rpc_client::RpcClient;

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

pub async fn send_transaction(
    client: &RpcClient,
    transaction: &Transaction,
) -> anyhow::Result<Signature> {
    client
        .send_and_confirm_transaction(transaction)
        .await
        .map_err(|e| anyhow::anyhow!("Transaction failed: {}", e))
}
