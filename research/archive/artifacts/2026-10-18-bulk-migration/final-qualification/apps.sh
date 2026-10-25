#!/usr/bin/env bash
set -euo pipefail
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_PANIC
cp ver1/tests/apps/report.json "$TASK_QUAL_OUT/apps-report.before.json"
bash ver1/tools/run-examples.sh
cp ver1/tests/apps/report.json "$TASK_QUAL_OUT/apps-report.json"
python3 research/experiments/2026-10-17-trial-fixes/cleanup/archive-canonical.py   "$PWD" "$TASK_QUAL_OUT/canonical"
CARGO_BUILD_JOBS=4 bash ver1/tools/run-standalone.sh "$TASK_QUAL_OUT/standalone"
