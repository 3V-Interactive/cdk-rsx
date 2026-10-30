#!/usr/bin/env bash
# Run only under the root's shared target lease, from the compression worktree.
set -euo pipefail
export CARGO_TARGET_DIR=/dev/shm/newstack-rrt-parity-20261027/target
export TMPDIR=/dev/shm/r4-compression-native-tmp-20261030
source tools/env.sh
TASK_RESULTS=/dev/shm/tripwire-r4-20261030/compression-native
mkdir -p "$TASK_RESULTS"
# The only network-enabled dependency operation: current verified lz4_flex0.14.
cargo fetch --manifest-path rrt/Cargo.toml >"$TASK_RESULTS/fetch.log" 2>&1
cargo metadata --manifest-path rrt/Cargo.toml --locked --offline --format-version=1 >"$TASK_RESULTS/metadata.json" 2>"$TASK_RESULTS/metadata.log"
cargo tree --manifest-path rrt/Cargo.toml -p cdk-rsx-reactor --features tripwire -i lz4_flex -e features --locked --offline >"$TASK_RESULTS/dependency-features.log" 2>&1
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-reactor --features tripwire --locked --offline >"$TASK_RESULTS/reactor.log" 2>&1
cargo test --manifest-path rrt/Cargo.toml -p rrt-fourcans-canister --features tripwire-workload --locked --offline >"$TASK_RESULTS/fourcans.log" 2>&1
cargo test --manifest-path rrt/Cargo.toml -p rrt-callback-probe-canister --features tripwire --locked --offline >"$TASK_RESULTS/callback.log" 2>&1
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt --features tripwire-workload --locked --offline >"$TASK_RESULTS/takt.log" 2>&1
