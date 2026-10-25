#!/usr/bin/env bash
set -euo pipefail
EXPERIMENT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RSX_ROOT="$(cd "$EXPERIMENT_ROOT/../../.." && pwd)"
EVIDENCE="${1:?pass a new repository-local evidence directory}"
source "$RSX_ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$RSX_ROOT/bench/target" TMPDIR="$RSX_ROOT/bench/tmp" CARGO_INCREMENTAL=0
mkdir -p "$TMPDIR" "$EVIDENCE/wasm" "$EVIDENCE/dep-info"
cd "$EXPERIMENT_ROOT"
RUSTFLAGS='' cargo generate-lockfile --offline
RUSTFLAGS='' cargo build --locked --release --target "$ICRUSTMEM_HOST_TARGET" -p map-insert-profile-runner -p map-insert-profile-canister --bin map-insert-profile-runner --bin map-insert-profile-candid
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/map-insert-profile-candid" > "$EVIDENCE/interface.did"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
test -x "$WASM_TOOL"
source "$RSX_ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$RSX_ROOT/bench/target" TMPDIR="$RSX_ROOT/bench/tmp" CARGO_INCREMENTAL=0
for placement in retained stable; do
  for mode in control profile trace; do
    feature_names=()
    [[ "$placement" != stable ]] || feature_names+=(stable)
    [[ "$mode" == control ]] || feature_names+=("$mode")
    features=()
    if ((${#feature_names[@]})); then features=(--features "$(IFS=,; echo "${feature_names[*]}")"); fi
    cargo build --locked -Zbuild-std=std,panic_abort --release --target wasm64-unknown-unknown -p map-insert-profile-canister --lib "${features[@]}"
    "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/map_insert_profile_canister.wasm" "$EVIDENCE/wasm/$mode-$placement.wasm" --candid "$EVIDENCE/interface.did"
    "$WASM_TOOL" check-candid "$EVIDENCE/wasm/$mode-$placement.wasm" "$EVIDENCE/interface.did"
    "$WASM_TOOL" inspect "$EVIDENCE/wasm/$mode-$placement.wasm" > "$EVIDENCE/wasm/$mode-$placement.inspect.json"
    cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/map_insert_profile_canister.d" "$EVIDENCE/dep-info/$mode-$placement.d"
  done
done
rustc -Vv > "$EVIDENCE/toolchain.txt"
