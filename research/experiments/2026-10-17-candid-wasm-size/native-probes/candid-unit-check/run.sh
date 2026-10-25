#!/usr/bin/env bash
set -euo pipefail
probe_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
worktree_dir="$(cd "$probe_dir/../../../../.." && pwd)"
cd "$worktree_dir"
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
python3 -u "$probe_dir/run.py" "$@"
