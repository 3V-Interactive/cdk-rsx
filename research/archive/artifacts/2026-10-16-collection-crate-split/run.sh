#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../../.." && pwd)"
python3 "$HERE/source-inputs.py" verify
BENCH_OUT=results/collection-crate-split/collections.json BENCH_TRIALS=3 "$HERE/collections-runner.bin" > "$HERE/collections.log" 2>&1
cp "$REPO/bench/results/collection-crate-split/collections.json" "$HERE/collections.json"
python3 "$HERE/source-inputs.py" verify
python3 "$HERE/prepare-map.py"
MAP_SEARCH_ARCHIVE="$HERE/map-search" BENCH_TRIALS=3 "$HERE/map-search/runner.bin" > "$HERE/map-search/run.log" 2>&1
python3 "$HERE/source-inputs.py" verify
"$HERE/mixed-runner.bin" crate-split "$HERE/mixed-record" "$HERE/mixed-record/results.json" "$REPO/ver1/tmp/pocketic16/pocket-ic" > "$HERE/mixed-record/run.log" 2>&1
python3 "$HERE/source-inputs.py" verify
