# Meteora DAMM v2 Swap — Concise Guide

This summarizes how swaps are built and executed for Meteora DAMM v2.

## Swap Types
- **SOL → SPL (SOLtoSPL)**: Wrap SOL (transfer to WSOL ATA + SyncNative), then swap.
- **SPL → SOL (SPLtoSOL)**: Swap to WSOL, then unwrap (close WSOL ATA) to SOL.
- **SPL → SPL**: Direct token-to-token swap. Ensure ATAs.

Detection (inline):
```rust
let swap_type = match (input_mint == WSOL_MINT, output_mint == WSOL_MINT) {
    (true, _) => SwapType::SOLtoSPL,
    (_, true) => SwapType::SPLtoSOL,
    _ => SwapType::SPLtoSPL,
};
```

## Flow (build_swap_instruction)
1. Detect swap type.
2. Validate pool; parse `Pool` state; derive PDAs (pool authority, event authority).
3. Detect token programs (SPL vs Token-2022) from mint accounts.
4. Derive user ATAs for input/output mints.
5. Quote and slippage: compute `minimum_amount_out` from `get_quote()`.
6. Ensure ATAs (create if missing); verify ownership/mints.
7. Balance check (skip for SOL→SPL, wrapping funds the account).
8. Resolve token vaults; handle A/B vault swaps if needed.
9. Build Meteora swap instruction (`SwapParameters2`, discriminator for swap2).
10. Assemble and sign transaction in this order:
   - Wrap (if SOL→SPL) → Create ATAs → Swap → Unwrap (if SPL→SOL).

## Key Details
- **SyncNative**: Required after transferring SOL into the WSOL ATA so SPL balance reflects lamports.
- **Unwrap**: Close WSOL ATA to return SOL and reclaim rent.
- **Validation**: Check account owner program and mint; parse amounts from token account data.
- **Vaults**: Validate vault mints match pool; swap vault roles if pool layout is reversed.
- **Blockhash**: Use cached recent blockhash; sign with payer.

## Transaction Shape (SOL → USDC)
1) Create WSOL ATA (if needed)
2) Transfer SOL → WSOL ATA
3) SyncNative
4) Create USDC ATA (if needed)
5) Swap WSOL → USDC

## Constants
```rust
const METEORA_PROGRAM_ID: &str = "cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG";
const POOL_AUTHORITY: &str = "HLnpSz9h2S4hiLQ43rnSD9XkcUThA7B8hQMKmDaiTLcC";
const WSOL_MINT: &str = "So11111111111111111111111111111111111111112";
```

## References
- Meteora docs
- DAMM v2 repo
- SPL Token docs (WSOL/SyncNative)
- Solana docs
