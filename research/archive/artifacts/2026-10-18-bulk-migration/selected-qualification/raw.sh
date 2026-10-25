#!/usr/bin/env bash
set -euo pipefail
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_PANIC
lane=research/experiments/2026-10-17-store-next/lifetimes
python3 ver1/tools/build-app.py --manifest-path "$lane/ic-fixture/Cargo.toml"   --offline --locked --out-dir "$TASK_QUAL_OUT/raw-lifetimes" --name raw-lifetimes
cargo run --offline --locked --target "$ICRUSTMEM_HOST_TARGET"   --manifest-path "$lane/ic-runner/Cargo.toml" --   "$TASK_QUAL_OUT/raw-lifetimes/raw-lifetimes.wasm" "$TASK_QUAL_OUT/raw-lifetimes-report.json"
