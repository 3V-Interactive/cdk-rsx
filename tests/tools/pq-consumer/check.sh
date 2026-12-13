#!/usr/bin/env bash
# Use a fresh release rehearsal directory, outside the checkout. The stager
# already checked Cargo's resolved paths and checksums for every SDK package.
set -euo pipefail
stage=$(realpath "${1:?expected a packaged SDK stage}")
test -f "$stage/release-inputs.json"
root=$(cd "$(dirname "$0")/../../.." && pwd)
export CARGO_HOME="$stage/consumer-home" CARGO_TARGET_DIR="$stage/pq-target" TMPDIR="$stage/temp"
source "$root/tools/env.sh"
cd "$stage/consumers/pq-consumer"
for mode in default simd; do
    options=(--offline --locked --release)
    feature=-simd128
    if [[ $mode == simd ]]; then
        options+=(--features simd)
        feature=+simd128
    fi
    cargo test "${options[@]}" --lib
    for target in wasm32-unknown-unknown wasm64-unknown-unknown; do
        RUSTFLAGS="-Zcrate-attr=feature(used_with_arg) -Cpanic=abort -Ctarget-feature=$feature" cargo build "${options[@]}" --lib \
            -Zbuild-std=std,panic_abort --target "$target"
        wasm="$CARGO_TARGET_DIR/$target/release/pq_consumer.wasm"
        node --input-type=module - "$wasm" <<'JS'
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
const module = await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const {exports: api} = await WebAssembly.instantiate(module);
assert.equal(api.check(), 1);
JS
        echo "$target $mode PASS"
        sha256sum "$wasm"
    done
done
