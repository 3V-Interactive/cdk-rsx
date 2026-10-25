#!/usr/bin/env bash
set -euo pipefail
baseline_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
probe_dir="$(cd "$baseline_dir/.." && pwd)"
worktree_dir="$(cd "$probe_dir/../../../../.." && pwd)"
cd "$worktree_dir"
source ver1/tools/env.sh
export CARGO_TARGET_DIR="${CANDID_CACHE_PROBE_TARGET:-$CARGO_TARGET_DIR}"
export CARGO_BUILD_JOBS=2
mkdir -p "$probe_dir/artifacts"
cargo test --offline --locked --manifest-path "$baseline_dir/Cargo.toml" -- --nocapture 2>&1 | tee "$probe_dir/artifacts/registry-tests.log"
