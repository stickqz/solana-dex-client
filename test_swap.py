#!/usr/bin/env python3
"""
Test script for DEX swap functionality
"""
import json
import socket
import time
import threading
import os


def load_env():
    """Load environment variables from .env file"""
    env_path = os.path.join(os.path.dirname(__file__), '.env')
    if os.path.exists(env_path):
        with open(env_path, 'r') as f:
            for line in f:
                line = line.strip()
                if line and not line.startswith('#') and '=' in line:
                    key, value = line.split('=', 1)
                    os.environ[key.strip()] = value.strip()

load_env()


def send_udp_message(message: dict, host: str = "127.0.0.1", port: int = 9875):
    """Send a UDP message to the DEX client"""
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        data = json.dumps(message).encode('utf-8')
        sock.sendto(data, (host, port))
        print(f"Sent: {json.dumps(message, indent=2)}")
    finally:
        sock.close()


def run_udp_client():
    """Send and receive UDP packets (instead of WebSocket)."""

    SERVER_IP = "127.0.0.1"   # Replace with your UDP server address
    SERVER_PORT = 9874        # Port where responses are sent
    BUFFER_SIZE = 4096

    # Create UDP socket and bind to the response port
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.bind(("127.0.0.1", SERVER_PORT))  # Bind to the port where responses are sent

    print("Listening for UDP responses on port {}...".format(SERVER_PORT))
    print("Socket bound to: 127.0.0.1:{}".format(SERVER_PORT))
    
    message_count = 0
    while True:
        try:
            data, addr = sock.recvfrom(BUFFER_SIZE)
            message_count += 1
            print(f"Received {len(data)} bytes from {addr}")
            try:
                msg = json.loads(data.decode())
                print(f"From {addr}: {json.dumps(msg, indent=4)}")
            except json.JSONDecodeError as e:
                print(f"JSON decode error: {e}")
                print(f"Raw string: {data.decode()}")
        except KeyboardInterrupt:
            print("\nStopping...")
            break

def test_solana_login():
    """Test Solana login with a private key from .env file"""
    print("\n=== Testing Solana Login ===")
    
    # Get private key from environment variable
    private_key = os.getenv("SOLANA_PRIVATE_KEY")
    if not private_key:
        raise ValueError("SOLANA_PRIVATE_KEY not found in .env file")
    
    message = {
        "op": "login",
        "data": {
            "udp_id": "test_solana_001",
            "chain": "solana",
            "account_name": "test_solana_account",
            "private_key": private_key
        }
    }
    
    send_udp_message(message)

def test_solana_meteora_swap():
    """Test Solana Meteora swap with WSOL/USDC pool"""
    print("\n=== Testing Solana Meteora Swap ===")
    print("Using Meteora WSOL/USDC pool: 8Pm2kZpnxD3hoMmt4bjStX2Pw2Z9abpbHzZxMPqxPmie")

    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_solana_001",
            "chain": "solana",
            "network": "mainnet",
            "account_name": "test_solana_account",
            "dex": "meteora",
            "input_mint": "So11111111111111111111111111111111111111112",  # WSOL
            "output_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", # USDC
            "amount": 1000,  # 0.000001 SOL
            "input_decimals": 9,
            "output_decimals": 6,
            "slippage_bps": 100,
            "pool_address": "Ft8FD9gg1TdawhWijNzdkpYTiVL8ETfY6gAwS24bwYio",  # Valid Meteora WSOL/USDC pool
            "is_a_to_b": True
        }
    }
    
    send_udp_message(message)

def test_solana_orca_swap():
    """Test Solana Orca swap"""
    print("\n=== Testing Solana Orca Swap ===")

    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_solana_001",
            "chain": "solana",
            "network": "devnet",
            "account_name": "test_solana_account",
            "dex": "orca",
            "input_mint": "So11111111111111111111111111111111111111112",  # SOL
            "output_mint": "BRjpCHtyQLNCo8gqRUr8jtdAj5AjPYQaoqbvcZiHok1k", # USDC
            "amount": 1000,  # 0.000001 SOL
            "input_decimals": 9,
            "output_decimals": 6,
            "slippage_bps": 100,
            "pool_address": "Bz7wxD47Y1pDQNAmT6SejSETj6o8SneWMUaFXERDB1fr",
            "is_a_to_b": True
        }
    }
    
    send_udp_message(message)

