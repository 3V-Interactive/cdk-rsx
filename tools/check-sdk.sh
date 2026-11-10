#!/usr/bin/env bash
set -euo pipefail
# The unified runner owns compiler selection, task isolation and test reports.
NEWSTACK_CHECK_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
exec python3 "$NEWSTACK_CHECK_ROOT/tools/test.py" run "$@"
