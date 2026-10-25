#!/usr/bin/env python3
"""Run the original, unchanged Fourcans harness against a checked HRRT artifact."""
import argparse,hashlib,json,os,pathlib,subprocess
p=argparse.ArgumentParser()
p.add_argument('--artifact',required=True,type=pathlib.Path)
p.add_argument('--results',required=True,type=pathlib.Path)
a,extra=p.parse_known_args()
artifact=a.artifact.resolve();manifest=json.loads((artifact/'manifest.json').read_text())
assert manifest['implementation']=='hrrt-ordinary-heap'
assert manifest['sourceUnchangedDuringBuild'] is True
for record in manifest['outputs']:
    path=pathlib.Path(record['path']);data=path.read_bytes()
    assert len(data)==record['bytes'] and hashlib.sha256(data).hexdigest()==record['sha256'],path
assert not any(arg.split('=')[0] in ['--build-dir','--build-manifest','--expected-wasm-sha256','--results-dir'] for arg in extra),'Artifact/result flags are owned by this runner'
root=pathlib.Path(__file__).resolve().parents[3]
runner=root/'rrt/bench/fourcans-rsx/bench/benchmark.mjs'
wasm=hashlib.sha256((artifact/'reactor_cell.wasm').read_bytes()).hexdigest()
subprocess.run(['bun',str(runner),'--build-dir',str(artifact),'--build-manifest',str(artifact/'manifest.json'),
    '--expected-wasm-sha256',wasm,'--results-dir',str(a.results.resolve()),*extra],cwd=runner.parent.parent,env={**os.environ,'TAKT_BUILD_DIR':str(artifact)},check=True)
