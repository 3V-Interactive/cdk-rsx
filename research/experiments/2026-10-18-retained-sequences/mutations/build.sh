#!/usr/bin/env bash
set -euo pipefail
root="$(realpath "$1")"
out="$(realpath -m "$2")"
mkdir -p "$out"
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/tmp/2026-10-18-heap-persistence/worktrees/direct/bench/retained-native/target
export CARGO_INCREMENTAL=0
export TMPDIR=/srv/shared/code/icrustmem/tmp/pic-sequences
unset CARGO_ENCODED_RUSTFLAGS
source "$root/ver1/tools/env.sh"
python3 "$root/bench/retained-native/fingerprint.py" > "$out/source-before.json"
RUSTFLAGS='' cargo build --locked --manifest-path "$root/bench/retained-native/Cargo.toml" -p retained-native-runner --bin hash-mutations --release --target "$ICRUSTMEM_HOST_TARGET"
RUSTFLAGS='' cargo build --locked --manifest-path "$root/bench/retained-native/Cargo.toml" -p retained-native-canister --bin candid --release --target "$ICRUSTMEM_HOST_TARGET"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/candid" > "$out/v1.did"
source "$root/ver1/tools/wasm-retain/env.sh"
cargo build --locked --manifest-path "$root/bench/retained-native/Cargo.toml" -Zbuild-std=std,panic_abort -p retained-native-canister --lib --release --target wasm64-unknown-unknown
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/retained_native_canister.wasm" "$out/v1.wasm" --candid "$out/v1.did"
python3 "$root/bench/retained-native/fingerprint.py" > "$out/source-after-build.json"
cmp "$out/source-before.json" "$out/source-after-build.json"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/hash-mutations" "$out/v1.wasm" "$out/results.json"
python3 "$root/bench/retained-native/fingerprint.py" > "$out/source-after-run.json"
cmp "$out/source-before.json" "$out/source-after-run.json"
