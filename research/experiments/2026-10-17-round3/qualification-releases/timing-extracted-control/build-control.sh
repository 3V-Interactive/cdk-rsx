#!/usr/bin/env bash
# Run only after the measurement owner grants bench/target and selected build.sh completes.
set -euo pipefail
Q="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$Q/../../../.." && pwd)"
OUT="${RSX_ROUND3_QUALIFICATION_OUT:-$ROOT/research/artifacts/2026-10-17-round3/qualification}"
OUT="$(realpath -m "$OUT")"
export RSX_ROUND3_QUALIFICATION_OUT="$OUT"
python3 "$Q/prepare-control.py" prepare
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$ROOT/bench/target" TMPDIR="$ROOT/bench/tmp" CARGO_INCREMENTAL=0
CONTROL="$OUT/control"
PROBE_MANIFEST="$OUT/control-source/research/experiments/2026-10-17-round3/qualification/pooling-canister/Cargo.toml"
mkdir "$CONTROL/wasm"
cp "$OUT/cdk-rsx-wasm.bin" "$CONTROL/cdk-rsx-wasm.bin"
WASM_TOOL="$CONTROL/cdk-rsx-wasm.bin"
source "$ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$ROOT/bench/target" TMPDIR="$ROOT/bench/tmp" CARGO_INCREMENTAL=0
for placement in retained stable; do
    features=()
    if [[ "$placement" == stable ]]; then features=(--features stable); fi
    output="$CONTROL/wasm/pooling-$placement"
    RUSTFLAGS='' cargo build --locked --manifest-path "$PROBE_MANIFEST" --bin cdk-rsx-radix-pooling-candid "${features[@]}" --release --target "$ICRUSTMEM_HOST_TARGET"
    "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-radix-pooling-candid" > "$output.did"
    cargo build --locked -Zbuild-std=std,panic_abort --manifest-path "$PROBE_MANIFEST" --lib "${features[@]}" --release --target wasm64-unknown-unknown
    cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_radix_pooling_probe.d" "$output.d"
    "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_radix_pooling_probe.wasm" "$output.wasm" --candid "$output.did"
    "$WASM_TOOL" check-candid "$output.wasm" "$output.did"
    "$WASM_TOOL" inspect "$output.wasm" > "$output.inspect.json"
done
rustc -Vv > "$CONTROL/toolchain.txt"
python3 "$Q/prepare-control.py" verify
python3 "$Q/prepare-control.py" artifacts
