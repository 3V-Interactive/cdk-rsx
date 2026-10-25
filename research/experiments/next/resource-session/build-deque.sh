#!/usr/bin/env bash
set -euo pipefail
ROOT=/srv/shared/code/icrustmem
EXP="$ROOT/research/experiments/next/resource-session"
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$EXP/target" TMPDIR="$EXP/tmp"
RUSTFLAGS='' cargo build --locked --manifest-path "$EXP/bench/Cargo.toml" -p cdk-rsx-map-bench-runner --bin collections --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$ROOT/bench/target/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
source "$ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$EXP/target" TMPDIR="$EXP/tmp"
for kind in retained stable; do
 features=(); if [[ "$kind" == stable ]]; then features=(--features stable); fi
 cargo build --locked --manifest-path "$EXP/bench/Cargo.toml" -Zbuild-std=std,panic_abort -p cdk-rsx-bench-deque "${features[@]}" --release --target wasm64-unknown-unknown
 "$WASM_TOOL" prepare "$EXP/target/wasm64-unknown-unknown/release/cdk_rsx_bench_deque.wasm" "$EXP/bench/artifacts/collections/deque-$kind-proof.wasm" --candid "$EXP/bench/artifacts/collections/deque.did"
 "$WASM_TOOL" check-candid "$EXP/bench/artifacts/collections/deque-$kind-proof.wasm" "$EXP/bench/artifacts/collections/deque.did"
done
