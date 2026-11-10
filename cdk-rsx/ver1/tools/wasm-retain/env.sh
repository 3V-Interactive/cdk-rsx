#!/usr/bin/env bash
# Source this file for the pinned, workspace-local canister build environment.
source "$(dirname "${BASH_SOURCE[0]}")/../env.sh"
export CARGO_BUILD_TARGET=wasm64-unknown-unknown

# Apply the canonical target profile even in shells with prior RUSTFLAGS.
export RUSTFLAGS="$(python3 - "$ICRUSTMEM_VER1/.cargo/config.toml" <<'PY_PROFILE'
import sys, tomllib
with open(sys.argv[1], 'rb') as source:
    print(' '.join(tomllib.load(source)['target']['wasm64-unknown-unknown']['rustflags']))
PY_PROFILE
)"
