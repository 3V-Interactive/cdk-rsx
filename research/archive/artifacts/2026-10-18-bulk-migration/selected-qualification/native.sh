#!/usr/bin/env bash
set -euo pipefail
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_PANIC
bash ver1/tools/check.sh
cargo test --offline --locked --target "$ICRUSTMEM_HOST_TARGET" --all-features   --manifest-path ver1/tests/fixtures/recursive-folders/Cargo.toml
