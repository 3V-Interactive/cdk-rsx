#!/usr/bin/env bash
set -euo pipefail
EXPERIMENT_ROOT="$(cd "$(dirname "$0")" && pwd)"
RSX_ROOT="$(cd "$EXPERIMENT_ROOT/../../.." && pwd)"
EVIDENCE="${1:-$RSX_ROOT/research/artifacts/$(date -u +%Y-%m-%d-%H%M%S)-map-insert-profile}"
test ! -e "$EVIDENCE"
mkdir -p "$EVIDENCE"
python3 "$EXPERIMENT_ROOT/tools/fingerprint.py" "$EVIDENCE/source-before-build.json"
bash "$EXPERIMENT_ROOT/tools/build.sh" "$EVIDENCE" > "$EVIDENCE/build.log" 2>&1
python3 "$EXPERIMENT_ROOT/tools/fingerprint.py" "$EVIDENCE/source-before-run.json"
cmp "$EVIDENCE/source-before-build.json" "$EVIDENCE/source-before-run.json"
python3 "$EXPERIMENT_ROOT/tools/run.py" "$EVIDENCE" | tee "$EVIDENCE/run.log"
python3 "$EXPERIMENT_ROOT/tools/fingerprint.py" "$EVIDENCE/source-after-run.json"
cmp "$EVIDENCE/source-before-run.json" "$EVIDENCE/source-after-run.json"
python3 "$EXPERIMENT_ROOT/tools/analyze-trace.py" "$EVIDENCE/trace-retained.json" "$EVIDENCE/trace-stable.json" --out "$EVIDENCE/memory-analysis"
python3 "$EXPERIMENT_ROOT/tools/report.py" "$EVIDENCE"
