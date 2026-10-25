#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../../.." && pwd)"
source "$ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$ROOT/ver1/target/codec-contracts"
FIXTURES="$ROOT/research/artifacts/2026-10-16-typed-rooted-production/nested-invalid-object"
for kind in cell deque ring log; do
    if cargo build --manifest-path "$FIXTURES/$kind/Cargo.toml" > "$FIXTURES/$kind/build.log" 2>&1; then
        echo "FAIL: unused $kind accepted invalid child object layout"
        exit 1
    fi
    rg -q 'object alignment must be 1, 2, 4 or 8' "$FIXTURES/$kind/build.log"
    echo "PASS: unused $kind child OBJECT_ALIGN=16 rejected during build"
done
