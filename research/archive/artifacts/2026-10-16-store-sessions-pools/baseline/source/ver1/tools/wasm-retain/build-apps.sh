#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/env.sh"
bash "$ICRUSTMEM_VER1/tools/wasm-retain/setup.sh"
source "$(dirname "$0")/env.sh"
mkdir -p "$TMPDIR" "$ICRUSTMEM_VER1/target/ic-apps"
cd "$ICRUSTMEM_VER1"
python3 tools/source-manifest.py target/ic-apps/source-before-build.sha256
RUSTFLAGS='' cargo build -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
RSX_WASM="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
RSX_CANDID="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-candid"
cd "$ICRUSTMEM_VER1"
rustup run "$ICRUSTMEM_TOOLCHAIN" rustc -Vv > target/ic-apps/toolchain.txt
for revision in 1 2; do
    features=()
    if [[ "$revision" == 2 ]]; then
      features=(--features revision-two)
    fi
    RUSTFLAGS='' cargo build -p cdk-rsx-candid --release --target "$ICRUSTMEM_HOST_TARGET" "${features[@]}"
    for app in quickstart shop workflow world async-probe; do
    "$RSX_CANDID" "$app" > "target/ic-apps/$app-v$revision.did"
    rustup run "$ICRUSTMEM_TOOLCHAIN" cargo build \
      -Z build-std=std,panic_abort -p "$app-canister" \
      --target wasm64-unknown-unknown --release "${features[@]}"
    "$RSX_WASM" prepare \
      "target/wasm64-unknown-unknown/release/${app//-/_}_canister.wasm" \
      "target/ic-apps/$app-v$revision.wasm" \
      --candid "target/ic-apps/$app-v$revision.did"
    "$RSX_WASM" inspect "target/ic-apps/$app-v$revision.wasm" > "target/ic-apps/$app-v$revision.inspect.json"
    "$RSX_WASM" check-candid \
      "target/ic-apps/$app-v$revision.wasm" "target/ic-apps/$app-v$revision.did"
  done
done
sha256sum target/ic-apps/{quickstart,shop,workflow,world,async-probe}-v{1,2}.{wasm,did,memory.json,inspect.json} target/ic-apps/toolchain.txt > target/ic-apps/SHA256SUMS

python3 tools/source-manifest.py target/ic-apps/source-after-build.sha256
cmp target/ic-apps/source-before-build.sha256 target/ic-apps/source-after-build.sha256
