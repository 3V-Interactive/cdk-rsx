#!/usr/bin/env bash
set -euo pipefail
BENCH_ROOT="$(cd "$(dirname "$0")" && pwd)"
source "$BENCH_ROOT/../ver1/tools/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target"
export TMPDIR="$BENCH_ROOT/tmp"
export CARGO_INCREMENTAL=0
mkdir -p "$TMPDIR" "$BENCH_ROOT/results" "$BENCH_ROOT/artifacts"
cd "$BENCH_ROOT"
BENCH_STAMP="$(date -u +%Y-%m-%d-%H%M%S)"
BENCH_RUN_DIR="$BENCH_ROOT/results/$BENCH_STAMP"
mkdir "$BENCH_RUN_DIR"
date -u +%Y-%m-%dT%H:%M:%SZ > "$BENCH_RUN_DIR/phase-started.txt"
export BENCH_OUT="$BENCH_RUN_DIR/merged/api.json.gz"
python3 tools/fingerprint.py
cp artifacts/source-manifest.json "$BENCH_RUN_DIR/source-before-build.json"
python3 tools/archive-inputs.py "$BENCH_RUN_DIR"
bash tools/build-api.sh 2>&1 | tee "$BENCH_RUN_DIR/build.log"
cp -r artifacts/api/dep-info "$BENCH_RUN_DIR/dep-info"
cp artifacts/api/compiler-input-audit.json "$BENCH_RUN_DIR/compiler-input-audit.json"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-map-bench-runner --bin api --release --target "$ICRUSTMEM_HOST_TARGET" 2>&1 | tee -a "$BENCH_RUN_DIR/build.log"
python3 tools/fingerprint.py
cmp "$BENCH_RUN_DIR/source-before-build.json" artifacts/source-manifest.json
date -u +%Y-%m-%dT%H:%M:%SZ > "$BENCH_RUN_DIR/phase-built.txt"
python3 tools/plan-api-shards.py "$BENCH_RUN_DIR/parallel-plan.json" --runner "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/api"
python3 tools/run-api-shards.py "$BENCH_RUN_DIR/parallel-plan.json" --jobs "${BENCH_JOBS:-8}" 2>&1 | tee "$BENCH_RUN_DIR/run.log"
date -u +%Y-%m-%dT%H:%M:%SZ > "$BENCH_RUN_DIR/phase-measured.txt"
coverage_options=()
if [[ "${BENCH_SIZES:-100,10000,100000}" != 100,10000,100000 || "${BENCH_TRIALS:-3}" != 3 || "${BENCH_KINDS:-map,set,deque,history-ring,append-log,node-store,rtree,cell,blob,radix-map,hash-map,hash-set,bloom-filter}" != map,set,deque,history-ring,append-log,node-store,rtree,cell,blob,radix-map,hash-map,hash-set,bloom-filter || "${BENCH_PLACEMENTS:-retained,stable}" != retained,stable ]]; then
    coverage_options=(--allow-subset)
fi
python3 - "$BENCH_RUN_DIR" "${coverage_options[@]}" <<'PY'
import json
from pathlib import Path
import subprocess
import sys

directory = Path(sys.argv[1])
plan = json.loads((directory / "parallel-plan.json").read_text())
execution = json.loads((directory / "execution.json").read_text())
assert execution["status"] == "complete"
assert {worker["id"] for worker in execution["workers"]} == {worker["id"] for worker in plan["workers"]}
assert len(execution["workers"]) == len(plan["workers"])
assert all(worker["exit_code"] == 0 for worker in execution["workers"])
command = [sys.executable, "tools/merge-api-shards.py", "--matrix", str(directory / "parallel-plan.json"),
           "--output-dir", str(directory / "merged"), *sys.argv[2:]]
for name in ("launcher.py", "execution.json", "source-inputs.tar.gz", "source-before-build.json",
             "compiler-input-audit.json", "build.log", "phase-started.txt", "phase-built.txt", "phase-measured.txt"):
    command.extend(["--orchestration", str(directory / name)])
command.extend(str(directory / worker["output"]) for worker in execution["workers"])
subprocess.run(command, check=True)
PY
python3 tools/report-api.py "$BENCH_OUT" --output-dir "$BENCH_RUN_DIR/merged" --report "$BENCH_ROOT/../bench-$BENCH_STAMP.md"
date -u +%Y-%m-%dT%H:%M:%SZ > "$BENCH_RUN_DIR/phase-reported.txt"
# The complete verified JSON is authoritative; keep the recovery journal only
# when a build, measurement, gate or publication fails.
python3 - "$BENCH_RUN_DIR" <<'PY'
import json
from pathlib import Path
import sys

directory = Path(sys.argv[1])
for worker in json.loads((directory / "execution.json").read_text())["workers"]:
    (directory / worker["output"]).with_suffix(".jsonl").unlink(missing_ok=True)
PY
