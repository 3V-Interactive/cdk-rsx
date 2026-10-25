#!/usr/bin/env bash
set -euo pipefail
ICMIG_LANE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ICMIG_REPO="$(cd "$ICMIG_LANE/../../../.." && pwd)"
source "$ICMIG_REPO/ver1/tools/env.sh"
ICMIG_TEMP="$(mktemp -d /tmp/rsx-icmig.XXXXXX)"
trap 'rm -rf -- "$ICMIG_TEMP"' EXIT
# Replica sandbox Unix sockets need a short path, unlike deep worktree TMPDIRs.
TMPDIR="$ICMIG_TEMP" "${ICMIG_RUNNER_BIN:-$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/debug/store-next-ic-migration-runner}" "$@"
