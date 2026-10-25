#!/usr/bin/env bash
set -euo pipefail
BENCH_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RSX_ROOT="$(cd "$BENCH_ROOT/.." && pwd)"
UPSTREAM_ROOT="$(cd "$RSX_ROOT/../cdk-rs-bench" && pwd)"
source "$RSX_ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target"
export TMPDIR="$BENCH_ROOT/tmp"
mkdir -p "$TMPDIR" "$BENCH_ROOT/artifacts"
cd "$RSX_ROOT/ver1"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cd "$BENCH_ROOT"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-bench-candid --release --target "$ICRUSTMEM_HOST_TARGET"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
source "$RSX_ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target"
export TMPDIR="$BENCH_ROOT/tmp"
for kind in retained stable; do
    "$CANDID_TOOL" "$kind" > "artifacts/rsx-$kind.did"
    cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-map-$kind" --release --target wasm64-unknown-unknown
    "$WASM_TOOL" prepare "target/wasm64-unknown-unknown/release/cdk_rsx_bench_map_$kind.wasm" "artifacts/rsx-$kind.wasm" --candid "artifacts/rsx-$kind.did"
    "$WASM_TOOL" check-candid "artifacts/rsx-$kind.wasm" "artifacts/rsx-$kind.did"
    "$WASM_TOOL" inspect "artifacts/rsx-$kind.wasm" > "artifacts/rsx-$kind.inspect.json"
done
rustc -Vv > artifacts/toolchain.txt
export CARGO_TARGET_DIR="$BENCH_ROOT/target/upstream"
export RUSTFLAGS='-Cpanic=abort -Ctarget-feature=+simd128'
cargo build --locked --manifest-path "$UPSTREAM_ROOT/Cargo.toml" -Zbuild-std=std,panic_abort --workspace --release --target wasm32-unknown-unknown
mkdir -p "$BENCH_ROOT/artifacts/upstream"
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/upstream_bench_stable_map.wasm" "$BENCH_ROOT/artifacts/upstream/stable-map.wasm"
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/upstream_bench_managed_map.wasm" "$BENCH_ROOT/artifacts/upstream/managed-map.wasm"
rustc -Vv > "$BENCH_ROOT/artifacts/upstream/toolchain.txt"
