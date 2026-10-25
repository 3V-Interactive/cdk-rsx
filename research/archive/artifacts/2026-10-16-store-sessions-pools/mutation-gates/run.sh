#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SERVER="$(realpath "$1")"
REPO="$(cd "$HERE/../../../.." && pwd)"
export TMPDIR="$REPO/bench/tmp"
mkdir -p "$TMPDIR"
OUT="$HERE/results.json"
[[ ! -e "$OUT" ]] || { echo "results already exist" >&2; exit 1; }
python3 - "$HERE" <<'PYINPUT'
import hashlib,json,sys
from pathlib import Path
root=Path(sys.argv[1])
inputs=[]
for label in ["baseline","final"]:
    at=root/"inputs"/label
    recorded=json.loads((at/"sha256.json").read_text())
    for name,digest in recorded.items():
        assert hashlib.sha256((at/name).read_bytes()).hexdigest()==digest,name
    for placement in ["retained","stable"]:
        wasm=at/f"{placement}.wasm"
        inputs.append({"label":f"{label}-{placement}","wasm":str(wasm),"sha256":recorded[wasm.name],"build_manifest_sha256":hashlib.sha256((at/"sha256.json").read_bytes()).hexdigest(),"source_manifest_sha256":recorded["source-before.json"]})
config=root/"run-inputs.json"
assert not config.exists(),"refusing to overwrite previous inputs"
config.write_text(json.dumps(inputs,indent=2)+"\n")
PYINPUT
"$HERE/inputs/final/runner" "$HERE/run-inputs.json" "$SERVER" "$OUT" | tee "$HERE/run.log"
python3 - "$HERE" <<'PYINPUT'
import hashlib,json,sys
from pathlib import Path
root=Path(sys.argv[1])
for label in ["baseline","final"]:
    at=root/"inputs"/label
    for name,digest in json.loads((at/"sha256.json").read_text()).items():
        assert hashlib.sha256((at/name).read_bytes()).hexdigest()==digest,name
PYINPUT
