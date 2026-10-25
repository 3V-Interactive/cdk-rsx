#!/usr/bin/env bash
# Measurement owns the canonical baseline window and the shared build target.
# Run this first; restore selected sources only after capture succeeds, then run
# the identical build.sh with the parent OUT for the selected artifacts.
set -euo pipefail
Q="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$Q/../../../../.." && pwd)"
OUT="${RSX_RECORD_COMPANION_OUT:-$ROOT/research/artifacts/2026-10-17-round8/map-records}"
OUT="$(realpath -m "$OUT")"
export RSX_RECORD_COMPANION_OUT="$OUT"
source "$ROOT/ver1/tools/env.sh"
cargo generate-lockfile --offline --manifest-path "$Q/runner/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$Q/canister/Cargo.toml"
python3 "$Q/prepare-control.py" assert-baseline
RSX_RECORD_COMPANION_OUT="$OUT/control" bash "$Q/build.sh"
python3 "$Q/prepare-control.py" capture
