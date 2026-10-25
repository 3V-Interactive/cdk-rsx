#!/usr/bin/env bash
set -euo pipefail
BENCH_ROOT="$(cd "$(dirname "$0")" && pwd)"
source "$BENCH_ROOT/../ver1/tools/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target"
export TMPDIR="$BENCH_ROOT/tmp"
mkdir -p "$TMPDIR" "$BENCH_ROOT/results" "$BENCH_ROOT/artifacts"
cd "$BENCH_ROOT"
python3 tools/fingerprint.py
cp artifacts/source-manifest.json artifacts/source-before-build.json
bash tools/build.sh
RUSTFLAGS='' cargo build --locked -p cdk-rsx-map-bench-runner --release --target "$ICRUSTMEM_HOST_TARGET"
python3 tools/fingerprint.py
cmp artifacts/source-before-build.json artifacts/source-manifest.json
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-map-bench-runner"
python3 tools/report.py "${BENCH_OUT:-results/rust.json}"
