#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../../.." && pwd)"
OUT="$HERE/mixed-record"
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
WASM_TOOL="$HERE/wasm-tool"
cargo generate-lockfile --offline --manifest-path "$OUT/source/Cargo.toml"
python3 - "$HERE/baseline/mixed-record/source/Cargo.lock" "$OUT/source/Cargo.lock" <<'PYLOCK'
import sys,tomllib
from pathlib import Path
old,new=(tomllib.loads(Path(p).read_text()) for p in sys.argv[1:])
registry=lambda v: sorted((p['name'],p['version'],p.get('source'),p.get('checksum')) for p in v['package'] if p.get('source'))
assert registry(old)==registry(new), 'external dependency set changed'
print('PASS: unchanged external dependency versions/checksums')
PYLOCK
python3 - "$OUT" <<'PYMANIFEST'
import hashlib,json,sys
from pathlib import Path
out=Path(sys.argv[1]); source=out/'source'
(out/'source-manifest.json').write_text(json.dumps({str(p.relative_to(source)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(source.rglob('*')) if p.is_file()},indent=2)+'\n')
PYMANIFEST
RUSTFLAGS='' cargo build --offline --locked --manifest-path "$OUT/source/Cargo.toml" --bin candid --release --target "$ICRUSTMEM_HOST_TARGET"
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/candid" > "$OUT/mixed-record.did"
source "$REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target" TMPDIR="$REPO/bench/tmp"
for placement in retained stable; do
    features=()
    if [[ "$placement" == stable ]]; then features=(--features stable); fi
    cargo build --offline --locked --manifest-path "$OUT/source/Cargo.toml" -Zbuild-std=std,panic_abort --lib "${features[@]}" --release --target wasm64-unknown-unknown
    output="$OUT/mixed-record-$placement.wasm"
    "$WASM_TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/cdk_rsx_bench_mixed_record.wasm" "$output" --candid "$OUT/mixed-record.did"
    "$WASM_TOOL" check-candid "$output" "$OUT/mixed-record.did"
    "$WASM_TOOL" inspect "$output" > "$OUT/mixed-record-$placement.inspect.json"
done
rustc -Vv > "$OUT/toolchain.txt"
python3 "$HERE/source-inputs.py" verify
