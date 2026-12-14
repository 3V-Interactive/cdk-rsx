#!/usr/bin/env bash
# Usage after sourcing tools/env.sh:
# generate.sh /path/to/leanVM distinct 100 > "$TMPDIR/distinct.bin"
# generate.sh /path/to/leanVM repeating 1500 0 > "$TMPDIR/sphincs-screen.bin"
set -euo pipefail
upstream=${1:?expected a clean leanVM checkout}
pin=05d8a464e96ee79132fdfc3ca9323ea6b427f76f
[[ $(git -C "$upstream" rev-parse HEAD) == "$pin" ]]
[[ -z $(git -C "$upstream" status --porcelain -- crates/{keccak256,lean_sphincs}) ]]
build=$(mktemp -d "${TMPDIR:?source tools/env.sh}/lean-sphincs.XXXXXXXX")
trap 'rm -rf -- "$build"' EXIT
if [[ ${2:-} == repeating ]]; then
    here=$(cd "$(dirname "$0")" && pwd)
    sdk=$(cd "$here/../../../../../cdk-rsx" && pwd)
    lean=$(cd "$upstream/crates/lean_sphincs" && pwd)
    # Isolate the native prepared-key control from the SDK and benchmark workspaces.
    cp "$sdk/Cargo.lock" "$build/Cargo.lock"
    cat > "$build/Cargo.toml" <<EOF
[workspace]
[package]
name = "repeating-sphincs"
version = "0.0.0"
edition = "2024"
publish = false
[[bin]]
name = "repeating-sphincs"
path = "$here/repeating.rs"
[dependencies]
lean_sphincs = { path = "$lean" }
cdk-rsx-crypto-lean-sphincs = { path = "$sdk/crates/crypto/lean-sphincs" }
[profile.release.package.cdk-rsx-crypto-hash]
opt-level = 1
EOF
    cargo run --release --manifest-path "$build/Cargo.toml" --target-dir "$build/target" -- "${@:3}"
    exit
fi
flags=(--edition 2024 -O -C target-cpu=native --out-dir "$build" -L "$build")
rustc "${flags[@]}" --crate-type rlib --crate-name keccak256 "$upstream/crates/keccak256/src/lib.rs"
rustc "${flags[@]}" --crate-type rlib --crate-name lean_sphincs --cfg 'feature="std"' \
    --extern keccak256="$build/libkeccak256.rlib" "$upstream/crates/lean_sphincs/src/lib.rs"
rustc "${flags[@]}" --extern keccak256="$build/libkeccak256.rlib" --extern lean_sphincs="$build/liblean_sphincs.rlib" "$(dirname "$0")/generate.rs"
"$build/generate" "${2:?expected population}" "${3:?expected count}" "${4:-}"
