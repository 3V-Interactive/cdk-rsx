#!/usr/bin/env bash
set -euo pipefail
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_RELEASE_PANIC
export ICRUSTMEM_IC_REPORT=tmp/store-next-memory-demo.json
bash ver1/tools/wasm-retain/smoke.sh
cp "ver1/$ICRUSTMEM_IC_REPORT" "$TASK_QUAL_OUT/memory-demo-report.json"
mkdir "$TASK_QUAL_OUT/memory-demo-artifacts"
cp ver1/target/ic/memory-demo-{v1,v2,stable-placement}.{wasm,memory.json,inspect.json}   ver1/target/ic/{SHA256SUMS,toolchain.txt,source-before-build.sha256,source-after-build.sha256}   "$TASK_QUAL_OUT/memory-demo-artifacts/"
