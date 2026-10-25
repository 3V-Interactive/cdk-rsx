#!/usr/bin/env bash
set -euo pipefail
probe_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
worktree_dir="$(cd "$probe_dir/../../../../.." && pwd)"
cd "$worktree_dir"
source ver1/tools/env.sh
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR="${CANDID_PRIMITIVE_PROBE_TARGET:-$probe_dir/target}"
mkdir -p "$probe_dir/artifacts"
cargo test --offline --locked --manifest-path "$probe_dir/Cargo.toml" --lib -- --nocapture --test-threads=1 2>&1 | tee "$probe_dir/artifacts/candidate-tests.log"
