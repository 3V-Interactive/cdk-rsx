#!/usr/bin/env bash
# Build the PQ canister from a recorded revision without altering the checkout.
set -euo pipefail
if [[ $# != 3 || ($2 != scalar && $2 != simd) ]]; then
    echo "usage: bash installed.sh REV scalar|simd FRESH_DIRECTORY" >&2
    exit 2
fi
cd "$(git rev-parse --show-toplevel)"
rev=$(git rev-parse --verify --end-of-options "$1^{commit}")
mkdir "$3"
out=$(cd "$3" && pwd)
export TMPDIR="$out/tmp" CARGO_TARGET_DIR="$out/target"
source tools/env.sh
git rev-parse "$rev" "$rev:cdk-rsx" "$rev:benches/crypto/pq/canister" > "$out/revisions"
mkdir "$out/source"
git archive "$rev" cdk-rsx benches/crypto | tar -xf - -C "$out/source"
cd "$out/source"
ln -s "$RUSTUP_HOME" cdk-rsx/.rustup
features=simd128-ntt,scratch-bench
if [[ $2 == scalar ]]; then
    # Change only the disposable configuration. The canister also depends
    # on other signature schemes that enable the hash crate's SIMD feature.
    sed -i '/^\[target.wasm32-unknown-unknown\]/,$s/+simd128/-simd128/' cdk-rsx/.cargo/config.toml
    sed -i 's/^default = \["wasm-simd"\]/default = []/' cdk-rsx/crates/crypto/hash/Cargo.toml
    sed -i 's/, features = \["wasm-simd"\]//g' benches/crypto/pq/canister/Cargo.toml
    features=scratch-bench
fi
python3 cdk-rsx/tools/build-app.py --manifest-path benches/crypto/Cargo.toml \
    --package cdk-rsx-crypto-pq-bench --name pq --out-dir "$out/app" \
    --wasm-target wasm32-unknown-unknown --features "$features" \
    --debug-artifacts --archive-sources --offline --locked
wasm-validate "$out/app/pq.wasm"
if [[ $2 == scalar ]]; then
    wasm-validate --disable-simd "$out/app/pq.wasm"
elif wasm-validate --disable-simd "$out/app/pq.wasm" 2> "$out/disabled-simd.log"; then
    echo 'SIMD build has no vector operations' >&2
    exit 1
fi
sha256sum "$out/app/pq.wasm"
