#!/usr/bin/env python3
"""
Test script for chain-specific logout functionality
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
    sock.settimeout(2)  # Optional: prevents blocking forever on recv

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

def test_solana_logout():
    """Test Solana logout"""
    print("\n=== Testing Solana Logout ===")
    
    message = {
        "op": "logout",
        "data": {
            "udp_id": "test_solana_001",
            "chain": "solana",
            "account_name": "test_solana_account"
        }
    }
    
    send_udp_message(message)

def test_ethereum_logout():
    """Test Ethereum logout"""
    print("\n=== Testing Ethereum Logout ===")
    
    message = {
        "op": "logout",
        "data": {
            "udp_id": "test_ethereum_logout_001",
            "chain": "ethereum",
            "account_name": "test_ethereum_account"
        }
    }
    
    send_udp_message(message)

def test_logout_nonexistent_account():
    """Test logout with a non-existent account"""
    print("\n=== Testing Logout with Non-existent Account ===")
    
    message = {
        "op": "logout",
        "data": {
            "udp_id": "test_nonexistent_001",
            "chain": "solana",
            "account_name": "nonexistent_account"
        }
    }
    
    send_udp_message(message)

def test_logout_unsupported_chain():
    """Test logout with an unsupported chain"""
    print("\n=== Testing Logout with Unsupported Chain ===")
    
    message = {
        "op": "logout",
        "data": {
            "udp_id": "test_unsupported_logout_001",
            "chain": "bitcoin",
            "account_name": "test_bitcoin_account"
        }
    }
    
    send_udp_message(message)

def test_logout_missing_account_name():
    """Test logout with missing account name"""
    print("\n=== Testing Logout with Missing Account Name ===")
    
    message = {
        "op": "logout",
        "data": {
            "udp_id": "test_missing_account_001",
            "chain": "solana"
        }
    }
    
    send_udp_message(message)

def test_logout_missing_chain():
    """Test logout with missing chain"""
    print("\n=== Testing Logout with Missing Chain ===")
    
    message = {
        "op": "logout",
        "data": {
            "udp_id": "test_missing_chain_001",
            "account_name": "test_account"
        }
    }
    
    send_udp_message(message)

def test_logout_all_accounts():
    """Test logout all accounts for a specific chain"""
    print("\n=== Testing Logout All Accounts ===")
    
    message = {
        "op": "logout",
        "data": {
            "udp_id": "test_logout_all_001",
            "chain": "solana",
            "logout_all": True
        }
    }
    
    send_udp_message(message)

def main():
    """Run all logout tests"""
    print("Starting chain-specific logout tests...")
    print("Make sure the DEX client is running on port 9875")
    
    # Start UDP client listener in a separate thread
    udp_thread = threading.Thread(target=run_udp_client, daemon=True)
    udp_thread.start()
    
    # Wait a moment for the client to be ready
    time.sleep(1)
    
    # Run tests
    test_solana_logout()
    time.sleep(2)
    
    # test_ethereum_logout()
    # time.sleep(2)
    
    # test_logout_nonexistent_account()
    # time.sleep(2)
    
    # test_logout_unsupported_chain()
    # time.sleep(2)
    
    # test_logout_missing_account_name()
    # time.sleep(2)
    
    # test_logout_missing_chain()
    # time.sleep(2)
    
    # test_logout_all_accounts()
    
    print("All logout messages sent.")
    print("Press Ctrl+C to stop listening for responses...")
    
    # Keep the main thread alive to allow the UDP listener to continue
    try:
        while True:
            time.sleep(1)
    except KeyboardInterrupt:
        print("\nStopping...")

if __name__ == "__main__":
    main()
