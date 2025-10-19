# Rust DEX Client

A high-performance Rust-based decentralized exchange client.

## Features

- UDP-based request handling (port 9875)
- Hot wallet management (single key across all networks)
- Fire-and-forget transaction submission for minimal latency
- Background blockhash caching (eliminates 20-50ms RPC calls per transaction)
- Optimized RPC client with processed commitment level
- Transaction building, signing, and broadcasting via RPC
- Order update service monitoring transaction status (port 6500)
- Support for Orca and Pumpswap DEXes
- Global RPC client initialization from environment variables

## Performance Optimizations
- **Background Blockhash Caching**: Eliminates per-transaction RPC calls with 250ms refresh intervals
- **Fire-and-Forget Transactions**: No confirmation blocking, immediate submission
- **Processed Commitment Level**: Fastest response times from RPC nodes
- **HTTP/2 Connection Pooling**: Optimized connection reuse
- **Custom RPC Client**: 
- **Latency Reduction**: 
- **Throughput**: 
- **RPC Call Reduction**:

## Architecture

Following the patterns:

- **UDP Server**: Handles login, logout, and swap requests
- **Order Updates Service**: Monitors transaction signatures and broadcasts status updates
- **Modular Structure**: `core/`, `chains/`, `dexes/`, `common/`
- **Feature Flags**: Conditional compilation for DEXes (`orca`, `pumpswap`)
- **Hot Wallet Management**: Network-agnostic wallet storage
- **Background Services**: Blockhash cache refresh loops for both networks

## Configuration

Create a `.env` file with RPC endpoints:

```bash
# Solana RPC Endpoints
SOLANA_MAINNET_RPC=https://api.mainnet-beta.solana.com
SOLANA_DEVNET_RPC=https://api.devnet.solana.com
```

## Prerequisites

Ensure the Meteora DAMM v2 SDK is available as a sibling directory to this project. Your workspace should look like this:

```text
/home/you/projects/
  ├─ damm-v2/            # Meteora DAMM v2 SDK (this repo's dependency)
  └─ Solana-dex-bootcamp/ # This repo
```

If you don't have it locally:

```bash
cd /home/you/projects
git clone https://github.com/MeteoraAg/damm-v2.git damm-v2
```

The code expects `damm-v2/` to be a sibling of `Solana-dex-bootcamp/` for local development.

## Usage

### Build

```bash
cargo build
```

### Run

```bash
cargo run
```

The server will listen on port 9875 for UDP requests.

### Meteora Swap Examples (Mainnet)

Real transaction references for Meteora swaps:

- [2bNkdd9zdKQJvUGkhDKJeiqVeKB3E4MvLoFfy3MG916KikG9BEeWNsNBkFjKA5uaszY8uLAx2yfijLELYAXvhJoh](https://solscan.io/tx/2bNkdd9zdKQJvUGkhDKJeiqVeKB3E4MvLoFfy3MG916KikG9BEeWNsNBkFjKA5uaszY8uLAx2yfijLELYAXvhJoh)
- [4aHrJmXHfBsuszrySCKEUc7562LKBeEbjpmagq4qahw88J6Y27yAsXcsNCeXxN1rCTvaAkHVXXFJQ2YvZZqRvjBE](https://solscan.io/tx/4aHrJmXHfBsuszrySCKEUc7562LKBeEbjpmagq4qahw88J6Y27yAsXcsNCeXxN1rCTvaAkHVXXFJQ2YvZZqRvjBE)
- [31dvhCaP7dYjVP2LaWKcHb4qRnYsDKf27DomKsfkZqYZ5dk3jXi4Ni5vVpATk5mBcmaBttjbF7XQtu5yrFRXZnj](https://solscan.io/tx/31dvhCaP7dYjVP2LaWKcHb4qRnYsDKf27DomKsfkZqYZ5dk3jXi4Ni5vVpATk5mBcmaBttjbF7XQtu5yrFRXZnj)

## API

### Login Request

```json
{
  "op": "login",
  "data": {
    "udp_id": "test-login-1",
    "chain": "solana",
    "account_name": "TestAccount",
    "private_key": "YOUR_BASE58_PRIVATE_KEY"
  }
}
```

### Swap Request

```json
{
  "op": "swap",
  "data": {
    "udp_id": "test-swap-1",
    "chain": "solana",
    "network": "devnet",
    "account_name": "TestAccount",
    "dex": "orca",
    "input_mint": "So11111111111111111111111111111111111111112",
    "output_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
    "amount": 1000000,
    "input_decimals": 9,
    "output_decimals": 6,
    "slippage_bps": 100,
    "pool_address": "POOL_ADDRESS_HERE",
    "is_a_to_b": true
  }
}
```

### Logout Request

```json
{
  "op": "logout",
  "data": {
    "udp_id": "test-logout-1",
    "chain": "solana",
    "account_name": "TestAccount"
  }
}
```

## Testing

Use the provided Python test scripts:

```bash
python test_login.py
python test_swap.py
python test_logout.py
```

## Response Format

All responses include timestamps and are sent via UDP to port 9874.

### Login Response

```json
{
  "udp_id": "test-login-1",
  "data": {
    "response_type": "login",
    "chain": "solana",
    "account_name": "TestAccount",
    "status": "success",
    "message": "Wallet registered successfully",
    "timestamp": "2024-01-01T00:00:00Z"
  }
}
```

### Swap Response

```json
{
  "udp_id": "test-swap-1",
  "data": {
    "response_type": "swap",
    "chain": "solana",
    "account_name": "TestAccount",
    "dex": "orca",
    "status": "success",
    "signature": "TRANSACTION_SIGNATURE",
    "message": "Swap transaction submitted",
    "timestamp": "2024-01-01T00:00:00Z"
  }
}
```

## Order Updates

Transaction status updates are broadcast to port 6500:

```json
{
  "chain": "solana",
  "network": "devnet",
  "account_name": "TestAccount",
  "dex": "orca",
  "signature": "TRANSACTION_SIGNATURE",
  "status": "confirmed",
  "timestamp": "2024-01-01T00:00:00Z",
  "slot": 123456789
}
```

## DEX Support

Currently supports:
- **Orca**: Full implementation with Whirlpool SDK integration
- **Pumpswap**: Stub implementation (requires Pumpswap integration)

## Future Enhancements

- **Transaction Status Monitoring Service**: Async polling for transaction confirmations
- **Multiple RPC Failover**: Automatic failover across multiple RPC endpoints
- **Compute Unit Optimization**: Dynamic priority fee calculation for faster landing
- **WebSocket Subscriptions**: Real-time slot/blockhash updates instead of polling
- EVM chain support
- External signer/wallet connection
- Additional DEX integrations
- Enhanced error handling and logging
- Configuration management improvements