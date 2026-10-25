#!/usr/bin/env bash
# Source from any directory; preserve caller-selected target and temporary paths.
NEWSTACK_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$NEWSTACK_ROOT/rrt/tmp/target}"
export TMPDIR="${TMPDIR:-$NEWSTACK_ROOT/rrt/tmp/temp}"
source "$NEWSTACK_ROOT/cdk-rsx/ver1/tools/env.sh"
