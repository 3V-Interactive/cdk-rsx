#!/usr/bin/env bash
set -euo pipefail
EXPERIMENT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RSX_ROOT="$(cd "$EXPERIMENT_ROOT/../../.." && pwd)"
EVIDENCE="${1:?pass a new absolute repository-local evidence directory}"
source "$RSX_ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$RSX_ROOT/bench/target" TMPDIR="$RSX_ROOT/bench/tmp" CARGO_INCREMENTAL=0
mkdir -p "$TMPDIR" "$EVIDENCE/wasm" "$EVIDENCE/dep-info"
cd "$EXPERIMENT_ROOT"
RUSTFLAGS='' cargo generate-lockfile --offline
python3 tools/freeze.py "$EVIDENCE/source-manifest.json"
RUSTFLAGS='' cargo build --locked --release --target "$ICRUSTMEM_HOST_TARGET" -p cdk-rsx-current-profile-runner -p cdk-rsx-bench-node-store -p cdk-rsx-bench-deque -p cdk-rsx-bench-rtree --bin cdk-rsx-current-profile-runner --bin profile-node-store-candid --bin profile-deque-candid --bin profile-rtree-candid
for kind in node-store deque rtree; do
 "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/profile-$kind-candid" > "$EVIDENCE/$kind.did"
done
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
test -x "$WASM_TOOL"
source "$RSX_ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$RSX_ROOT/bench/target" TMPDIR="$RSX_ROOT/bench/tmp" CARGO_INCREMENTAL=0
for kind in node-store deque rtree; do
 for placement in retained stable; do
  [[ "$kind:$placement" != deque:retained ]] || continue
  for mode in control profile; do
   feature_names=()
   [[ "$placement" != stable ]] || feature_names+=(stable)
   [[ "$mode" == control ]] || feature_names+=(profile)
   features=()
   if ((${#feature_names[@]})); then features=(--features "$(IFS=,; echo "${feature_names[*]}")"); fi
   cargo build --locked -Zbuild-std=std,panic_abort --release --target wasm64-unknown-unknown -p "cdk-rsx-bench-$kind" --lib "${features[@]}"
   filename="cdk_rsx_bench_${kind//-/_}"
   "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/$filename.wasm" "$EVIDENCE/wasm/$kind-$placement-$mode.wasm" --candid "$EVIDENCE/$kind.did"
   "$WASM_TOOL" check-candid "$EVIDENCE/wasm/$kind-$placement-$mode.wasm" "$EVIDENCE/$kind.did"
   "$WASM_TOOL" inspect "$EVIDENCE/wasm/$kind-$placement-$mode.wasm" > "$EVIDENCE/wasm/$kind-$placement-$mode.inspect.json"
   cp "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/$filename.d" "$EVIDENCE/dep-info/$kind-$placement-$mode.d"
  done
 done
done
rustc -Vv > "$EVIDENCE/toolchain.txt"
python3 tools/freeze.py "$EVIDENCE/source-manifest.json" --check
sha256sum "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-current-profile-runner" "$WASM_TOOL" "$EVIDENCE/wasm/"*.wasm > "$EVIDENCE/artifact-sha256.txt"
