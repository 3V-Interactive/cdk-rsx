#!/usr/bin/env bash
# Run only in the measurement owner's granted, frozen source window.
set -euo pipefail
Q="/srv/shared/code/icrustmem/research/experiments/2026-10-17-new-collections/qualification"
ROOT="$(cd "$Q/../../../.." && pwd)"
OUT="${RSX_NEW_COLLECTIONS_QUALIFICATION_OUT:-$ROOT/research/artifacts/2026-10-17-new-collections/qualification}"
OUT="$(realpath -m "$OUT")"
export RSX_NEW_COLLECTIONS_QUALIFICATION_OUT="$OUT"
python3 - "$ROOT" "$OUT" <<'PY'
from pathlib import Path
import sys
assert Path(sys.argv[2]).resolve().is_relative_to(Path(sys.argv[1]).resolve() / 'research/artifacts')
PY
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$ROOT/ver1/target" TMPDIR="$ROOT/ver1/tmp" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4
mkdir -p "$TMPDIR" "$OUT/wasm" "$OUT/native-deps"
python3 "$Q/freeze.py" verify
RUSTFLAGS='' cargo build --locked --manifest-path "$ROOT/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
RUSTFLAGS='' cargo build --locked --manifest-path "$ROOT/bench/Cargo.toml" -p cdk-rsx-bench-candid --features qualification --release --target "$ICRUSTMEM_HOST_TARGET"
RUSTFLAGS='' cargo build --locked --manifest-path "$Q/runner/Cargo.toml" --release --target "$ICRUSTMEM_HOST_TARGET"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-new-collections-qualification" "$OUT/runner.bin"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-new-collections-qualification.d" "$OUT/native-deps/runner.d"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm.d" "$OUT/native-deps/wasm-tool.d"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid.d" "$OUT/native-deps/bench-candid.d"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
source "$ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$ROOT/ver1/target" TMPDIR="$ROOT/ver1/tmp" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4
cd "$ROOT/bench"
for kind in radix-map hash-map hash-set bloom-filter; do
    package="cdk-rsx-bench-$kind"
    for placement in retained stable; do
        features=qualification
        if [[ "$placement" == stable ]]; then features=qualification,stable; fi
        output="$OUT/wasm/$kind-$placement"
        "$CANDID_TOOL" "$kind" > "$output.did"
        cargo build --locked -Zbuild-std=std,panic_abort -p "$package" --features "$features" --release --target wasm64-unknown-unknown
        cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/${package//-/_}.d" "$output.d"
        "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/${package//-/_}.wasm" "$output.wasm" --candid "$output.did"
        "$WASM_TOOL" check-candid "$output.wasm" "$output.did"
        "$WASM_TOOL" inspect "$output.wasm" > "$output.inspect.json"
    done
done
CONVERSION_MANIFEST="$Q/conversion-canister/Cargo.toml"
for placement in retained stable; do
    for revision in 1 2; do
        features=()
        if [[ "$placement" == stable ]]; then features+=(stable); fi
        if [[ "$revision" == 2 ]]; then features+=(revision-two); fi
        feature_args=()
        if (( ${#features[@]} )); then
            joined_features="$(IFS=,; echo "${features[*]}")"
            feature_args=(--features "$joined_features")
        fi
        output="$OUT/wasm/conversion-$placement-v$revision"
        RUSTFLAGS='' cargo build --locked --manifest-path "$CONVERSION_MANIFEST" --bin cdk-rsx-collections-conversion-candid "${feature_args[@]}" --release --target "$ICRUSTMEM_HOST_TARGET"
        "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-collections-conversion-candid" > "$output.did"
        cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-collections-conversion-candid.d" "$OUT/native-deps/conversion-$placement-v$revision.d"
        cargo build --locked -Zbuild-std=std,panic_abort --manifest-path "$CONVERSION_MANIFEST" --lib "${feature_args[@]}" --release --target wasm64-unknown-unknown
        cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_collections_conversion_probe.d" "$output.d"
        "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_collections_conversion_probe.wasm" "$output.wasm" --candid "$output.did"
        "$WASM_TOOL" check-candid "$output.wasm" "$output.did"
        "$WASM_TOOL" inspect "$output.wasm" > "$output.inspect.json"
    done
done
rustc -Vv > "$OUT/toolchain.txt"
python3 "$Q/freeze.py" verify
python3 "$Q/freeze.py" artifacts
