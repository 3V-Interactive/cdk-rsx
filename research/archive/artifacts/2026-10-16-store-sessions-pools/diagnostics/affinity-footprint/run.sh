#!/usr/bin/env bash
set -euo pipefail
cd /srv/shared/code/icrustmem
source ver1/tools/env.sh
artifact=research/artifacts/2026-10-16-store-sessions-pools/diagnostics/affinity-footprint
cargo build --locked --release --manifest-path "$artifact/production/Cargo.toml"
cargo build --locked --release --manifest-path "$artifact/affinity/Cargo.toml"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/affinity_footprint_production" production > "$artifact/production.csv"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/affinity_footprint_experiment" affinity > "$artifact/affinity.csv"
