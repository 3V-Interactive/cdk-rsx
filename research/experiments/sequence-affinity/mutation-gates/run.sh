#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../../../.." && pwd)"
ORIGINAL="$REPO/research/artifacts/2026-10-16-store-sessions-pools/mutation-gates"
SERVER="$(realpath "$1")"
[[ ! -e "$HERE/results.json" ]] || { echo "results already exist" >&2; exit 1; }
python3 - "$HERE" "$ORIGINAL" <<'PYCONFIG'
import hashlib,json,sys
from pathlib import Path
here,original=map(Path,sys.argv[1:])
inputs=[]
app_contract=None
for label,at in [("baseline",original/"inputs/baseline"),("current-final",original/"inputs/final"),("affinity",here/"inputs/affinity")]:
    hashes=json.loads((at/"sha256.json").read_text())
    for name,digest in hashes.items():
        assert hashlib.sha256((at/name).read_bytes()).hexdigest()==digest,name
    prepared=json.loads((at/"prepared.json").read_text())
    app={k:v for k,v in prepared["fixture"].items() if k.startswith(("canister/","protocol/"))}
    if app_contract is None:app_contract=app
    assert app==app_contract,"application/protocol source differs across Store variants"
    for placement in ["retained","stable"]:
        wasm=at/f"{placement}.wasm"
        inputs.append({"label":f"{label}-{placement}","wasm":str(wasm),"sha256":hashes[wasm.name],"build_manifest_sha256":hashlib.sha256((at/"sha256.json").read_bytes()).hexdigest(),"source_manifest_sha256":hashes["source-before.json"]})
assert not (here/"run-inputs.json").exists()
(here/"run-inputs.json").write_text(json.dumps(inputs,indent=2)+"\n")
(here/"matched-app-source.json").write_text(json.dumps(app_contract,indent=2)+"\n")
PYCONFIG
"$HERE/inputs/affinity/runner" "$HERE/run-inputs.json" "$SERVER" "$HERE/results.json" | tee "$HERE/run.log"
python3 - "$HERE" "$ORIGINAL" <<'PYCONFIG'
import hashlib,json,sys
from pathlib import Path
here,original=map(Path,sys.argv[1:])
for at in [original/"inputs/baseline",original/"inputs/final",here/"inputs/affinity"]:
    for name,digest in json.loads((at/"sha256.json").read_text()).items():
        assert hashlib.sha256((at/name).read_bytes()).hexdigest()==digest,name
PYCONFIG
