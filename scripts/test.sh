#!/bin/bash
# SafiGuard Contract Test Runner
# Usage: ./scripts/test.sh [contract-name]

set -euo pipefail

CONTRACT="${1:-all}"

echo "================================================"
echo "  SafiGuard Contract Tests"
echo "================================================"

if [[ "$CONTRACT" == "all" ]]; then
    echo "Running all contract tests..."
    cargo test --workspace
else
    echo "Running tests for $CONTRACT..."
    cargo test -p "safiguard-$CONTRACT"
fi

echo ""
echo "Running formatting check..."
cargo fmt --all -- --check

echo ""
echo "Running clippy lints..."
cargo clippy --workspace --all-targets -- -D warnings

echo ""
echo "================================================"
echo "  All checks passed!"
echo "================================================"
