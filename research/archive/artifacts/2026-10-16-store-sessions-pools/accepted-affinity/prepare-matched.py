#!/usr/bin/env python3
from pathlib import Path
import hashlib,json,shutil
accepted=Path(__file__).resolve().parent
previous=accepted.parent
out=accepted/'matched-mofast'
assert not out.exists(),'refuse overwriting cohort inputs'
(out/'artifacts').mkdir(parents=True)
shutil.copytree(previous/'matched-mofast/runner',out/'runner')
shutil.copy2(previous/'matched-mofast/runner.bin',out/'runner.bin')
for name in ['map','queue']:
    shutil.copy2(previous/'matched-mofast/artifacts'/f'mofast-{name}.wasm',out/'artifacts'/f'mofast-{name}.wasm')
for placement in ['retained','stable']:
    shutil.copy2(accepted/'inputs'/f'rsx-{placement}.wasm',out/'artifacts'/f'rsx-{placement}.wasm')
    shutil.copy2(accepted/'inputs/collections'/f'deque-{placement}.wasm',out/'artifacts'/f'deque-{placement}.wasm')
h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
record={'phase':'accepted-bounded-affinity','source_manifest':json.loads((accepted/'final-source.json').read_text()),'source_manifest_sha256':h(accepted/'final-source.json'),'mo_fast_origin':json.loads((previous/'matched-mofast/mo-fast-origin.json').read_text()),'toolchain':(accepted/'inputs/toolchain.txt').read_text(),'artifact_hashes':{str(p.relative_to(out)):h(p) for p in sorted((out/'artifacts').glob('*.wasm'))},'runner_source_hashes':{str(p.relative_to(out)):h(p) for p in sorted((out/'runner').rglob('*')) if p.is_file()},'runner_sha256':h(out/'runner.bin'),'runner_origin':'../../matched-mofast/runner.bin'}
(out/'build.json').write_text(json.dumps(record,indent=2)+'\n')
print(out)
