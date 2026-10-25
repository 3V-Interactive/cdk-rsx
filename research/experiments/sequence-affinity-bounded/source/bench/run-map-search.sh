#!/usr/bin/env bash
# Focused matched 100k Map lookup / seek-stream / predicate / single-insert cohort.
set -euo pipefail
BENCH_ROOT="$(cd "$(dirname "$0")" && pwd)"
RSX_ROOT="$(cd "$BENCH_ROOT/.." && pwd)"
ARCHIVE="${MAP_SEARCH_ARCHIVE:-$RSX_ROOT/research/artifacts/$(date -u +%Y-%m-%d-%H%M%S)-map-100k}"
ARCHIVE="$(realpath -m "$ARCHIVE")"
case "$ARCHIVE" in "$RSX_ROOT"/*) ;; *) echo "Archive must be inside $RSX_ROOT" >&2; exit 1;; esac
# Completed evidence is immutable. Give every invocation a new directory.
if [[ -e "$ARCHIVE" ]]; then
    echo "Archive already exists: $ARCHIVE; choose a new MAP_SEARCH_ARCHIVE" >&2
    exit 1
fi
export MAP_SEARCH_ARCHIVE="$ARCHIVE"
source "$RSX_ROOT/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target"
export TMPDIR="$BENCH_ROOT/tmp"
mkdir -p "$TMPDIR" "$ARCHIVE/inputs" "$BENCH_ROOT/artifacts"
cd "$BENCH_ROOT"
python3 tools/fingerprint.py
cp artifacts/source-manifest.json artifacts/source-before-map-search-build.json
cp artifacts/source-manifest.json "$ARCHIVE/source-before-build.json"
cd "$RSX_ROOT/ver1"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cd "$BENCH_ROOT"
RUSTFLAGS='' cargo build --locked -p cdk-rsx-bench-candid -p cdk-rsx-map-bench-runner --bin cdk-rsx-bench-candid --bin map-search --release --target "$ICRUSTMEM_HOST_TARGET"
CANDID_TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-bench-candid"
source "$RSX_ROOT/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$BENCH_ROOT/target"
export TMPDIR="$BENCH_ROOT/tmp"
for kind in retained stable; do
    "$CANDID_TOOL" "$kind" > "$ARCHIVE/inputs/rsx-$kind.did"
    cargo build --locked -Zbuild-std=std,panic_abort -p "cdk-rsx-bench-map-$kind" --release --target wasm64-unknown-unknown
    "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_map_$kind.wasm" "$ARCHIVE/inputs/rsx-$kind.wasm" --candid "$ARCHIVE/inputs/rsx-$kind.did"
    "$WASM_TOOL" check-candid "$ARCHIVE/inputs/rsx-$kind.wasm" "$ARCHIVE/inputs/rsx-$kind.did"
    "$WASM_TOOL" inspect "$ARCHIVE/inputs/rsx-$kind.wasm" > "$ARCHIVE/inputs/rsx-$kind.inspect.json"
done
rustc -Vv > "$ARCHIVE/inputs/toolchain.txt"
python3 "$BENCH_ROOT/reference/mo-fast/map-search-100k/build.py"
cp -a "$BENCH_ROOT/reference/mo-fast/map-search-100k" "$ARCHIVE/inputs/mo-fast-source"
cp "$BENCH_ROOT/reference/mo-fast/map-search-100k/artifacts/mofast-map-search.wasm" "$ARCHIVE/inputs/mofast-map-search.wasm"
cp "$BENCH_ROOT/artifacts/upstream/stable-map.wasm" "$ARCHIVE/inputs/upstream-stable-map.wasm"
cp "$BENCH_ROOT/artifacts/upstream/managed-map.wasm" "$ARCHIVE/inputs/upstream-managed-map.wasm"
cp "$BENCH_ROOT/artifacts/upstream/toolchain.txt" "$ARCHIVE/inputs/upstream-toolchain.txt"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/map-search" "$ARCHIVE/map-search-runner"
python3 tools/fingerprint.py
cmp artifacts/source-before-map-search-build.json artifacts/source-manifest.json
cp artifacts/source-manifest.json "$ARCHIVE/source-after-build.json"
python3 - "$BENCH_ROOT" "$ARCHIVE" <<'PY'
import hashlib,json,sys,tarfile
from pathlib import Path
root=Path(sys.argv[1]); archive=Path(sys.argv[2])
manifest=json.loads((archive/'source-before-build.json').read_text())
previous=json.loads((root/'results/store-final-map-after.json').read_text())
old_source={path:digest for path,digest in previous['provenance']['source_manifest'].items() if path.startswith('../../cdk-rs-bench/')}
assert old_source, 'missing archived upstream source provenance'
for path,digest in old_source.items():
    assert hashlib.sha256((root/path).read_bytes()).hexdigest()==digest, path
artifacts={name:item for name,item in previous['artifacts'].items() if name.startswith('upstream')}
for name,item in artifacts.items():
    assert hashlib.sha256((root/item['path']).read_bytes()).hexdigest()==item['sha256'], name
upstream={'origin':'bench/results/store-final-map-after.json','origin_sha256':hashlib.sha256((root/'results/store-final-map-after.json').read_bytes()).hexdigest(),'source_manifest':old_source,'artifacts':artifacts,'toolchain':previous['provenance']['toolchain']}
(archive/'inputs/upstream-provenance.json').write_text(json.dumps(upstream,indent=2)+'\n')
with tarfile.open(archive/'source.tar.gz','w:gz') as out:
    for path in manifest:
        file=(root/path).resolve()
        # Preserve logical sibling-tree paths while never writing outside this repository.
        out.add(file,arcname=file.relative_to(root.parent.parent))
PY
"$ARCHIVE/map-search-runner"
python3 tools/fingerprint.py
cmp artifacts/source-before-map-search-build.json artifacts/source-manifest.json
cp artifacts/source-manifest.json "$ARCHIVE/source-after-run.json"
