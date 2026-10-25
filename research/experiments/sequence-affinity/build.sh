#!/usr/bin/env bash
set -euo pipefail
EXP="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$EXP/../../.." && pwd)"
SOURCE="$EXP/source"
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
mkdir -p "$SOURCE/bench/artifacts/collections" "$SOURCE/bench/results"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm" "$EXP/wasm-tool"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid" "$EXP/candid-tool"
python3 "$SOURCE/bench/tools/fingerprint.py"
cp "$SOURCE/bench/artifacts/source-manifest.json" "$EXP/source-before-build.json"
RUSTFLAGS='' cargo build --manifest-path "$EXP/collection-runner/Cargo.toml" --release --target "$ICRUSTMEM_HOST_TARGET"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/sequence-affinity-collections" "$EXP/collections-runner.bin"
source "$REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
cd "$SOURCE/bench"
for kind in deque history-ring append-log; do
    "$EXP/candid-tool" "$kind" > "artifacts/collections/$kind.did"
    for placement in retained stable; do
        features=()
        if [[ "$placement" == stable ]]; then features=(--features stable); fi
        cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-$kind" "${features[@]}" --release --target wasm64-unknown-unknown
        output="artifacts/collections/$kind-$placement.wasm"
        "$EXP/wasm-tool" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_${kind//-/_}.wasm" "$output" --candid "artifacts/collections/$kind.did"
        "$EXP/wasm-tool" check-candid "$output" "artifacts/collections/$kind.did"
    done
done
rustc -Vv > artifacts/toolchain.txt
python3 tools/fingerprint.py
cmp "$EXP/source-before-build.json" artifacts/source-manifest.json
