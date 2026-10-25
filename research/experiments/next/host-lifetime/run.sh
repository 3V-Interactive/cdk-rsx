#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../../.." && pwd)"
EXPERIMENT="$ROOT/research/experiments/next/host-lifetime"
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$EXPERIMENT/target"
export TMPDIR="$EXPERIMENT/tmp"
RUSTFLAGS='' cargo build --locked --manifest-path "$EXPERIMENT/runner/Cargo.toml" --release --target "$ICRUSTMEM_HOST_TARGET"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/host-lifetime-runner"
