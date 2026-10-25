#!/usr/bin/env bash
# Build only this rooted benchmark; arguments: source repo, artifact dir, target dir.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TOOLS_REPO="$(cd "$HERE/../.." && pwd)"
SOURCE_REPO="${1:-$TOOLS_REPO}"
OUT="${2:-$HERE/artifacts}"
TARGET="${3:-$TOOLS_REPO/bench/target}"
source "$TOOLS_REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$TARGET"
mkdir -p "$OUT" "$TARGET"
RUSTFLAGS='' cargo build --locked --manifest-path "$SOURCE_REPO/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$TARGET/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
RUSTFLAGS='' cargo build --locked --manifest-path "$SOURCE_REPO/bench/Cargo.toml" -p cdk-rsx-bench-module-fields --bin candid --release --target "$ICRUSTMEM_HOST_TARGET"
"$TARGET/$ICRUSTMEM_HOST_TARGET/release/candid" > "$OUT/module-fields.did"
source "$TOOLS_REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$TARGET"
for placement in retained stable; do
    features=()
    if [[ "$placement" == stable ]]; then features=(--features stable); fi
    cargo build --locked --manifest-path "$SOURCE_REPO/bench/Cargo.toml" -Zbuild-std=std,panic_abort -p cdk-rsx-bench-module-fields --lib "${features[@]}" --release --target wasm64-unknown-unknown
    output="$OUT/module-fields-$placement.wasm"
    "$WASM_TOOL" prepare "$TARGET/wasm64-unknown-unknown/release/cdk_rsx_bench_module_fields.wasm" "$output" --candid "$OUT/module-fields.did"
    "$WASM_TOOL" check-candid "$output" "$OUT/module-fields.did"
    "$WASM_TOOL" inspect "$output" > "$OUT/module-fields-$placement.inspect.json"
done
rustc -Vv > "$OUT/toolchain.txt"
