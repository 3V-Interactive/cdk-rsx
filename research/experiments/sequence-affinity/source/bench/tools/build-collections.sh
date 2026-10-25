#!/usr/bin/env bash
set -euo pipefail
BENCH_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RSX_ROOT="$(cd "$BENCH_ROOT/.." && pwd)"
source "$RSX_ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target" TMPDIR="$BENCH_ROOT/tmp"
mkdir -p "$TMPDIR" "$BENCH_ROOT/artifacts/collections"
RUSTFLAGS='' cargo build --locked --manifest-path "$RSX_ROOT/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cd "$BENCH_ROOT"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-bench-candid --release --target "$ICRUSTMEM_HOST_TARGET"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
source "$RSX_ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target" TMPDIR="$BENCH_ROOT/tmp"
IFS=',' read -r -a kinds <<< "${BENCH_KINDS:-set,deque,history-ring,append-log,node-store,rtree,cell,blob}"
for kind in "${kinds[@]}"; do
    "$CANDID_TOOL" "$kind" > "artifacts/collections/$kind.did"
    for placement in retained stable; do
        features=()
        if [[ "$placement" == stable ]]; then features=(--features stable); fi
        cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-$kind" "${features[@]}" --release --target wasm64-unknown-unknown
        output="artifacts/collections/$kind-$placement.wasm"
        "$WASM_TOOL" prepare "target/wasm64-unknown-unknown/release/cdk_rsx_bench_${kind//-/_}.wasm" "$output" --candid "artifacts/collections/$kind.did"
        "$WASM_TOOL" check-candid "$output" "artifacts/collections/$kind.did"
        "$WASM_TOOL" inspect "$output" > "${output%.wasm}.inspect.json"
    done
done
rustc -Vv > artifacts/toolchain.txt
