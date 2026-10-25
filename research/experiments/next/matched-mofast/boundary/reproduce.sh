#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
REPO="$(cd "$ROOT/../../../.." && pwd)"
BUNDLE=/home/devbox/.local/lib/motoko-compute
export MOC_RELEASE_RTS="$BUNDLE/mo-rts.wasm"
export MOC_DEBUG_RTS="$BUNDLE/mo-rts-debug.wasm"
for KIND in map queue; do
  PLUGIN="$KIND"
  if [[ "$KIND" == map ]]; then PLUGIN=mutable-map; fi
  "$BUNDLE/moc" --enhanced-orthogonal-persistence \
    --plugin "$ROOT/sources/plugins/$PLUGIN" \
    --package fast "$ROOT/sources/fast" --package core "$ROOT/sources/core" \
    "$ROOT/boundary/$KIND.mo" -o "$ROOT/boundary/$KIND.wasm"
done
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target"
export TMPDIR="$ROOT/tmp"
for BIN in boundary queue_boundary; do
  cargo build --locked --release --manifest-path "$ROOT/runner/Cargo.toml" --bin "$BIN"
  "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/$BIN"
done
