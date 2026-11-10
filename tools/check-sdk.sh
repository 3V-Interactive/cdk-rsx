#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/env.sh"
cd "$NEWSTACK_ROOT"
for manifest in cdk-rsx/ver1/Cargo.toml tests/Cargo.toml; do
  cargo fmt --manifest-path "$manifest" -- --check
  cargo metadata --manifest-path "$manifest" --offline --locked --format-version=1 > /dev/null
  cargo test --manifest-path "$manifest" --workspace --offline --locked
done
python3 tests/tools/test-build-app.py
python3 tests/tools/test-wasm-env.py
python3 tests/tools/test-wire-authoring.py
node --test tests/tools/test-wire-client.mjs tests/tools/test-wire-runtime-bytes.mjs tests/tools/test-wire-runtime-references.mjs
npm --prefix tests/pocketic test
python3 tests/tools/check-rsx.py
python3 tools/check-runtimes.py
