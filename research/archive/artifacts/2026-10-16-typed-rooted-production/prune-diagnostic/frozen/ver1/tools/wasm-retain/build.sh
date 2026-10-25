#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/env.sh"
bash "$ICRUSTMEM_VER1/tools/wasm-retain/setup.sh"
source "$(dirname "$0")/env.sh"
mkdir -p "$TMPDIR" "$ICRUSTMEM_VER1/target/ic"
cd "$ICRUSTMEM_VER1"
python3 tools/source-manifest.py target/ic/source-before-build.sha256
RUSTFLAGS='' cargo build -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
RSX_WASM="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cd "$ICRUSTMEM_VER1"
rustup run "$ICRUSTMEM_TOOLCHAIN" rustc -Vv > target/ic/toolchain.txt
wasm_build=(rustup run "$ICRUSTMEM_TOOLCHAIN" cargo build -Z build-std=std,panic_abort -p memory-demo --target wasm64-unknown-unknown --release)
"${wasm_build[@]}"
"$RSX_WASM" prepare target/wasm64-unknown-unknown/release/memory_demo.wasm target/ic/memory-demo-v1.wasm
"${wasm_build[@]}" --features v2
"$RSX_WASM" prepare target/wasm64-unknown-unknown/release/memory_demo.wasm target/ic/memory-demo-v2.wasm
"${wasm_build[@]}" --features stable-placement
"$RSX_WASM" prepare target/wasm64-unknown-unknown/release/memory_demo.wasm target/ic/memory-demo-stable-placement.wasm
for variant in v1 v2 stable-placement; do
  "$RSX_WASM" inspect "target/ic/memory-demo-$variant.wasm" > "target/ic/memory-demo-$variant.inspect.json"
done
sha256sum target/ic/memory-demo-{v1,v2,stable-placement}.{wasm,memory.json,inspect.json} target/ic/toolchain.txt > target/ic/SHA256SUMS
python3 tools/source-manifest.py target/ic/source-after-build.sha256
cmp target/ic/source-before-build.sha256 target/ic/source-after-build.sha256
