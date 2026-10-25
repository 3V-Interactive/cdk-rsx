#!/usr/bin/env bash
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../.." && pwd)
OUT=${1:?output directory}
mkdir -p "$OUT/inputs"
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/tmp/2026-10-18-wasm32-option/target-runtime
TOOL=/srv/shared/code/icrustmem/tmp/2026-10-18-wasm32-option/target-tool/x86_64-unknown-linux-gnu/debug/cdk-rsx-wasm
python3 "$HERE/fingerprint.py" > "$OUT/source-before.json"
for spec in wasm32-v1 wasm32-v2 wasm64-v1; do
 export CDK_RSX_WASM_TARGET="${spec%-v*}-unknown-unknown"
 source "$ROOT/ver1/tools/wasm-retain/env.sh"
 unset CARGO_ENCODED_RUSTFLAGS
 flags=()
 if [[ $spec == *-v2 ]]; then flags+=(--features business-two); fi
 cargo build --locked --manifest-path "$HERE/canister/Cargo.toml" --release -Z build-std=std,panic_abort --target "$CDK_RSX_WASM_TARGET" "${flags[@]}"
 "$TOOL" prepare "$CARGO_TARGET_DIR/$CDK_RSX_WASM_TARGET/release/wasm_target_qualification.wasm" "$OUT/inputs/$spec.wasm" > "$OUT/inputs/$spec.profile.json"
 "$TOOL" inspect "$OUT/inputs/$spec.wasm" > "$OUT/inputs/$spec.inspect.json"
done
python3 "$HERE/fingerprint.py" > "$OUT/source-after-build.json"
cmp "$OUT/source-before.json" "$OUT/source-after-build.json"
sha256sum "$OUT"/inputs/*.wasm "$TOOL" > "$OUT/artifact-sha256.txt"
