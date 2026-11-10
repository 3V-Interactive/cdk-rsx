#!/usr/bin/env bash
set -euo pipefail
FIXTURE_ROOT="$(cd "$(dirname "$0")" && pwd)"
REPOSITORY_ROOT="$(cd "$FIXTURE_ROOT/../../.." && pwd)"
export CARGO_TARGET_DIR="$FIXTURE_ROOT/target"
export TMPDIR="$REPOSITORY_ROOT/tmp/pic-upstream-build"
source "$REPOSITORY_ROOT/cdk-rsx/ver1/tools/env.sh"
export RUSTFLAGS='-Cpanic=abort -Ctarget-feature=+simd128'
mkdir -p "$FIXTURE_ROOT/artifacts" "$FIXTURE_ROOT/evidence"
cd "$FIXTURE_ROOT"
python3 fingerprint.py > evidence/source-before.json
rustc -Vv > evidence/toolchain.txt
cargo tree --locked --offline > evidence/dependency-tree.txt
for revision in v1 v2; do
    features=()
    if [[ "$revision" = v2 ]]; then features=(--features business-two); fi
    cargo build --locked --offline -Zbuild-std=std,panic_abort --release --target wasm32-unknown-unknown "${features[@]}" > "evidence/build-$revision.log" 2>&1
    cp target/wasm32-unknown-unknown/release/upstream_four_way_map.wasm "artifacts/$revision.wasm"
done
python3 fingerprint.py > evidence/source-build.json
cmp evidence/source-before.json evidence/source-build.json
python3 - <<'PY'
import hashlib,json
from pathlib import Path
artifacts={p.name:{'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'bytes':p.stat().st_size} for p in sorted(Path('artifacts').glob('*.wasm'))}
assert artifacts['v1.wasm']['sha256'] != artifacts['v2.wasm']['sha256']
Path('evidence/artifacts.json').write_text(json.dumps(artifacts,indent=2)+'\n')
print(json.dumps(artifacts,indent=2))
PY
