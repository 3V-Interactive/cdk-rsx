#!/usr/bin/env bash
set -euo pipefail
engine_tree=/srv/shared/code/icrustmem/playground/minima-next-20261022/worktrees/engine
engine_results=/srv/shared/code/icrustmem/playground/minima-next-20261022/results/engine
export CARGO_HOME=/srv/shared/code/icrustmem/ver1/.cargo-home
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/playground/minima-collections-20261021/targets/main-native
source "$engine_tree/ver1/tools/env.sh"
cd "$engine_tree"
cargo metadata --manifest-path ver1/Cargo.toml --offline --locked --format-version 1 > "$engine_results/metadata.json"
cargo fmt --manifest-path ver1/Cargo.toml -p cdk-rsx-engine-minima -p cdk-rsx-collections-minima > "$engine_results/fmt.log" 2>&1
cargo fmt --manifest-path bench/minima-papers/Cargo.toml >> "$engine_results/fmt.log" 2>&1
cargo test --manifest-path ver1/Cargo.toml --offline --locked -j8 -p cdk-rsx-engine-minima -p cdk-rsx-collections-minima > "$engine_results/native.log" 2>&1
cargo test --manifest-path bench/minima/Cargo.toml --offline --locked -j8 > "$engine_results/native-core.log" 2>&1
cargo test --manifest-path bench/minima-papers/Cargo.toml --offline --locked -j8 > "$engine_results/native-paper.log" 2>&1
cargo check --manifest-path bench/minima-papers/Cargo.toml --offline --locked -j8 --features io-counts > "$engine_results/native-io.log" 2>&1
git diff --check > "$engine_results/diff-check.log" 2>&1
printf 'PASS native engine+collections/core/paper/io; lock released on exit\n'
