#!/usr/bin/env python3
from pathlib import Path
import hashlib,json
accepted=Path(__file__).resolve().parent
repo=accepted.parents[3]
out=accepted/'matched-mofast'
build=json.loads((out/'build.json').read_text())
h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for path,want in build['source_manifest'].items():assert h(repo/path)==want,path
for group in ['artifact_hashes','runner_source_hashes']:
    for path,want in build[group].items():assert h(out/path)==want,path
assert h(out/'runner.bin')==build['runner_sha256']
raw=json.loads((out/'results.json').read_text());assert raw['status']=='complete'
assert raw['provenance']['runner_sha256']==build['runner_sha256'];assert raw['provenance']['build']==build
(out/'verification.json').write_text(json.dumps({'source_inputs':len(build['source_manifest']),'source_unchanged':True,'artifacts_unchanged':True,'runner_unchanged':True,'observations':len(raw['samples']),'raw_sha256':h(out/'results.json')},indent=2)+'\n')
print('PASS',len(raw['samples']),'matched observations')
