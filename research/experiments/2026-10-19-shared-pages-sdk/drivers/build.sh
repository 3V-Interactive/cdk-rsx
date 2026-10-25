#!/usr/bin/env bash
set -euo pipefail
ROOT=/srv/shared/code/icrustmem
ARCHIVE="$ROOT/rrt/tmp/perf-round9/shared-pages-sdk/main-be687a22"
DRIVERS="$ROOT/rrt/tmp/perf-round9/shared-pages-sdk"
cd "$ROOT"
export CARGO_TARGET_DIR="$ROOT/rrt/tmp/perf-round1/sdk-app-target"
export CARGO_HOME="$ROOT/ver1/.cargo-home"
export CARGO_INCREMENTAL=0
unset CARGO_ENCODED_RUSTFLAGS
source "$ROOT/ver1/tools/wasm-retain/env.sh"
python3 "$DRIVERS/fingerprint.py" "$ROOT" > "$ARCHIVE/source-before.json"
git rev-parse HEAD > "$ARCHIVE/git-head.txt"
rustc -Vv > "$ARCHIVE/toolchain.txt"
cargo metadata --locked --offline --format-version 1 --manifest-path ver1/Cargo.toml > /dev/null
cargo metadata --locked --offline --format-version 1 --manifest-path bench/app-scenarios/Cargo.toml > /dev/null
RUSTFLAGS='' cargo build --locked --offline --release --manifest-path ver1/Cargo.toml -p cdk-rsx-wasm --target "$ICRUSTMEM_HOST_TARGET"
RUSTFLAGS='' cargo build --locked --offline --release --manifest-path bench/app-scenarios/Cargo.toml -p app-scenarios-runner -p app-scenarios-instrument --target "$ICRUSTMEM_HOST_TARGET"
TOOL="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/cdk-rsx-wasm"
OBSERVER="$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/app-scenarios-instrument"
cp "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/app-scenarios-runner" "$ARCHIVE/runner"
for backend in retained stable heap; do
 output="$ARCHIVE/inputs/rsx-$backend"
 RUSTFLAGS='' cargo build --locked --offline --release --manifest-path bench/app-scenarios/Cargo.toml -p app-scenarios-rsx-canister --bin wire --target "$ICRUSTMEM_HOST_TARGET" --no-default-features --features "$backend"
 "$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/wire" > "$output.wire.json"
 source "$ROOT/ver1/tools/wasm-retain/env.sh"
 cargo build --locked --offline --release --manifest-path bench/app-scenarios/Cargo.toml -p app-scenarios-rsx-canister --lib -Zbuild-std=std,panic_abort --target wasm64-unknown-unknown --no-default-features --features "$backend"
 "$TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/app_scenarios_rsx_canister.wasm" "$output.original.wasm" --wire-interface "$output.wire.json"
 "$TOOL" check-wire "$output.original.wasm" "$output.wire.json"
 "$OBSERVER" "$output.original.wasm" "$output.wasm" wire
done
python3 - "$ROOT" "$ARCHIVE" <<'PY'
import hashlib,json,shutil,sys
from pathlib import Path
root=Path(sys.argv[1]);archive=Path(sys.argv[2]);baseline=root/'rrt/tmp/perf-round9/unified-screen/combined-main'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
historical=json.loads((baseline/'artifacts.json').read_text())
for suffix in ['.wasm','.original.wasm','.instructions.json']:
    rel='inputs/upstream-stable'+suffix;src=baseline/rel
    assert sha(src)==historical[rel]['sha256']
    dst=archive/rel if suffix!='.instructions.json' else archive/'inputs/upstream-stable.historical.instructions.json'
    shutil.copyfile(src,dst);assert sha(dst)==sha(src)
original=archive/'inputs/upstream-stable.original.wasm';observed=archive/'inputs/upstream-stable.wasm'
old=archive/'inputs/upstream-stable.historical.instructions.json';proof=json.loads(old.read_text())
assert proof['input_sha256']==sha(original) and proof['output_sha256']==sha(observed)
assert proof['format']=='four-way-whole-instructions-v1' and proof['memory64'] is False
proof['response_protocol']='reference-candid'
proof['metadata_sidecar']={'purpose':'Declare the actual immutable six-Candid-argument observer ABI for the current dual-protocol native runner; guest bytes and original historical receipt unchanged.','original_receipt':str(baseline/'inputs/upstream-stable.instructions.json'),'original_receipt_sha256':sha(old),'input_sha256':sha(original),'output_sha256':sha(observed),'historical_source':str(baseline)}
(archive/'inputs/upstream-stable.instructions.json').write_text(json.dumps(proof,indent=2)+'\n')
controls=[]
for name in ['rsx-retained','rsx-stable','rsx-heap','upstream-stable']:
    p=archive/'inputs'/f'{name}.wasm';o=archive/'inputs'/f'{name}.original.wasm';receipt=p.with_suffix('.instructions.json');memory64=name!='upstream-stable'
    pproof=json.loads(receipt.read_text());protocol='wire' if memory64 else 'reference-candid'
    assert pproof['memory64']==memory64 and pproof['response_protocol']==protocol
    assert pproof['input_sha256']==sha(o) and pproof['output_sha256']==sha(p)
    controls.append(dict(name=name,protocol=protocol,wasm=str(p),original=str(o),target='wasm64-unknown-unknown' if memory64 else 'wasm32-unknown-unknown',memory64=memory64,persistent=name!='rsx-heap',receipt=str(receipt)))
(archive/'controls.json').write_text(json.dumps(controls,indent=2)+'\n')
artifacts={str(p.relative_to(archive)):{'bytes':p.stat().st_size,'sha256':sha(p)} for p in sorted((archive/'inputs').iterdir()) if p.is_file()}
artifacts['runner']={'bytes':(archive/'runner').stat().st_size,'sha256':sha(archive/'runner')}
(archive/'artifacts.json').write_text(json.dumps(artifacts,indent=2)+'\n')
PY
python3 "$DRIVERS/fingerprint.py" "$ROOT" > "$ARCHIVE/source-after-build.json"
cmp "$ARCHIVE/source-before.json" "$ARCHIVE/source-after-build.json"
