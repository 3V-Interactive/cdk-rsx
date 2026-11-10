#!/usr/bin/env bash
# Source this file. All mutable paths are private to tests/fuzz/; SDK tools are read only.
FUZZ_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FUZZ_SDK_ROOT="$(cd "$FUZZ_ROOT/../../cdk-rsx/ver1" && pwd)"
FUZZ_CHANNEL="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$FUZZ_SDK_ROOT/rust-toolchain.toml")"
FUZZ_TOOLCHAIN="$FUZZ_CHANNEL-x86_64-unknown-linux-gnu"
FUZZ_COMPILER_ROOT="$FUZZ_SDK_ROOT/.rustup/toolchains/$FUZZ_TOOLCHAIN"
if [[ ! -x "$FUZZ_COMPILER_ROOT/bin/rustc" ]]; then
    echo "The existing pinned SDK compiler is required: $FUZZ_COMPILER_ROOT" >&2
    return 1
fi
export CARGO_HOME="$FUZZ_ROOT/tmp/cargo-home"
export CARGO_TARGET_DIR="$FUZZ_ROOT/tmp/target"
export TMPDIR="$FUZZ_ROOT/tmp/temp"
export XDG_CACHE_HOME="$FUZZ_ROOT/tmp/xdg-cache"
export XDG_CONFIG_HOME="$FUZZ_ROOT/tmp/xdg-config"
export RUSTUP_AUTO_INSTALL=0
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR" "$TMPDIR" "$XDG_CACHE_HOME" "$XDG_CONFIG_HOME"
source "$FUZZ_ROOT/../../tools/env.sh"
export RUSTUP_HOME="$FUZZ_ROOT/tmp/rustup"
export RUSTUP_TOOLCHAIN="$FUZZ_TOOLCHAIN"
mkdir -p "$RUSTUP_HOME/toolchains"
if [[ ! -e "$RUSTUP_HOME/toolchains/$FUZZ_TOOLCHAIN" ]]; then
    ln -s "$FUZZ_COMPILER_ROOT" "$RUSTUP_HOME/toolchains/$FUZZ_TOOLCHAIN"
fi
export RUSTC="$FUZZ_COMPILER_ROOT/bin/rustc"
export RUSTDOC="$FUZZ_COMPILER_ROOT/bin/rustdoc"
export PATH="$FUZZ_ROOT/tmp/tools/bin:$FUZZ_COMPILER_ROOT/bin:$PATH"
export CARGO_NET_OFFLINE=true
export CARGO_INCREMENTAL=0
