#!/usr/bin/env bash
set -euo pipefail
root=/srv/shared/code/icrustmem
cd "$root"
exec 9>"$root/playground/minima-opt-20261021/native.lock"
flock 9
export CARGO_TARGET_DIR="$root/playground/minima-collections-20261021/targets/main-native"
export CARGO_BUILD_JOBS=16
source ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --format-version 1 --offline --locked > "$root/playground/minima-r4-20261022/results/main-native-metadata.json"
cargo fmt --manifest-path ver1/Cargo.toml -p cdk-rsx-engine-minima -p cdk-rsx-collections-minima --check
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-engine-minima -p cdk-rsx-collections-minima --offline --locked
cargo test --manifest-path bench/minima/Cargo.toml --offline --locked
cargo test --manifest-path bench/minima-papers/Cargo.toml --offline --locked
cargo test --manifest-path bench/minima-papers/Cargo.toml --features io-counts --offline --locked
git diff --check
