#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$ICRUSTMEM_VER1"
cargo fmt --all -- --check
cargo test --workspace --all-features
cargo test -p shop-canister --no-default-features
cargo test -p cdk-rsx-store --no-default-features
python3 tools/check-codec-contracts.py

python3 tools/check-rsx.py
python3 tools/check-wasm-contracts.py
