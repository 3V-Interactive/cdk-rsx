#!/usr/bin/env bash
set -euo pipefail
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_PANIC
qual=research/experiments/2026-10-17-new-collections/qualification
export RSX_NEW_COLLECTIONS_QUALIFICATION_OUT="$TASK_QUAL_OUT/new-collections"
bash "$qual/build.sh"
python3 "$qual/run.py"
git diff --exit-code -- "$qual/runner/Cargo.lock" "$qual/conversion-canister/Cargo.lock"
