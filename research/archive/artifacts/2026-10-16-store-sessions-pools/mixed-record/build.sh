#!/usr/bin/env bash
# Build identical fixture sources against a selected frozen or current Store.
# Arguments: source repo, artifact output directory, Cargo target directory.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
TOOLS_REPO="$(cd "$HERE/../../../.." && pwd)"
SOURCE_REPO="$(cd "$1" && pwd)"
OUT="$2"
TARGET="$3"
mkdir -p "$OUT" "$TARGET"
OUT="$(cd "$OUT" && pwd)"
TARGET="$(cd "$TARGET" && pwd)"
source "$TOOLS_REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$TARGET"

python3 - "$HERE/app" "$OUT/source" "$SOURCE_REPO" <<'PY'
import pathlib, shutil, sys
fixture, output, source = map(pathlib.Path, sys.argv[1:])
output.mkdir(parents=True, exist_ok=True)
shutil.copytree(fixture / 'src', output / 'src', dirs_exist_ok=True)
manifest = (fixture / 'Cargo.toml').read_text()
manifest = manifest.replace('../../../../../ver1', str(source / 'ver1'))
(output / 'Cargo.toml').write_text(manifest)
shutil.copyfile(source / 'ver1/Cargo.lock', output / 'Cargo.lock')
PY

RUSTFLAGS='' cargo build --offline --locked --manifest-path "$SOURCE_REPO/ver1/Cargo.toml" -p cdk-rsx-wasm --release --target "$ICRUSTMEM_HOST_TARGET"
WASM_TOOL="$TARGET/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
cargo generate-lockfile --offline --manifest-path "$OUT/source/Cargo.toml"
python3 - "$OUT/source" "$OUT/source-manifest.json" <<'PY'
import hashlib, json, pathlib, sys
source, output = map(pathlib.Path, sys.argv[1:])
files = sorted(p for p in source.rglob('*') if p.is_file())
output.write_text(json.dumps({str(p.relative_to(source)): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}, indent=2) + '\n')
PY
RUSTFLAGS='' cargo build --offline --locked --manifest-path "$OUT/source/Cargo.toml" --bin candid --release --target "$ICRUSTMEM_HOST_TARGET"
"$TARGET/$ICRUSTMEM_HOST_TARGET/release/candid" > "$OUT/mixed-record.did"
source "$TOOLS_REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$TARGET"
for placement in retained stable; do
    features=()
    if [[ "$placement" == stable ]]; then features=(--features stable); fi
    cargo build --offline --locked --manifest-path "$OUT/source/Cargo.toml" -Zbuild-std=std,panic_abort --lib "${features[@]}" --release --target wasm64-unknown-unknown
    output="$OUT/mixed-record-$placement.wasm"
    "$WASM_TOOL" prepare "$TARGET/wasm64-unknown-unknown/release/cdk_rsx_bench_mixed_record.wasm" "$output" --candid "$OUT/mixed-record.did"
    "$WASM_TOOL" check-candid "$output" "$OUT/mixed-record.did"
    "$WASM_TOOL" inspect "$output" > "$OUT/mixed-record-$placement.inspect.json"
done
rustc -Vv > "$OUT/toolchain.txt"
python3 - "$OUT/source" "$OUT/source-manifest.json" <<'PY'
import hashlib, json, pathlib, sys
source, manifest = map(pathlib.Path, sys.argv[1:])
for relative, expected in json.loads(manifest.read_text()).items():
    assert hashlib.sha256((source / relative).read_bytes()).hexdigest() == expected, relative
print('PASS: staged application source unchanged through native/Wasm builds')
PY
