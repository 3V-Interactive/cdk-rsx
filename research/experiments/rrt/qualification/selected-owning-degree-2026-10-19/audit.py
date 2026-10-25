#!/usr/bin/env python3
"""Replay archived native degree events without rebuilding or running workflows."""
import gzip,hashlib,io,json
from pathlib import Path
import tarfile
from types import SimpleNamespace
p=Path(__file__).resolve().parent;r=json.loads((p/'receipt.json').read_text());sha=lambda b:hashlib.sha256(b).hexdigest();blob=(p/r['archive']['path']).read_bytes();assert sha(blob)==r['archive']['sha256']
with tarfile.open(fileobj=io.BytesIO(blob),mode='r:gz') as tar:files={m.name:tar.extractfile(m).read() for m in tar.getmembers()}
assert len(files)==r['archive']['members']==len(r['files'])
for n,row in r['files'].items():assert len(files[n])==row['bytes'] and sha(files[n])==row['sha256'],n
before=json.loads(files['source-before.json']);assert len(before)==r['source_guard_files'] and before==json.loads(files['source-after-build.json'])==json.loads(files['source-after-run.json'])
ns={'__name__':'archived_analyzer'};exec(compile(files['analyze.py'],'analyze.py','exec'),ns)
logs={n:gzip.decompress(files[n+'.tsv.gz']).decode() for n in ['workflows','reactor','parallel']}
ns['Path']=lambda n:SimpleNamespace(read_text=lambda:logs[n]);replayed=[]
for n in logs:replayed.extend(ns['analyze'](n))
assert replayed==json.loads(gzip.decompress(files['summary.json.gz'])) and len(replayed)==r['cases']
build=json.loads(files['build-receipt.json']);run=json.loads(files['run-receipt.json']);assert build['returncode']==0 and build['sources_unchanged'] and all(x['returncode']==0 for x in run['commands'])
assert build['environment']['CARGO_UNSTABLE_CHECKSUM_FRESHNESS']=='true' and build['environment']['CARGO_BUILD_FINGERPRINT']=='content'
assert build['binaries']==r['native_artifact_hashes']
print(f"PASS: {len(files)} members, {len(before)} source hashes, {len(replayed)} exact case summaries/checkpoints")
