#!/usr/bin/env bash
# Frozen source before implementation changes; all targets/toolchains remain shared.
set -euo pipefail
EVIDENCE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$EVIDENCE/../../.." && pwd)"
BASE="$EVIDENCE/baseline"
SOURCE="$BASE/source"
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
mkdir -p "$TMPDIR" "$SOURCE/bench/artifacts/collections"
RUSTFLAGS='' cargo build --locked --manifest-path "$SOURCE/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cp "$WASM_TOOL" "$BASE/wasm-tool"
RUSTFLAGS='' cargo build --locked --manifest-path "$SOURCE/bench/Cargo.toml" -p cdk-rsx-bench-candid --release --target "$ICRUSTMEM_HOST_TARGET"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
RUSTFLAGS='' cargo build --manifest-path "$BASE/collections-runner/Cargo.toml" --release --target "$ICRUSTMEM_HOST_TARGET"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/sessions-pools-baseline-collections" "$BASE/collections-runner.bin"
source "$REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
cd "$SOURCE/bench"
for kind in retained stable; do
    "$CANDID_TOOL" "$kind" > "artifacts/rsx-$kind.did"
    cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-map-$kind" --release --target wasm64-unknown-unknown
    "$BASE/wasm-tool" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_map_$kind.wasm" "artifacts/rsx-$kind.wasm" --candid "artifacts/rsx-$kind.did"
done
for kind in set deque history-ring append-log node-store rtree cell blob; do
    "$CANDID_TOOL" "$kind" > "artifacts/collections/$kind.did"
    for placement in retained stable; do
        features=()
        if [[ "$placement" == stable ]]; then features=(--features stable); fi
        cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-$kind" "${features[@]}" --release --target wasm64-unknown-unknown
        output="artifacts/collections/$kind-$placement.wasm"
        "$BASE/wasm-tool" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_${kind//-/_}.wasm" "$output" --candid "artifacts/collections/$kind.did"
        "$BASE/wasm-tool" check-candid "$output" "artifacts/collections/$kind.did"
    done
done
rustc -Vv > artifacts/toolchain.txt
python3 - "$BASE" <<'PY'
from pathlib import Path
import hashlib,json,sys
base=Path(sys.argv[1]); source=base/'source'; manifest=json.loads((base/'source.json').read_text())
for path,want in manifest.items():
    assert hashlib.sha256((source/path).read_bytes()).hexdigest()==want,path
files=list((source/'bench/artifacts').rglob('*'))+[base/'collections-runner.bin',base/'wasm-tool']
evidence={str(p.relative_to(base)):hashlib.sha256(p.read_bytes()).hexdigest() for p in files if p.is_file()}
(base/'build.json').write_text(json.dumps({'source_manifest_sha256':hashlib.sha256((base/'source.json').read_bytes()).hexdigest(),'artifacts':evidence},indent=2)+'\n')
print('Frozen baseline source verified; artifact build complete.')
PY
