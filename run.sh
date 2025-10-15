#!/usr/bin/env bash
set -euo pipefail

# ————————————————————————————————————————————————————————————
# 1. Load .env
# ————————————————————————————————————————————————————————————
if [[ ! -f .env ]]; then
    if [[ -f .env.example ]]; then
        echo "Creating .env from .env.example..."
        cp .env.example .env
    else
        echo "Warning: Neither .env nor .env.example found; proceeding with defaults."
    fi
fi

if [[ -f .env ]]; then
    # export all variables in .env into this script's env
    set -a
    source .env
    set +a
else
    echo "Warning: .env file not found; proceeding with defaults."
fi

# ————————————————————————————————————————————————————————————
# 2. Gather features from .env
# ————————————————————————————————————————————————————————————
FEATURES=()

# DEX features
if [[ "${ENABLE_ORCA:-true}" == "true" ]]; then
    FEATURES+=("orca")
fi

if [[ "${ENABLE_PUMPSWAP:-true}" == "true" ]]; then
    FEATURES+=("pumpswap")
fi

# Add more DEX features here as you implement them:
# if [[ "${ENABLE_RAYDIUM:-false}" == "true" ]]; then
#     FEATURES+=("raydium")
# fi

# if [[ "${ENABLE_JUPITER:-false}" == "true" ]]; then
#     FEATURES+=("jupiter")
# fi

# Debug/Release features
if [[ "${ENABLE_DEBUG:-false}" == "true" ]]; then
    echo "Building in debug mode"
    BUILD_MODE=""
else
    echo "Building in release mode"
    BUILD_MODE="--release"
fi

# ————————————————————————————————————————————————————————————
# 3. Build + Run
# ————————————————————————————————————————————————————————————
FEATURES_CLI=""
if ((${#FEATURES[@]} > 0)); then
    # join with commas: orca,pumpswap
    FEATURES_CLI="--features $(
        IFS=,
        echo "${FEATURES[*]}"
    )"
    echo "Building with features: ${FEATURES[*]}"
else
    echo "Building with no extra features"
fi

# Set stack size environment variable
export RUST_MIN_STACK=16777216

# Build the project
echo "Building rust-dex-client..."
cargo build $FEATURES_CLI $BUILD_MODE

# Determine binary path based on build mode
if [[ "$BUILD_MODE" == "--release" ]]; then
    BINARY_PATH="./target/release/rust-dex-client"
else
    BINARY_PATH="./target/debug/rust-dex-client"
fi

# Run the binary with any passed arguments
echo "Running rust-dex-client..."
$BINARY_PATH $@