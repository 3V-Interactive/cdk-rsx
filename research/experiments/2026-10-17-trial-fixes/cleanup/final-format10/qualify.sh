#!/usr/bin/env bash
# Run only after the integrator freezes the final format-10 SDK and gives GO.
set -euo pipefail
TASK_REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../../.." && pwd)"
TASK_LANE="$TASK_REPO_ROOT/research/experiments/2026-10-17-trial-fixes/cleanup/final-format10"
TASK_HELPERS="$(cd "$TASK_LANE/.." && pwd)"
TASK_ARTIFACTS="${1:-$TASK_LANE/artifacts}"
source "$TASK_REPO_ROOT/ver1/tools/env.sh"
unset CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
export CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export POCKET_IC_BIN="$TASK_REPO_ROOT/ver1/tmp/pocketic16/pocket-ic"
python3 "$TASK_LANE/verify-freeze.py" "$TASK_REPO_ROOT" "$TASK_LANE/qualified-source-frozen.json"
mkdir -p "$TASK_ARTIFACTS"
TASK_ARTIFACTS="$(cd "$TASK_ARTIFACTS" && pwd)"

# Complete final-artifact pipelines and native compilation hold the shared lock.
# The actual PocketIC executables below run outside it.
flock "$TASK_REPO_ROOT/ver1/tmp/trial-fixes-build.lock" bash -e -o pipefail -c '
  cd "$1"
  source ver1/tools/env.sh
  bash ver1/tools/wasm-retain/build-apps.sh 2>&1 | tee "$2/canonical-build.log"
  bash ver1/tools/run-standalone.sh --build-only "$3/standalone" 2>&1 | tee "$2/standalone-build.log"
  CARGO_ENCODED_RUSTFLAGS= RUSTFLAGS= cargo build --offline --locked \
    --manifest-path ver1/tests/apps/Cargo.toml --release --bins \
    --target "$ICRUSTMEM_HOST_TARGET" 2>&1 | tee "$2/qualifiers-build.log"
  python3 "$4/archive-canonical.py" "$1" "$3/canonical"
' qualification-build "$TASK_REPO_ROOT" "$TASK_LANE" "$TASK_ARTIFACTS" "$TASK_HELPERS"

cd "$TASK_REPO_ROOT"
python3 "$TASK_HELPERS/run-pocketic.py" \
  --log "$TASK_LANE/canonical-pocketic.log" \
  --receipt "$TASK_LANE/canonical-processes.json" -- \
  "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-app-tests"
cp ver1/tests/apps/report.json "$TASK_ARTIFACTS/canonical/report.json"
python3 "$TASK_HELPERS/run-pocketic.py" \
  --log "$TASK_LANE/standalone-pocketic.log" \
  --receipt "$TASK_LANE/standalone-processes.json" -- \
  "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/standalone" \
  "$TASK_ARTIFACTS/standalone"

python3 "$TASK_LANE/verify-freeze.py" "$TASK_REPO_ROOT" "$TASK_LANE/qualified-source-frozen.json"
