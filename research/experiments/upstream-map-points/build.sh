#!/usr/bin/env bash
set -euo pipefail
REPO="$(cd "$(dirname "$0")/../../.." && pwd)"
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target"
export TMPDIR="$REPO/bench/tmp"
cd "$REPO"
export RUSTFLAGS='-Cpanic=abort -Ctarget-feature=+simd128'
cargo build --manifest-path research/experiments/upstream-map-points/Cargo.toml --locked --offline -Zbuild-std=std,panic_abort --release --target wasm32-unknown-unknown -p upstream-points-direct -p upstream-points-managed
unset RUSTFLAGS
export CARGO_PROFILE_RELEASE_PANIC=unwind
cargo build --manifest-path research/experiments/upstream-map-points/Cargo.toml --locked --offline --release --target x86_64-unknown-linux-gnu -p upstream-map-points-runner
