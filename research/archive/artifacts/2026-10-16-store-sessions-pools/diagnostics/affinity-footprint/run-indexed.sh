#!/usr/bin/env bash
set -euo pipefail
cd /srv/shared/code/icrustmem
source ver1/tools/env.sh
artifact=research/artifacts/2026-10-16-store-sessions-pools/diagnostics/affinity-footprint
cargo build --locked --release --manifest-path "$artifact/indexed-production/Cargo.toml"
cargo build --locked --release --manifest-path "$artifact/indexed-affinity/Cargo.toml"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/affinity_indexed_production" production "$artifact" > "$artifact/indexed-production-stats.csv"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/affinity_indexed_affinity" affinity "$artifact" > "$artifact/indexed-affinity-stats.csv"
