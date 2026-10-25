#!/usr/bin/env bash
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../../.." && pwd)"
OUT="$REPO/research/artifacts/2026-10-17-upstream-overview"
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target"
export TMPDIR="$REPO/bench/tmp"
export CARGO_INCREMENTAL=0
export CARGO_BUILD_JOBS=8
cd "$REPO/ver1"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cd "$REPO/bench"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-bench-candid -p cdk-rsx-map-bench-runner --bin cdk-rsx-bench-candid --bin map-points --release --target "$ICRUSTMEM_HOST_TARGET"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/map-points" "$OUT/inputs/map-points"
source "$REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target"
export TMPDIR="$REPO/bench/tmp"
for kind in retained stable; do
    "$CANDID_TOOL" "$kind" > "$OUT/inputs/rsx-$kind.did"
    cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-map-$kind" --release --target wasm64-unknown-unknown
    "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_map_$kind.wasm" "$OUT/inputs/rsx-$kind.wasm" --candid "$OUT/inputs/rsx-$kind.did"
    "$WASM_TOOL" check-candid "$OUT/inputs/rsx-$kind.wasm" "$OUT/inputs/rsx-$kind.did"
    "$WASM_TOOL" inspect "$OUT/inputs/rsx-$kind.wasm" > "$OUT/inputs/rsx-$kind.inspect.json"
    cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_map_$kind.d" "$OUT/inputs/rsx-$kind.d"
done
rustc -Vv > "$OUT/inputs/toolchain.txt"
printf '%s\n' "$RUSTFLAGS" > "$OUT/inputs/rustflags.txt"
