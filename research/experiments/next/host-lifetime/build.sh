#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../../.." && pwd)"
EXPERIMENT="$ROOT/research/experiments/next/host-lifetime"
source "$ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$EXPERIMENT/target"
export TMPDIR="$EXPERIMENT/tmp"
cd "$EXPERIMENT"
cargo build --manifest-path canister/Cargo.toml -Zbuild-std=std,panic_abort --release --target wasm64-unknown-unknown
"$ROOT/bench/target/x86_64-unknown-linux-gnu/release/cdk-rsx-wasm" prepare target/wasm64-unknown-unknown/release/host_lifetime_canister.wasm artifacts/probe.wasm
rustc -Vv > artifacts/toolchain.txt
