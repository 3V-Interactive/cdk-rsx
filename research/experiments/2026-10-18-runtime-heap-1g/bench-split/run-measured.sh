#!/usr/bin/env bash
set -euo pipefail
cd /srv/shared/code/icrustmem
TASK=tmp/2026-10-18-runtime-heap-1g
[[ ! -e "$TASK/application-split" ]]
git diff --binary HEAD -- ver1/crates ver1/.cargo ver1/tools bench/app-scenarios bench/four-way/instrument > "$TASK/split-build-inputs.patch"
git status --short > "$TASK/split-dirty-inventory.txt"
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/bench/target
export TMPDIR=/srv/shared/code/icrustmem/tmp/p-heap1g-split
export POCKET_IC_BIN=/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic
export APP_SCENARIOS_ARCHIVE=/srv/shared/code/icrustmem/tmp/2026-10-18-runtime-heap-1g/application-split
export BENCH_SIZES=100,10000,100000
export BENCH_TRIALS=3
export BENCH_JOBS=4
bash bench/app-scenarios/run.sh > "$TASK/application-split.log" 2>&1
