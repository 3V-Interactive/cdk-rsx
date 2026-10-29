#!/usr/bin/env bash
# Build the three current SDK apps with canonical native descriptors and typed roots.
set -euo pipefail
factory_root="$(cd "$(dirname "$0")/../.." && pwd)"
source "$factory_root/tools/env.sh"
output="${1:-$factory_root/tests/tmp/sdk-apps/artifacts}"
for app in quickstart shop async-probe; do
  python3 "$ICRUSTMEM_VER1/tools/build-app.py" \
    --manifest-path "$factory_root/tests/canisters/$app/Cargo.toml" \
    --out-dir "$output" --name "$app" --offline --locked
done
python3 "$ICRUSTMEM_VER1/tools/wire_runtime.py" \
  --wasm-tool "$output/async-probe.wasm-tool" \
  --out-dir "$factory_root/tests/pocketic/.generated"
