#!/bin/bash
# SafiGuard Contract Deployment Script
# Usage: ./scripts/deploy.sh [testnet|mainnet]

set -euo pipefail

NETWORK="${1:-testnet}"
DEPLOYER_IDENTITY="safiguard-deployer"

echo "================================================"
echo "  SafiGuard Contract Deployment"
echo "  Network: $NETWORK"
echo "================================================"

# Validate network
if [[ "$NETWORK" != "testnet" && "$NETWORK" != "mainnet" ]]; then
    echo "Error: Invalid network. Use 'testnet' or 'mainnet'"
    exit 1
fi

# Set network RPC URL
if [[ "$NETWORK" == "testnet" ]]; then
    RPC_URL="https://soroban-testnet.stellar.org"
    NETWORK_PASSPHRASE="Test SDF Network ; September 2015"
else
    RPC_URL="https://soroban-rpc.mainnet.stellar.gateway.fm"
    NETWORK_PASSPHRASE="Public Global Stellar Network ; September 2015"
fi

echo ""
echo "Step 1: Building contracts..."
cargo build --release --target wasm32-unknown-unknown

echo ""
echo "Step 2: Optimizing WASM binaries..."
for contract in weather-policy risk-pool payout-engine oracle-consumer governance; do
    echo "  Optimizing $contract..."
    stellar contract optimize \
        --wasm "target/wasm32-unknown-unknown/release/safiguard_${contract//-/_}.wasm"
done

echo ""
echo "Step 3: Deploying contracts..."

# Deploy each contract and capture the contract ID
declare -A CONTRACT_IDS

for contract in weather-policy risk-pool payout-engine oracle-consumer governance; do
    echo "  Deploying $contract..."
    CONTRACT_IDS[$contract]=$(stellar contract deploy \
        --wasm "target/wasm32-unknown-unknown/release/safiguard_${contract//-/_}.optimized.wasm" \
        --source "$DEPLOYER_IDENTITY" \
        --network "$NETWORK" 2>&1)
    echo "  Deployed: ${CONTRACT_IDS[$contract]}"
done

echo ""
echo "Step 4: Writing deployment manifest..."
cat > "deployments/${NETWORK}-$(date +%Y%m%d-%H%M%S).json" << EOF
{
  "network": "$NETWORK",
  "rpc_url": "$RPC_URL",
  "deployed_at": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "contracts": {
    "weather_policy": "${CONTRACT_IDS[weather-policy]}",
    "risk_pool": "${CONTRACT_IDS[risk-pool]}",
    "payout_engine": "${CONTRACT_IDS[payout-engine]}",
    "oracle_consumer": "${CONTRACT_IDS[oracle-consumer]}",
    "governance": "${CONTRACT_IDS[governance]}"
  }
}
EOF

echo ""
echo "================================================"
echo "  Deployment Complete!"
echo "================================================"
echo ""
echo "Contract IDs:"
for contract in weather-policy risk-pool payout-engine oracle-consumer governance; do
    echo "  $contract: ${CONTRACT_IDS[$contract]}"
done
