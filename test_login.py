#!/usr/bin/env python3
"""
Test script for chain-specific login functionality
"""
import json
import socket
import time
import threading
import os

# Load environment variables from .env file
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

def test_ethereum_login():
    """Test Ethereum login with a sample private key"""
    print("\n=== Testing Ethereum Login ===")
    
    # This is a sample private key for testing
    sample_private_key = "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef"
    
    message = {
        "op": "login",
        "data": {
            "udp_id": "test_ethereum_001",
            "chain": "ethereum",
            "account_name": "test_ethereum_account",
            "private_key": sample_private_key
        }
    }
    
    send_udp_message(message)

def test_unsupported_chain():
    """Test login with an unsupported chain"""
    print("\n=== Testing Unsupported Chain ===")
    
    message = {
        "op": "login",
        "data": {
            "udp_id": "test_unsupported_001",
            "chain": "bitcoin",
            "account_name": "test_bitcoin_account",
            "private_key": "sample_key"
        }
    }
    
    send_udp_message(message)

def test_invalid_private_key():
    """Test login with an invalid private key"""
    print("\n=== Testing Invalid Private Key ===")
    
    message = {
        "op": "login",
        "data": {
            "udp_id": "test_invalid_001",
            "chain": "solana",
            "account_name": "test_invalid_account",
            "private_key": "invalid_key_format"
        }
    }
    
    send_udp_message(message)

def main():
    """Run all tests"""
    print("Starting chain-specific login tests...")
    print("Make sure the DEX client is running on port 9875")
    
    # Start UDP client listener in a separate thread
    udp_thread = threading.Thread(target=run_udp_client, daemon=True)
    udp_thread.start()
    
    # Wait a moment for the client to be ready
    time.sleep(1)
    
    # Run tests
    test_solana_login()
    time.sleep(2)
    
    # test_ethereum_login()
    # time.sleep(2)
    
    # test_unsupported_chain()
    # time.sleep(2)
    
    # test_invalid_private_key()
    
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
