from pathlib import Path
import hashlib
import json
import subprocess

base=Path(__file__).resolve().parent
repo=base.parents[2]
canonical=base/'phase4-canonical'
output=base/'phase4-coarse'
assert json.loads((canonical/'source-receipt.json').read_text())['source_unchanged_during_build']

def run(args):
    result=subprocess.run([str(a) for a in args],cwd=repo,capture_output=True,text=True,check=True)
    if result.stdout.strip():print(result.stdout.strip(),flush=True)

def record(path):
    data=path.read_bytes()
    return {'path':str(path.resolve()),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}

run(['python3',repo/'rrt/bench/fourcans-rsx/scripts/normalize-source-receipt.py',canonical])
run(['node',repo/'rrt/bench/fourcans-rsx/scripts/package-artifact.mjs',canonical/'rrt-fourcans-canister',canonical,repo/'ver1/tmp/pocketic16/pocket-ic',canonical/'source.json'])
run(['python3',repo/'rrt/tmp/perf-round1/observe-artifact.py','--canonical',canonical,'--out',output,'--app','fourcans'])
p=output/'manifest.json'
manifest=json.loads(p.read_text())
manifest['implementation']='cdk-rsx adopted phase4 native retained, selected synchronous coarse detail plus complete returning-entry observer'
manifest['provenance']='Exact e44 production plus documented diagnostic-only synchronous spans, query suspension and profile snapshot; all source inputs guarded, fresh canonical current DID. Outer observer preserves those instrumented bodies. No optimization candidate or inference of unbiased costs.'
manifest['detailPatch']=record(base/'phase4-patch-receipt.json')
manifest['detailBuildLaunch']=record(canonical/'build-launch.json')
manifest['diagnosticLockDelta']=record(canonical/'diagnostic-lock-delta.json')
p.write_text(json.dumps(manifest,indent=2)+'\n')
print(json.dumps({'artifact':record(output/'reactor_cell.wasm'),'manifest':record(p)},indent=2),flush=True)
