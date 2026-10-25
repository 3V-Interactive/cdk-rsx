#!/usr/bin/env bash
# Build and qualify the current SDK examples through the public Wire client.
set -euo pipefail
factory_root="$(cd "$(dirname "$0")/../.." && pwd)"
source "$factory_root/tools/env.sh"
: "${POCKET_IC_BIN:?Set POCKET_IC_BIN to the qualified PocketIC executable}"
output="${1:-$factory_root/tests/tmp/sdk-apps/artifacts}"
results="${2:-$factory_root/tests/tmp/sdk-apps/$(date -u +%Y%m%dT%H%M%SZ)}"
mkdir -p "$(dirname "$results")"
bash "$factory_root/tests/tools/build-apps.sh" "$output"
node "$factory_root/tests/pocketic/sdk-lifecycle.mjs" \
  --source-root="$factory_root" --pocket-ic="$POCKET_IC_BIN" \
  --quickstart="$output/quickstart" --shop="$output/shop" \
  --async="$output/async-probe" --output="$results"
