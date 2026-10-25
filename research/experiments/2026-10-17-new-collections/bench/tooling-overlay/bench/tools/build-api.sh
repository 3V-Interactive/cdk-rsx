#!/usr/bin/env bash
set -euo pipefail
BENCH_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RSX_ROOT="$(cd "$BENCH_ROOT/.." && pwd)"
source "$RSX_ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target" TMPDIR="$BENCH_ROOT/tmp" CARGO_INCREMENTAL=0
mkdir -p "$TMPDIR" "$BENCH_ROOT/artifacts/api" "$BENCH_ROOT/artifacts/api/dep-info"
RUSTFLAGS='' cargo build --locked --manifest-path "$RSX_ROOT/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cd "$BENCH_ROOT"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-bench-candid --release --target "$ICRUSTMEM_HOST_TARGET"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
source "$RSX_ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target" TMPDIR="$BENCH_ROOT/tmp" CARGO_INCREMENTAL=0
IFS=',' read -r -a kinds <<< "${BENCH_KINDS:-map,set,deque,history-ring,append-log,node-store,rtree,cell,blob,radix-map,hash-map,hash-set,bloom-filter}"
IFS=',' read -r -a placements <<< "${BENCH_PLACEMENTS:-retained,stable}"
for kind in "${kinds[@]}"; do
    case "$kind" in map|set|deque|history-ring|append-log|node-store|rtree|cell|blob|radix-map|hash-map|hash-set|bloom-filter) ;; *) echo "Unsupported collection: $kind" >&2; exit 1;; esac
    for placement in "${placements[@]}"; do
        case "$placement" in retained|stable) ;; *) echo "Unsupported placement: $placement" >&2; exit 1;; esac
        features=()
        if [[ "$kind" == map ]]; then
            package="cdk-rsx-bench-map-$placement"
            candid_kind="$placement"
        else
            package="cdk-rsx-bench-$kind"
            candid_kind="$kind"
            if [[ "$placement" == stable ]]; then features=(--features stable); fi
        fi
        "$CANDID_TOOL" "$candid_kind" > "artifacts/api/$kind-$placement.did"
        cargo build --locked -Zbuild-std=std,panic_abort -p "$package" "${features[@]}" --release --target wasm64-unknown-unknown
        cp "target/wasm64-unknown-unknown/release/${package//-/_}.d" "artifacts/api/dep-info/$kind-$placement.d"
        output="artifacts/api/$kind-$placement.wasm"
        "$WASM_TOOL" prepare "target/wasm64-unknown-unknown/release/${package//-/_}.wasm" "$output" --candid "artifacts/api/$kind-$placement.did"
        "$WASM_TOOL" check-candid "$output" "artifacts/api/$kind-$placement.did"
        "$WASM_TOOL" inspect "$output" > "${output%.wasm}.inspect.json"
    done
done
rustc -Vv > artifacts/toolchain.txt
python3 tools/audit-api-inputs.py