def test_solana_orca_swap2():
    """Test Solana Orca swap"""
    print("\n=== Testing Solana Orca Swap 2 ===")
    
    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_solana_001",
            "chain": "solana",
            "network": "devnet",
            "account_name": "test_solana_account",
            "dex": "orca",
            "input_mint": "BRjpCHtyQLNCo8gqRUr8jtdAj5AjPYQaoqbvcZiHok1k",  # SOL
            "output_mint": "So11111111111111111111111111111111111111112", # USDC
            "amount": 10000,  # 0.00001 USDC
            "input_decimals": 6,
            "output_decimals": 9,
            "slippage_bps": 100,
            "pool_address": "Bz7wxD47Y1pDQNAmT6SejSETj6o8SneWMUaFXERDB1fr",
            "is_a_to_b": False
        }
    }
    
    send_udp_message(message)

def test_ethereum_uniswap_swap():
    """Test Ethereum Uniswap swap"""
    print("\n=== Testing Ethereum Uniswap Swap ===")
    
    message = {
        "request_type": "swap",
        "udp_id": "test-swap-uniswap-001",
        "chain": "ethereum",
        "network": "sepolia",
        "account_name": "TestAccount",
        "dex": "uniswap",
        "input_mint": "0x0000000000000000000000000000000000000000",  # ETH
        "output_mint": "0xA0b86a33E6441b8C4C8C0E6c4B5b8c4C8C0E6c4B5", # USDC
        "amount": 1000000000000000,  # 0.001 ETH
        "input_decimals": 18,
        "output_decimals": 6,
        "slippage_bps": 150,
        "pool_address": "UNISWAP_POOL_ADDRESS_HERE",
        "is_a_to_b": True
    }
    
    send_udp_message(message)

def test_invalid_swap():
    """Test swap with invalid parameters"""
    print("\n=== Testing Invalid Swap Parameters ===")
    
    message = {
        "request_type": "swap",
        "udp_id": "test-swap-invalid-001",
        "chain": "solana",
        "network": "devnet",
        "account_name": "TestAccount",
        "dex": "orca",
        "input_mint": "invalid_mint_address",
        "output_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", # USDC
        "amount": 0,  # Invalid amount
        "input_decimals": 9,
        "output_decimals": 6,
        "slippage_bps": 100,
        "pool_address": "POOL_ADDRESS_HERE",
        "is_a_to_b": True
    }
    
    send_udp_message(message)

def test_unsupported_dex():
    """Test swap with unsupported DEX"""
    print("\n=== Testing Unsupported DEX ===")
    
    message = {
        "request_type": "swap",
        "udp_id": "test-swap-unsupported-001",
        "chain": "solana",
        "network": "devnet",
        "account_name": "TestAccount",
        "dex": "unsupported_dex",
        "input_mint": "So11111111111111111111111111111111111111112",  # SOL
        "output_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", # USDC
        "amount": 1000000,  # 0.001 SOL
        "input_decimals": 9,
        "output_decimals": 6,
        "slippage_bps": 100,
        "pool_address": "POOL_ADDRESS_HERE",
        "is_a_to_b": True
    }
    
    send_udp_message(message)


def test_sol_to_spl_no_wsol_account():
    """
    Test: SOL → SPL when no WSOL account exists
    Expected: Create WSOL → Transfer SOL → Sync → Swap → Close WSOL
    """
    print("\n=== Test: SOL → SPL (No WSOL Account) ===")
    
    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_sol_to_spl_no_wsol",
            "chain": "solana",
            "network": "mainnet",
            "account_name": "test_solana_account",
            "dex": "meteora",
            "input_mint": "So11111111111111111111111111111111111111112",  # WSOL
            "output_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",  # USDC
            "amount": 1000,  # 0.000001 SOL
            "input_decimals": 9,
            "output_decimals": 6,
            "slippage_bps": 100,
            "pool_address": "Ft8FD9gg1TdawhWijNzdkpYTiVL8ETfY6gAwS24bwYio",
            "is_a_to_b": True
        }
    }
    
    print("Steps: [Create WSOL] → [Transfer SOL] → [Sync] → [Swap WSOL→USDC] → [Close WSOL]")
    send_udp_message(message)


def test_spl_to_sol_no_wsol_account():
    """
    Test: SPL → SOL when no WSOL account exists
    Expected: Create WSOL → Swap → Close WSOL
    """
    print("\n=== Test: SPL → SOL (No WSOL Account) ===")
    
    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_spl_to_sol_no_wsol",
            "chain": "solana",
            "network": "mainnet",
            "account_name": "test_solana_account",
            "dex": "meteora",
            "input_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",  # USDC
            "output_mint": "So11111111111111111111111111111111111111112",  # WSOL
            "amount": 100,
            "input_decimals": 6,
            "output_decimals": 9,
            "slippage_bps": 100,
            "pool_address": "Ft8FD9gg1TdawhWijNzdkpYTiVL8ETfY6gAwS24bwYio",
            "is_a_to_b": False
        }
    }
    
    print("Steps: [Swap USDC→WSOL] → [Close WSOL Account]")
    print("Note: WSOL account will be created if needed, then closed to get SOL")
    send_udp_message(message)


