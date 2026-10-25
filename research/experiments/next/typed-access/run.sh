#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../../.."
EXP="$PWD/research/experiments/next/typed-access"
mkdir -p "$EXP/artifacts" "$EXP/tmp"
source ver1/tools/wasm-retain/env.sh
export CARGO_TARGET_DIR="$EXP/target"
export TMPDIR="$EXP/tmp"
rustc -vV > "$EXP/artifacts/toolchain.txt"
printf '%s\n' "$RUSTFLAGS" > "$EXP/artifacts/rustflags.txt"
cargo build --manifest-path "$EXP/canister/Cargo.toml" --lib --release --target wasm64-unknown-unknown -Z build-std=std,panic_abort
cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/typed_access_probe.wasm" "$EXP/artifacts/probe.wasm"
source ver1/tools/env.sh
export CARGO_TARGET_DIR="$EXP/target"
export TMPDIR="$EXP/tmp"
export RUSTFLAGS=""
cargo test --manifest-path "$EXP/canister/Cargo.toml" --release --lib 2>&1 | tee "$EXP/artifacts/native-test.log"
cargo build --manifest-path "$EXP/runner/Cargo.toml" --release
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/typed-access-runner" 2>&1 | tee "$EXP/artifacts/run.log"
python3 "$EXP/manifest.py"
