#!/usr/bin/env bash
# Build the public replay CLI and both browser modules from this checkout.
set -euo pipefail
cd "$(dirname "$0")/../../../.."
mkdir -p tmp
run=$(mktemp -d "$PWD/tmp/ml-worker.XXXXXXXX")
echo "Scratch directory $run"
cache=${PQ_CARGO_CACHE:-${CARGO_HOME:-$PWD/cdk-rsx/.cargo-home}}
export CARGO_HOME="$run/cargo-home" CARGO_TARGET_DIR="$run/native" TMPDIR="$run/temp"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
source tools/env.sh
mkdir -p "$CARGO_HOME/registry"
cp -a "$cache"/registry/{cache,index} "$CARGO_HOME/registry/"
unset RUSTFLAGS
git rev-parse HEAD HEAD:cdk-rsx HEAD:benches/crypto/pq/browser
git status --short -- cdk-rsx benches/crypto
sha256sum benches/crypto/Cargo.lock
rustc -vV
cargo -V
manifest=benches/crypto/Cargo.toml
cargo metadata --format-version 1 --manifest-path "$manifest" --offline --locked > "$run/metadata.json"
build=(cargo build --manifest-path "$manifest" --offline --locked --release -p cdk-rsx-crypto-pq-browser)
"${build[@]}" --example verify-browser
native="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/examples/verify-browser"
target=wasm32-unknown-unknown
wasm="$target/release/cdk_rsx_crypto_pq_browser.wasm"
RUSTFLAGS=-Ctarget-feature=-simd128 "${build[@]}" --lib --target "$target" --target-dir "$run/scalar"
RUSTFLAGS=-Ctarget-feature=+simd128 "${build[@]}" --lib --target "$target" --target-dir "$run/simd" \
    --features simd128-ntt
wasm-validate --disable-simd "$run/scalar/$wasm"
wasm-validate "$run/simd/$wasm"
if wasm-validate --disable-simd "$run/simd/$wasm" 2> "$run/disabled-simd.log"; then
    echo "SIMD module also validates with SIMD disabled" >&2
    exit 1
fi
python3 benches/crypto/pq/browser/run.py "$run/scalar/$wasm" --simd "$run/simd/$wasm" \
    --native "$native" "$@" | tee "$run/report.txt"
