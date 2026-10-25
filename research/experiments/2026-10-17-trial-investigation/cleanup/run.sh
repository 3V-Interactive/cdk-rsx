#!/usr/bin/env bash
set -euo pipefail
TASK_REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
source "$TASK_REPO_ROOT/ver1/tools/env.sh"
export CARGO_BUILD_JOBS=3
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
cargo test --offline \
  --manifest-path "$TASK_REPO_ROOT/research/experiments/2026-10-17-trial-investigation/cleanup/probe/Cargo.toml" \
  --target "$ICRUSTMEM_HOST_TARGET" --lib -- --nocapture --test-threads=1