def test_wsol_to_spl_exists():
    """
    Test: WSOL → SPL when WSOL account exists
    Expected: Just swap (no wrap/unwrap)
    """
    print("\n=== Test: WSOL → SPL (WSOL Account Exists) ===")
    
    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_wsol_to_spl_exists",
            "chain": "solana",
            "network": "mainnet",
            "account_name": "test_solana_account",
            "dex": "meteora",
            "input_mint": "So11111111111111111111111111111111111111112",  # WSOL
            "output_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",  # USDC
            "amount": 5000,
            "input_decimals": 9,
            "output_decimals": 6,
            "slippage_bps": 100,
            "pool_address": "Ft8FD9gg1TdawhWijNzdkpYTiVL8ETfY6gAwS24bwYio",
            "is_a_to_b": True
        }
    }
    
    print("Steps: [Swap WSOL→USDC only] (no wrap/unwrap)")
    send_udp_message(message)


def test_spl_to_wsol_exists():
    """
    Test: SPL → WSOL when WSOL account exists
    Expected: Swap then close WSOL
    """
    print("\n=== Test: SPL → WSOL (WSOL Account Exists) ===")
    
    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_spl_to_wsol_exists",
            "chain": "solana",
            "network": "mainnet",
            "account_name": "test_solana_account",
            "dex": "meteora",
            "input_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",  # USDC
            "output_mint": "So11111111111111111111111111111111111111112",  # WSOL
            "amount": 500,
            "input_decimals": 6,
            "output_decimals": 9,
            "slippage_bps": 100,
            "pool_address": "Ft8FD9gg1TdawhWijNzdkpYTiVL8ETfY6gAwS24bwYio",
            "is_a_to_b": False
        }
    }
    
    print("Steps: [Swap USDC→WSOL] → [Close WSOL]")
    send_udp_message(message)


def test_spl_to_spl_missing_output():
    """
    Test: SPL → SPL when output account doesn't exist
    Expected: Create output account then swap
    """
    print("\n=== Test: SPL → SPL (Output Account Missing) ===")
    
    message = {
        "op": "swap",
        "data": {
            "udp_id": "test_spl_to_spl_missing_output",
            "chain": "solana",
            "network": "mainnet",
            "account_name": "test_solana_account",
            "dex": "meteora",
            "input_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",  # USDC
            "output_mint": "Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB",  # USDT
            "amount": 100,
            "input_decimals": 6,
            "output_decimals": 6,
            "slippage_bps": 100,
            "pool_address": "GW27NDmFXdro5y3XD7FGHcp2KqxdxR5TbjD9zMjLdVus",  # USDC/USDT pool
            "is_a_to_b": False
        }
    }
    
    print("Steps: [Create USDT account] → [Swap USDC→USDT]")
    send_udp_message(message)


def main():
    """Run all tests - uncomment to run individual tests"""
    print("Starting DEX swap tests...")
    print("Make sure the DEX client is running on port 9875")
    
    # Start UDP client listener in a separate thread
    udp_thread = threading.Thread(target=run_udp_client, daemon=True)
    udp_thread.start()
    
    # Wait a moment for the client to be ready
    time.sleep(1)
    
    print("\n" + "="*70)
    print("TEST SUITE - Comment/Uncomment to run tests")
    print("="*70)
    
    # Login first
    print("\n[LOGIN] Logging in...")
    test_solana_login()
    time.sleep(2)

    # Orca TEST CASES
    # ========================================
    
    # test_solana_orca_swap()
    # time.sleep(3)
    
    # test_solana_orca_swap2()
    # time.sleep(3)

    # ========================================
    # Meteora TEST CASES
    # ========================================
    
    # Test 1: USDC → SOL (Receives WSOL, closes to get SOL) : referal = input token
    test_spl_to_sol_no_wsol_account()
    time.sleep(3)

    # Test 2: USDC → USDT (Creates USDT account if missing) referal = input token   / output token
    test_spl_to_spl_missing_output()
    time.sleep(3)

    # Test 3: SOL → SPL (if you have native SOL to swap) referal = output token
    test_sol_to_spl_no_wsol_account()
    time.sleep(3)

    # Keep the main thread alive to allow the UDP listener to continue
    try:
        while True:
            time.sleep(1)
    except KeyboardInterrupt:
        print("\nStopping...")

if __name__ == "__main__":
    main()
