#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
Q="${RSX_QUALIFICATION_DIR:-$ROOT/research/artifacts/2026-10-16-compact-access/qualification}"
source "$ROOT/ver1/tools/env.sh"
export CARGO_INCREMENTAL=0
cd "$ROOT/ver1"
python3 "$Q/freeze.py" verify
cargo fmt --all -- --check > "$Q/format.log" 2>&1
python3 tools/check-rsx.py > "$Q/source-policy.log" 2>&1
cargo metadata --locked --format-version=1 > "$Q/cargo-metadata.json"
cargo test --workspace --all-features --no-fail-fast > "$Q/native-all.log" 2>&1
cargo test -p shop-canister --no-default-features > "$Q/shop-v1.log" 2>&1
cargo test -p cdk-rsx-store --no-default-features > "$Q/store-no-derive.log" 2>&1
cargo test -p cdk-rsx-collections --no-default-features > "$Q/collections-no-derive.log" 2>&1
python3 tools/check-codec-contracts.py > "$Q/static-contracts.log" 2>&1
python3 tools/check-wasm-contracts.py > "$Q/wasm-contracts.log" 2>&1
python3 "$Q/freeze.py" verify
bash tools/wasm-retain/build-apps.sh > "$Q/apps-build.log" 2>&1
bash tools/wasm-retain/build.sh > "$Q/ic-build.log" 2>&1
cargo build --manifest-path tests/apps/Cargo.toml --release > "$Q/apps-runner-build.log" 2>&1
cargo build --manifest-path tests/ic/Cargo.toml --release > "$Q/ic-runner-build.log" 2>&1
cp "target/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-app-tests" "$Q/apps-runner.bin"
cp "target/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-ic-tests" "$Q/ic-runner.bin"
tar -czf "$Q/apps-artifacts.tar.gz" -C target ic-apps
tar -czf "$Q/ic-artifacts.tar.gz" -C target ic
python3 "$Q/freeze.py" verify
printf '%s\n' 'Native, static, builds PASS; frozen runners and 13 Wasms ready for PocketIC.'
