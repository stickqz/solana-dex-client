#!/usr/bin/env python3
"""
Test script for DEX swap functionality
"""
import json
import socket
import time
import threading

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
    sock.settimeout(10)  # Optional: prevents blocking forever on recv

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
    """Test Solana login with a sample private key"""
    print("\n=== Testing Solana Login ===")
    
    # This is a sample private key for testing - DO NOT USE IN PRODUCTION
    sample_private_key = "3EcT3wyguubQxZBLWPVZadAr6f33NmtJkr1EYrm58ZssVFa1kF1jW1frNCQvRCnyabYGNmzTNJ4Pze6zUuA7fZ7w"
    
    message = {
        "op": "login",
        "data": {
            "udp_id": "test_solana_001",
            "chain": "solana",
            "account_name": "test_solana_account",
            "private_key": sample_private_key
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
            "amount_in": 1000,  # 0.000001 SOL
            "input_decimals": 9,
            "output_decimals": 6,
            "slippage_bps": 100,
            "pool_address": "Bz7wxD47Y1pDQNAmT6SejSETj6o8SneWMUaFXERDB1fr"
        }
    }
    
    send_udp_message(message)

def test_solana_raydium_swap():
    """Test Solana Raydium swap"""
    print("\n=== Testing Solana Raydium Swap ===")
    
    message = {
        "request_type": "swap",
        "udp_id": "test-swap-raydium-001",
        "chain": "solana",
        "network": "devnet",
        "account_name": "TestAccount",
        "dex": "raydium",
        "input_mint": "So11111111111111111111111111111111111111112",  # SOL
        "output_mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", # USDC
        "amount_in": 2000000,  # 0.002 SOL
        "input_decimals": 9,
        "output_decimals": 6,
        "slippage_bps": 200,
        "pool_address": "RAYDIUM_POOL_ADDRESS_HERE"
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
        "amount_in": 1000000000000000,  # 0.001 ETH
        "input_decimals": 18,
        "output_decimals": 6,
        "slippage_bps": 150,
        "pool_address": "UNISWAP_POOL_ADDRESS_HERE"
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
        "amount_in": 0,  # Invalid amount
        "input_decimals": 9,
        "output_decimals": 6,
        "slippage_bps": 100,
        "pool_address": "POOL_ADDRESS_HERE"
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
        "amount_in": 1000000,  # 0.001 SOL
        "input_decimals": 9,
        "output_decimals": 6,
        "slippage_bps": 100,
        "pool_address": "POOL_ADDRESS_HERE"
    }
    
    send_udp_message(message)

def main():
    """Run all tests"""
    print("Starting DEX swap tests...")
    print("Make sure the DEX client is running on port 9876")
    
    # Start UDP client listener in a separate thread
    udp_thread = threading.Thread(target=run_udp_client, daemon=True)
    udp_thread.start()
    
    # Wait a moment for the client to be ready
    time.sleep(1)
    
    # Run tests
    test_solana_login()
    time.sleep(2)

    test_solana_orca_swap()
    time.sleep(2)
    
    # test_solana_raydium_swap()
    # time.sleep(2)
    
    # test_ethereum_uniswap_swap()
    # time.sleep(2)
    
    # test_invalid_swap()
    # time.sleep(2)
    
    # test_unsupported_dex()
    
    print("All messages sent.")
    print("Press Ctrl+C to stop listening for responses...")
    
    # Keep the main thread alive to allow the UDP listener to continue
    try:
        while True:
            time.sleep(1)
    except KeyboardInterrupt:
        print("\nStopping...")

if __name__ == "__main__":
    main()
