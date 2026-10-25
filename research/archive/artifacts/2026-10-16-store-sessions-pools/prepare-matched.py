#!/usr/bin/env python3
"""Stage exact matched Map/Queue inputs; the old mo:fast binaries stay immutable."""
from pathlib import Path
import argparse, hashlib, json, shutil

parser=argparse.ArgumentParser()
parser.add_argument('phase', choices=['baseline','candidate'])
args=parser.parse_args()
root=Path(__file__).resolve().parent
repo=root.parents[2]
shared=root/'matched-mofast'
out=root/'baseline/matched-mofast' if args.phase=='baseline' else shared
out.mkdir(parents=True,exist_ok=True)
artifact=out/'artifacts'; artifact.mkdir(exist_ok=True)
bench=root/'baseline/source/bench' if args.phase=='baseline' else repo/'bench'
hashfile=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for name in ['map','queue']:
    original=shared/'artifacts'/f'mofast-{name}.wasm'
    target=artifact/original.name
    if original!=target: shutil.copy2(original,target)
for placement in ['retained','stable']:
    source=(bench/'artifacts'/f'rsx-{placement}.wasm' if args.phase=='baseline'
            else root/'map-search/inputs'/f'rsx-{placement}.wasm')
    shutil.copy2(source,artifact/f'rsx-{placement}.wasm')
    shutil.copy2(bench/'artifacts/collections'/f'deque-{placement}.wasm',artifact/f'deque-{placement}.wasm')
if args.phase=='baseline':
    shutil.copytree(shared/'runner',out/'runner',dirs_exist_ok=True)
source_manifest=(root/'baseline/source.json' if args.phase=='baseline' else root/'final-source.json')
record={
    'phase':args.phase,
    'source_manifest':json.loads(source_manifest.read_text()),
    'source_manifest_sha256':hashfile(source_manifest),
    'mo_fast_origin':json.loads((shared/'mo-fast-origin.json').read_text()),
    'toolchain':(bench/'artifacts/toolchain.txt').read_text(),
    'artifact_hashes':{str(p.relative_to(out)):hashfile(p) for p in sorted(artifact.glob('*.wasm'))},
    'runner_source_hashes':{str(p.relative_to(out)):hashfile(p) for p in sorted((out/'runner').rglob('*')) if p.is_file()},
}
(out/'build.json').write_text(json.dumps(record,indent=2)+'\n')
print(out)
