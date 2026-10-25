#!/usr/bin/env bash
# Focused changed-endpoint qualification; one retained32 control, existing driver.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
OUT="$ROOT/research/experiments/2026-10-18-housekeeping/benchmark-accounting/fourway32"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/bench/target}"
export TMPDIR="${TMPDIR:-$ROOT/tmp/pf32}"
export CDK_RSX_WASM_TARGET=wasm32-unknown-unknown
export CARGO_INCREMENTAL=0
mkdir -p "$TMPDIR" "$OUT/inputs"
# Use the canonical executable so the shared ownership check can reap our server.
cleanup() {
    python3 - "$ROOT" "$TMPDIR" <<'PYTHON'
import importlib.util,pathlib,sys
root,tmp=map(pathlib.Path,sys.argv[1:]);spec=importlib.util.spec_from_file_location('launcher',root/'bench/tools/run-api-shards.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
binary=(root/'ver1/tmp/pocketic16/pocket-ic').resolve()
for port in tmp.glob('pocket_ic_*.port'):
    for server in m.owned_servers(binary,port):
        assert m.stop_server(server,binary,port)['stopped']
PYTHON
}
trap cleanup EXIT
source "$ROOT/ver1/tools/env.sh"
python3 bench/four-way/fingerprint.py > "$OUT/source-before.json"
TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
for revision in v1 v2; do
    features=retained
    if [[ "$revision" == v2 ]]; then features=retained,business-two; fi
    RUSTFLAGS='' cargo build --locked --release --manifest-path bench/four-way/rsx-canister/Cargo.toml --bin candid --target "$ICRUSTMEM_HOST_TARGET" --no-default-features --features "$features"
    "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/candid" > "$OUT/inputs/$revision.did"
    source "$ROOT/ver1/tools/wasm-retain/env.sh"
    cargo build --locked --release --manifest-path bench/four-way/rsx-canister/Cargo.toml --lib -Zbuild-std=std,panic_abort --target "$CDK_RSX_WASM_TARGET" --no-default-features --features "$features"
    "$TOOL" prepare "$CARGO_TARGET_DIR/$CDK_RSX_WASM_TARGET/release/four_way_rsx_canister.wasm" "$OUT/inputs/$revision.wasm" --candid "$OUT/inputs/$revision.did"
    "$TOOL" check-candid "$OUT/inputs/$revision.wasm" "$OUT/inputs/$revision.did"
    "$TOOL" inspect "$OUT/inputs/$revision.wasm" > "$OUT/inputs/$revision.inspect.json"
done
RUSTFLAGS='' cargo build --locked --release --manifest-path bench/four-way/runner/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET"
python3 bench/four-way/fingerprint.py > "$OUT/source-after-build.json"
cmp "$OUT/source-before.json" "$OUT/source-after-build.json"
cat > "$OUT/controls.json" <<'JSON'
[{"name":"rsx-retained","kind":"NativeMap","v1":"inputs/v1.wasm","v2":"inputs/v2.wasm","raw_method":"diagnostic_get","eop":true,"persistent":true,"main_limit_bytes":4294967296,"target":"wasm32-unknown-unknown"}]
JSON
FOUR_WAY_ARCHIVE="$OUT" POCKET_IC_BIN="$(realpath "$ROOT/ver1/tmp/pocketic16/pocket-ic")" BENCH_SIZES=100 BENCH_TRIALS=1 BENCH_JOBS=1 "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/four-way-runner"
python3 bench/four-way/fingerprint.py > "$OUT/source-after-run.json"
cmp "$OUT/source-before.json" "$OUT/source-after-run.json"
sha256sum "$OUT/inputs/"*.wasm "$ROOT/ver1/tmp/pocketic16/pocket-ic" > "$OUT/SHA256SUMS"
