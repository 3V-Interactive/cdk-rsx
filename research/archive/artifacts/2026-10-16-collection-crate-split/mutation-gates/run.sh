#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SERVER="$(realpath "$1")"
[[ ! -e "$HERE/results.json" ]] || { echo "results already exist" >&2; exit 1; }
python3 "$HERE/verify-inputs.py" prepare
"$HERE/runner.bin" "$HERE/run-inputs.json" "$SERVER" "$HERE/results.json" | tee "$HERE/run.log"
python3 "$HERE/verify-inputs.py" verify
python3 "$HERE/compare.py"
