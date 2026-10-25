#!/usr/bin/env bash
# Source from any directory. All tooling writes stay within this version.
ICRUSTMEM_VER1="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export CARGO_HOME="$ICRUSTMEM_VER1/.cargo-home"
export CARGO_TARGET_DIR="$ICRUSTMEM_VER1/target"
export TMPDIR="$ICRUSTMEM_VER1/tmp"
export RUSTUP_HOME="$ICRUSTMEM_VER1/.rustup"
ICRUSTMEM_TOOLCHAIN="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$ICRUSTMEM_VER1/rust-toolchain.toml")"
export ICRUSTMEM_TOOLCHAIN
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR" "$TMPDIR"

# Use the same qualified compiler for native tools/tests and canister builds.
if ICRUSTMEM_RUSTC="$(rustup which --toolchain "$ICRUSTMEM_TOOLCHAIN" rustc 2>/dev/null)"; then
    export RUSTC="$ICRUSTMEM_RUSTC"
    export RUSTDOC="$(rustup which --toolchain "$ICRUSTMEM_TOOLCHAIN" rustdoc)"
    export PATH="$(dirname "$ICRUSTMEM_RUSTC"):$PATH"
fi
ICRUSTMEM_HOST_TARGET="$("${RUSTC:-rustc}" -vV | sed -n 's/^host: //p')"
export ICRUSTMEM_HOST_TARGET
export CARGO_BUILD_TARGET="$ICRUSTMEM_HOST_TARGET"
