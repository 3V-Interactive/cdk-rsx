#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../../.."
EXP="$PWD/research/experiments/next/direct-store"
source ver1/tools/env.sh
export CARGO_TARGET_DIR="$EXP/target"
export RUSTFLAGS=""
cargo build --manifest-path "$EXP/runner/Cargo.toml" --release > "$EXP/artifacts/runner-build.log" 2>&1
for AUTHORITY in authority40 authority16; do
    FEATURES=()
    if [[ "$AUTHORITY" = authority16 ]]; then FEATURES=(--features compact-authority); fi
    mkdir -p "$EXP/artifacts/$AUTHORITY"
    source ver1/tools/env.sh
    export CARGO_TARGET_DIR="$EXP/target"
    export RUSTFLAGS=""
    cargo test --manifest-path "$EXP/canister/Cargo.toml" --release --lib "${FEATURES[@]}" > "$EXP/artifacts/$AUTHORITY/native-test.log" 2>&1
    cargo run --manifest-path "$EXP/canister/Cargo.toml" --release --bin regions "${FEATURES[@]}" > "$EXP/artifacts/$AUTHORITY/regions.csv" 2> "$EXP/artifacts/$AUTHORITY/regions.log"
    source ver1/tools/wasm-retain/env.sh
    export CARGO_TARGET_DIR="$EXP/target"
    cargo build --manifest-path "$EXP/canister/Cargo.toml" --lib --release --target wasm64-unknown-unknown -Z build-std=std,panic_abort "${FEATURES[@]}" > "$EXP/artifacts/$AUTHORITY/build.log" 2>&1
    cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/direct_store_probe.wasm" "$EXP/artifacts/probe.wasm"
    TMPDIR="$EXP/tmp" "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/direct-store-runner" > "$EXP/artifacts/run.log" 2>&1
    cp "$EXP/artifacts/"{probe.wasm,results.json,run.log} "$EXP/artifacts/$AUTHORITY/"
done
