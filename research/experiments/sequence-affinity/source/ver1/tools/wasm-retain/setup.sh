#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/env.sh"
# wasm64 is a tier-3 Rust target: its standard library must be built from source.
# The toolchain and its sources are installed locally, never into global rustup.
if ! rustup run "$ICRUSTMEM_TOOLCHAIN" rustc --version >/dev/null 2>&1; then
    rustup toolchain install "$ICRUSTMEM_TOOLCHAIN" --profile minimal \
        --component rust-src --component clippy --component rustfmt --no-self-update
fi
sysroot="$(rustup run "$ICRUSTMEM_TOOLCHAIN" rustc --print sysroot)"
if [[ ! -f "$sysroot/lib/rustlib/src/rust/library/Cargo.toml" ]]; then
    rustup component add rust-src --toolchain "$ICRUSTMEM_TOOLCHAIN"
fi
