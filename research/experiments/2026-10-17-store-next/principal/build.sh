#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
variant="${1:?baseline or candidate label}"
[[ "$variant" == baseline || "$variant" == candidate || "$variant" == geometry32 || "$variant" == geometry-tier32 || "$variant" == object-only || "$variant" == sequence-baseline || "$variant" == sequence-object-only ]]
OUT="$HERE/evidence/$variant"
PROBE=canister
NAME=principal
RUNNER=runner.bin
if [[ "$variant" == sequence-* ]]; then PROBE=sequence-canister; NAME=principal-sequence; RUNNER=sequence-runner.bin; fi
mkdir -p "$OUT"
source "$ROOT/ver1/tools/env.sh"
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
export CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo generate-lockfile --offline --manifest-path "$HERE/runner/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$HERE/$PROBE/Cargo.toml"
python3 "$HERE/fingerprint.py" freeze "$OUT/sources.json"
rustc -Vv > "$OUT/toolchain.txt"
set +e
cargo test --offline --locked --manifest-path "$ROOT/ver1/Cargo.toml" -p cdk-rsx-store --all-features \
    --test principal_fields --target "$ICRUSTMEM_HOST_TARGET" -- --nocapture > "$OUT/native-neighbors.log" 2>&1
status=$?
set -e
if [[ "$variant" == *baseline ]]; then [[ "$status" == 101 ]]; else [[ "$status" == 0 ]]; fi
cargo test --offline --locked --manifest-path "$HERE/$PROBE/Cargo.toml" --target "$ICRUSTMEM_HOST_TARGET" \
    --test native -- --nocapture > "$OUT/native-service.log" 2>&1
python3 "$ROOT/ver1/tools/build-app.py" --manifest-path "$HERE/$PROBE/Cargo.toml" \
    --offline --locked --out-dir "$OUT/wasm" --name "$NAME" > "$OUT/build.log" 2>&1
if [[ "$variant" == baseline ]]; then
    cargo build --offline --locked --manifest-path "$HERE/runner/Cargo.toml" --release \
        --target "$ICRUSTMEM_HOST_TARGET" > "$OUT/build-runner.log" 2>&1
    cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-principal-qualification" "$HERE/evidence/runner.bin"
fi
if [[ "$variant" == sequence-baseline ]]; then
    cargo build --offline --locked --manifest-path "$HERE/runner/Cargo.toml" --release \
        --bin cdk-rsx-principal-sequence-qualification --target "$ICRUSTMEM_HOST_TARGET" > "$OUT/build-runner.log" 2>&1
    cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-principal-sequence-qualification" "$HERE/evidence/sequence-runner.bin"
fi
python3 "$HERE/fingerprint.py" verify "$OUT/sources.json"
sha256sum "$HERE/evidence/$RUNNER" > "$OUT/runner.sha256"
