#!/usr/bin/env bash
# Source from any directory. Caller-selected Cargo/temp paths remain in effect.
ICRUSTMEM_VER1="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export CARGO_HOME="${CARGO_HOME:-$ICRUSTMEM_VER1/.cargo-home}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ICRUSTMEM_VER1/target}"
export TMPDIR="${TMPDIR:-$ICRUSTMEM_VER1/tmp}"
export RUSTUP_HOME="$ICRUSTMEM_VER1/.rustup"
ICRUSTMEM_TOOLCHAIN="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$ICRUSTMEM_VER1/rust-toolchain.toml")"
export ICRUSTMEM_TOOLCHAIN
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR" "$TMPDIR"
# Cargo includes the registry's source path in dependency fingerprints. Shared
# caches reached through worktree symlinks must keep the same physical address.
export CARGO_HOME="$(cd "$CARGO_HOME" && pwd -P)"
if [[ -d "$RUSTUP_HOME" ]]; then
    export RUSTUP_HOME="$(cd "$RUSTUP_HOME" && pwd -P)"
fi

# Use the same qualified compiler for native tools/tests and canister builds.
if ICRUSTMEM_RUSTC="$(rustup which --toolchain "$ICRUSTMEM_TOOLCHAIN" rustc 2>/dev/null)"; then
    export RUSTC="$ICRUSTMEM_RUSTC"
    export RUSTDOC="$(rustup which --toolchain "$ICRUSTMEM_TOOLCHAIN" rustdoc)"
    export PATH="$(dirname "$ICRUSTMEM_RUSTC"):$PATH"
fi
ICRUSTMEM_HOST_TARGET="$("${RUSTC:-rustc}" -vV | sed -n 's/^host: //p')"
export ICRUSTMEM_HOST_TARGET
export CARGO_BUILD_TARGET="$ICRUSTMEM_HOST_TARGET"
# Shared targets can contain artifacts built from another checkout with newer
# mtimes. The pinned Cargo needs both the feature gate and content selection.
export CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true
export CARGO_BUILD_FINGERPRINT=content
# A prior Cargo invocation must not override the explicit flags of our builders.
unset CARGO_ENCODED_RUSTFLAGS
