#!/usr/bin/env bash
set -euo pipefail
ROOT=/srv/shared/code/icrustmem
EXP="$ROOT/research/experiments/next/stable-fetch/store"
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$EXP/target" TMPDIR="$EXP/tmp"
RUSTFLAGS='' cargo build --locked --manifest-path "$EXP/bench/Cargo.toml" -p cdk-rsx-map-bench-runner --bin cdk-rsx-map-bench-runner --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$ROOT/bench/target/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
source "$ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$EXP/target" TMPDIR="$EXP/tmp"
for kind in retained stable; do
 cargo build --locked --manifest-path "$EXP/bench/Cargo.toml" -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-map-$kind" --release --target wasm64-unknown-unknown
 "$WASM_TOOL" prepare "$EXP/target/wasm64-unknown-unknown/release/cdk_rsx_bench_map_$kind.wasm" "$EXP/bench/artifacts/rsx-$kind.wasm" --candid "$EXP/bench/artifacts/rsx-$kind.did"
 "$WASM_TOOL" check-candid "$EXP/bench/artifacts/rsx-$kind.wasm" "$EXP/bench/artifacts/rsx-$kind.did"
done
rustc -Vv > "$EXP/bench/artifacts/toolchain.txt"
