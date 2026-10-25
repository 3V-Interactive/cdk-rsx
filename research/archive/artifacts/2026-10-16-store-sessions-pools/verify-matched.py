#!/usr/bin/env python3
from pathlib import Path
import argparse,hashlib,json
p=argparse.ArgumentParser();p.add_argument('phase',choices=['baseline','candidate']);a=p.parse_args()
root=Path(__file__).resolve().parent;repo=root.parents[2]
out=root/'baseline/matched-mofast' if a.phase=='baseline' else root/'matched-mofast'
source=root/'baseline/source' if a.phase=='baseline' else repo
build=json.loads((out/'build.json').read_text())
digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for group in ['artifact_hashes','runner_source_hashes']:
    for path,want in build[group].items():assert digest(out/path)==want,path
for path,want in build['source_manifest'].items():assert digest(source/path)==want,path
report=json.loads((out/'results.json').read_text())
assert report['status']=='complete' and len(report['samples'])==432
assert report['provenance']['runner_sha256']==digest(out/'runner.bin')
assert report['provenance']['build']==build
assert report['provenance']['runner_source_sha256']==digest(out/'runner/src/main.rs')
record={'status':'pass','observations':432,'source_inputs':len(build['source_manifest']),'input_sha256':digest(out/'build.json'),'result_sha256':digest(out/'results.json'),'runner_sha256':digest(out/'runner.bin'),'source_artifact_runner_hashes_rechecked_after_run':True}
(out/'verification.json').write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps(record))
