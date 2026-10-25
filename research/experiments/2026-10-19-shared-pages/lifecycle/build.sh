#!/usr/bin/env bash
set -euo pipefail
source_root="$(realpath "$1")"
export CARGO_TARGET_DIR="$(realpath "$2")"
archive="$(realpath -m "$3")"
[[ ! -e "$archive/source-before-build.sha256" ]]
mkdir -p "$archive" "$source_root/ver1/target/ic-apps"
export CARGO_HOME=/srv/shared/code/icrustmem/ver1/.cargo-home
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/p9-shared-build
mkdir -p "$TMPDIR"
source /srv/shared/code/icrustmem/ver1/tools/env.sh
export CARGO_BUILD_JOBS=8
python3 "$source_root/ver1/tools/source-manifest.py" "$archive/source-before-build.sha256"
for version in 1 2; do
  features=()
  if [[ "$version" == 2 ]]; then features=(--features revision-two); fi
  python3 "$source_root/ver1/tools/build-app.py" --manifest-path "$source_root/ver1/canisters/async-probe/Cargo.toml" --out-dir "$archive" --name "async-probe-v$version" --locked --offline "${features[@]}"
done
source "$source_root/ver1/tools/wasm-retain/env.sh"
cd "$source_root/ver1"
wasm_tool="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
for version in 1 2; do
  features=()
  if [[ "$version" == 2 ]]; then features=(--features v2); fi
  cargo build --locked --offline -Z build-std=std,panic_abort -p memory-demo --target wasm64-unknown-unknown --release "${features[@]}"
  "$wasm_tool" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/memory_demo.wasm" "$archive/memory-demo-v$version.wasm"
  "$wasm_tool" inspect "$archive/memory-demo-v$version.wasm" > "$archive/memory-demo-v$version.inspect.json"
done
RUSTFLAGS='' cargo build --locked --offline --manifest-path tests/apps/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET" --bin cdk-rsx-app-tests
RUSTFLAGS='' cargo build --locked --offline --manifest-path tests/ic/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET" --bin runtime_heap
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/cdk-rsx-app-tests" "$archive/codec-runner"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/runtime_heap" "$archive/runtime-heap-runner"
cp "$archive/async-probe-v1.toolchain.txt" "$archive/toolchain.txt"
python3 "$source_root/ver1/tools/source-manifest.py" "$archive/source-after-build.sha256"
cmp "$archive/source-before-build.sha256" "$archive/source-after-build.sha256"
