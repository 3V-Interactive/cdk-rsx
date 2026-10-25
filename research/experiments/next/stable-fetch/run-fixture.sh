#!/usr/bin/env bash
set -euo pipefail
ROOT=/srv/shared/code/icrustmem
EXP="$ROOT/research/experiments/next/stable-fetch"
source "$ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$ROOT/ver1/tmp/next-stable-fetch/target"
cargo build --manifest-path "$EXP/canister/Cargo.toml" --release --target wasm64-unknown-unknown -Z build-std=core,panic_abort
cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/stable_fetch_canister.wasm" "$EXP/artifacts/probe.wasm"
"$RUSTC" -vV > "$EXP/artifacts/toolchain.txt"
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$ROOT/ver1/tmp/next-stable-fetch/target"
RUSTFLAGS='' cargo build --manifest-path "$EXP/runner/Cargo.toml" --release --target "$ICRUSTMEM_HOST_TARGET"
TMPDIR="$ROOT/ver1/tmp/next-stable-fetch/tmp" "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/stable-fetch-runner" > "$EXP/artifacts/run.log" 2>&1
