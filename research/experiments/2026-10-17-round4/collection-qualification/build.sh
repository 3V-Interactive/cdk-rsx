#!/usr/bin/env bash
# The measurement owner must grant this target and freeze the selected sources.
set -euo pipefail
Q="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$Q/../../../.." && pwd)"
OUT="${RSX_COLLECTION_QUALIFICATION_OUT:-$ROOT/research/artifacts/2026-10-17-round4/collection-qualification}"
OUT="$(realpath -m "$OUT")"
export RSX_COLLECTION_QUALIFICATION_OUT="$OUT"
python3 - "$ROOT" "$OUT" <<'PY'
from pathlib import Path
import sys
assert Path(sys.argv[2]).is_relative_to(Path(sys.argv[1]) / 'research/artifacts')
PY
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$ROOT/bench/target" TMPDIR="$ROOT/bench/tmp" CARGO_INCREMENTAL=0
mkdir -p "$TMPDIR" "$OUT/wasm"
PROBE_MANIFEST="$Q/pooling-canister/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$Q/runner/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$PROBE_MANIFEST"
python3 "$Q/freeze.py" freeze
RUSTFLAGS='' cargo build --locked --manifest-path "$ROOT/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
RUSTFLAGS='' cargo build --locked --manifest-path "$Q/runner/Cargo.toml" --release --target "$ICRUSTMEM_HOST_TARGET"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-collection-qualification" "$OUT/runner.bin"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm" "$OUT/cdk-rsx-wasm.bin"
WASM_TOOL="$OUT/cdk-rsx-wasm.bin"
source "$ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$ROOT/bench/target" TMPDIR="$ROOT/bench/tmp" CARGO_INCREMENTAL=0
for placement in retained stable; do
    features=()
    if [[ "$placement" == stable ]]; then features=(--features stable); fi
    output="$OUT/wasm/pooling-$placement"
    RUSTFLAGS='' cargo build --locked --manifest-path "$PROBE_MANIFEST" --bin cdk-rsx-radix-pooling-candid "${features[@]}" --release --target "$ICRUSTMEM_HOST_TARGET"
    "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-radix-pooling-candid" > "$output.did"
    cargo build --locked -Zbuild-std=std,panic_abort --manifest-path "$PROBE_MANIFEST" --lib "${features[@]}" --release --target wasm64-unknown-unknown
    cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_radix_pooling_probe.d" "$output.d"
    "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_radix_pooling_probe.wasm" "$output.wasm" --candid "$output.did"
    "$WASM_TOOL" check-candid "$output.wasm" "$output.did"
    "$WASM_TOOL" inspect "$output.wasm" > "$output.inspect.json"
done
rustc -Vv > "$OUT/toolchain.txt"
python3 "$Q/freeze.py" verify
python3 "$Q/freeze.py" artifacts
python3 "$Q/archive-sources.py"
