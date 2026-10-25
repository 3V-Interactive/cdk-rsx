#!/usr/bin/env bash
set -euo pipefail
ACCEPTED="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$ACCEPTED/../../../.." && pwd)"
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
mkdir -p "$ACCEPTED/inputs/collections"
python3 "$ACCEPTED/source-inputs.py" verify
python3 "$REPO/bench/tools/fingerprint.py"
cp "$REPO/bench/artifacts/source-manifest.json" "$ACCEPTED/source-before-build.json"
RUSTFLAGS='' cargo build --locked --manifest-path "$REPO/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cp "$WASM_TOOL" "$ACCEPTED/wasm-tool"
RUSTFLAGS='' cargo build --locked --manifest-path "$REPO/bench/Cargo.toml" -p cdk-rsx-bench-candid --release --target "$ICRUSTMEM_HOST_TARGET"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
RUSTFLAGS='' cargo build --locked --manifest-path "$REPO/bench/Cargo.toml" -p cdk-rsx-map-bench-runner --bin collections --release --target "$ICRUSTMEM_HOST_TARGET"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/collections" "$ACCEPTED/collections-runner.bin"
source "$REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
cd "$REPO/bench"
for kind in retained stable; do
    "$CANDID_TOOL" "$kind" > "artifacts/rsx-$kind.did"
    cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-map-$kind" --release --target wasm64-unknown-unknown
    "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_map_$kind.wasm" "artifacts/rsx-$kind.wasm" --candid "artifacts/rsx-$kind.did"
    "$WASM_TOOL" check-candid "artifacts/rsx-$kind.wasm" "artifacts/rsx-$kind.did"
    "$WASM_TOOL" inspect "artifacts/rsx-$kind.wasm" > "artifacts/rsx-$kind.inspect.json"
done
for kind in set deque history-ring append-log node-store rtree cell blob; do
    "$CANDID_TOOL" "$kind" > "artifacts/collections/$kind.did"
    for placement in retained stable; do
        features=()
        if [[ "$placement" == stable ]]; then features=(--features stable); fi
        cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-$kind" "${features[@]}" --release --target wasm64-unknown-unknown
        output="artifacts/collections/$kind-$placement.wasm"
        "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_${kind//-/_}.wasm" "$output" --candid "artifacts/collections/$kind.did"
        "$WASM_TOOL" check-candid "$output" "artifacts/collections/$kind.did"
        "$WASM_TOOL" inspect "$output" > "${output%.wasm}.inspect.json"
    done
done
rustc -Vv > artifacts/toolchain.txt
python3 tools/fingerprint.py
cmp "$ACCEPTED/source-before-build.json" artifacts/source-manifest.json
python3 "$ACCEPTED/source-inputs.py" verify
cp artifacts/rsx-* "$ACCEPTED/inputs/"
cp artifacts/collections/* "$ACCEPTED/inputs/collections/"
cp artifacts/toolchain.txt artifacts/source-manifest.json "$ACCEPTED/inputs/"
