#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/env.sh"
bash "$ICRUSTMEM_VER1/tools/wasm-retain/setup.sh"
source "$(dirname "$0")/env.sh"
cd "$ICRUSTMEM_VER1"
mkdir -p target/ic-simd
python3 tools/source-manifest.py target/ic-simd/source-before-build.sha256
RUSTFLAGS='' cargo build -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
RSX_WASM="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
base_flags="${RUSTFLAGS/-Ctarget-feature=+simd128/}"
rustc -Vv > target/ic-simd/toolchain.txt
: > target/ic-simd/flags.txt
for variant in scalar simd; do
  sign=-
  if [[ "$variant" == simd ]]; then sign=+; fi
  export RUSTFLAGS="$base_flags -Ctarget-feature=${sign}simd128"
  echo "$variant: $RUSTFLAGS" >> target/ic-simd/flags.txt
  for placement in retained stable; do
    features=()
    if [[ "$placement" == stable ]]; then features=(--features stable-placement); fi
    cargo build -Z build-std=std,panic_abort -p memory-demo --target wasm64-unknown-unknown --release "${features[@]}"
    "$RSX_WASM" prepare target/wasm64-unknown-unknown/release/memory_demo.wasm "target/ic-simd/$variant-$placement.wasm"
    "$RSX_WASM" inspect "target/ic-simd/$variant-$placement.wasm" > "target/ic-simd/$variant-$placement.inspect.json"
  done
done
sha256sum target/ic-simd/{scalar,simd}-{retained,stable}.wasm target/ic-simd/*.inspect.json target/ic-simd/flags.txt target/ic-simd/toolchain.txt > target/ic-simd/SHA256SUMS
python3 tools/source-manifest.py target/ic-simd/source-after-build.sha256
cmp target/ic-simd/source-before-build.sha256 target/ic-simd/source-after-build.sha256
source tools/env.sh
unset RUSTFLAGS
cargo run --manifest-path tests/ic/Cargo.toml --bin simd --release
