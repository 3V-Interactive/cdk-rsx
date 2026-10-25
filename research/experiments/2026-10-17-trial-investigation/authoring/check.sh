#!/usr/bin/env bash
set -euo pipefail
AUTHORING_LANE="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
AUTHORING_REPO="$(cd -- "$AUTHORING_LANE/../../../.." && pwd)"
source "$AUTHORING_REPO/ver1/tools/env.sh"
export CARGO_BUILD_JOBS=3
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
python3 "$AUTHORING_LANE/check.py"
