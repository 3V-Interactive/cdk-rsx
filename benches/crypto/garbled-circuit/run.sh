#!/usr/bin/env bash
# One sequential build owner. Run from anywhere; no shared target is selected.
set -euo pipefail
: "${CARGO_TARGET_DIR:?Set CARGO_TARGET_DIR to a target directory owned exclusively by this run}"
gc_repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
gc_run_root="$(realpath -m "${1:?Usage: CARGO_TARGET_DIR=/exclusive/target bash benches/crypto/garbled-circuit/run.sh NEW_OUTPUT_ROOT [POCKET_IC]}")"
gc_pic_bin="${2:-$gc_repo_root/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic}"
mkdir -p "$(dirname "$gc_run_root")"
mkdir "$gc_run_root"
export TMPDIR="${TMPDIR:-$gc_run_root/tmp}"
mkdir -p "$TMPDIR"
cd "$gc_repo_root"
source tools/env.sh
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }--cfg aes_force_soft --cfg chacha20_backend=\"soft\""
gc_manifest="$gc_repo_root/benches/crypto/Cargo.toml"
sdk_manifest="$gc_repo_root/cdk-rsx/Cargo.toml"
cargo test --manifest-path "$sdk_manifest" -p cdk-rsx-crypto-garbled-circuit --locked --offline
cargo test --manifest-path "$sdk_manifest" -p cdk-rsx-crypto-garbled-circuit --features instrumentation --locked --offline
cargo test --manifest-path "$sdk_manifest" -p cdk-rsx-crypto-garbled-circuit --all-features --locked --offline
cargo test --manifest-path "$sdk_manifest" -p cdk-rsx-crypto-prg --all-features --locked --offline
cargo test --manifest-path "$sdk_manifest" -p cdk-rsx-crypto-aes --all-features --locked --offline
cargo test --manifest-path "$gc_repo_root/cdk-rsx/crates/crypto/vendor/blake3/Cargo.toml" \
  --features pure,zeroize,prepared_prefix64 --locked --offline prepared_prefix64
cargo test --manifest-path "$gc_manifest" -p cdk-rsx-crypto-gc-bench --lib --all-features --locked --offline
node --test benches/crypto/garbled-circuit/matrix.test.mjs
cargo build --manifest-path "$gc_manifest" -p cdk-rsx-crypto-gc-bench --bin gc-reference --release --locked --offline
gc_reference_bin="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/gc-reference"
"$gc_reference_bin" 1 > "$gc_run_root/native-reference.json"
python3 benches/crypto/native-reference-receipt.py --suite equality8 \
  --binary "$gc_reference_bin" --reference "$gc_run_root/native-reference.json" \
  --out "$gc_run_root/native-reference-receipt.json"
python3 cdk-rsx/tools/build-app.py --manifest-path "$gc_manifest" \
  --package cdk-rsx-crypto-gc-bench --name gc-bench --out-dir "$gc_run_root/artifact" \
  --generated-dir "$gc_run_root" --debug-artifacts --archive-sources --offline --locked
node benches/crypto/garbled-circuit/run.mjs --artifact "$gc_run_root/artifact" \
  --reference "$gc_run_root/native-reference.json" --reference-receipt "$gc_run_root/native-reference-receipt.json" \
  --out "$gc_run_root/results" --pocket-ic "$gc_pic_bin" --samples 2
# Named opt-in PRG variants use the exact same native bytes and fresh staging.
# Set GC_PRG_VARIANTS='' to run only the fixed scalar default baseline.
for gc_prg_variant in ${GC_PRG_VARIANTS-control selected}; do
  gc_prg_cases=(--cases prg-fill,prg-init,prg-session-init,prg-session-stream,prg-secret32)
  case "$gc_prg_variant" in
    prg-simd|prg-xof4) gc_prg_features=(--features "$gc_prg_variant") ;;
    control) gc_prg_features=(--features prg-xof4 --features prg-query-batch --features aes-simd --features game-prg-simd); gc_prg_cases=() ;;
    selected) gc_prg_features=(--features prg-xof4 --features prg-query-batch --features aes-narrow --features game-prg-simd); gc_prg_cases=() ;;
    *) exit 2 ;;
  esac
  python3 cdk-rsx/tools/build-app.py --manifest-path "$gc_manifest" \
    --package cdk-rsx-crypto-gc-bench --name "gc-bench-$gc_prg_variant" "${gc_prg_features[@]}" \
    --out-dir "$gc_run_root/$gc_prg_variant-artifact" --generated-dir "$gc_run_root" \
    --debug-artifacts --archive-sources --offline --locked
  node benches/crypto/garbled-circuit/run.mjs --artifact "$gc_run_root/$gc_prg_variant-artifact" \
    --reference "$gc_run_root/native-reference.json" --reference-receipt "$gc_run_root/native-reference-receipt.json" \
    --out "$gc_run_root/$gc_prg_variant-results" --pocket-ic "$gc_pic_bin" --samples 2 "${gc_prg_cases[@]}"
done
# Counter image is a separate build and correctness-only run, never primary cost.
python3 cdk-rsx/tools/build-app.py --manifest-path "$gc_manifest" \
  --package cdk-rsx-crypto-gc-bench --name gc-bench-instrumented \
  --features instrumentation --features prg-xof4 --features prg-query-batch --features aes-narrow --features game-prg-simd \
  --out-dir "$gc_run_root/instrumented-artifact" --generated-dir "$gc_run_root" \
  --debug-artifacts --archive-sources --offline --locked
node benches/crypto/garbled-circuit/run.mjs --artifact "$gc_run_root/instrumented-artifact" \
  --reference "$gc_run_root/native-reference.json" --reference-receipt "$gc_run_root/native-reference-receipt.json" \
  --out "$gc_run_root/instrumented-checks" --pocket-ic "$gc_pic_bin" --correctness-only --instrumented
