#!/usr/bin/env python3
"""Freeze and canonically build admission-time Fourcans; no workload run."""
import argparse, base64, datetime, gzip, hashlib, json, os, subprocess, time, tomllib
from pathlib import Path

ROOT = Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round11/worktrees/admission-time')
MAIN = Path('/srv/shared/code/icrustmem')
OUT = MAIN / 'rrt/tmp/perf-round11/rsx-admission'
CONTROL = MAIN / 'rrt/tmp/perf-round9/packed-ingress-combined'
VERIFIER = MAIN / 'rrt/tmp/perf-round9/packed-ingress-combined-tools/rrt-fourcans-wire-verify'
SERVER = MAIN / 'rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic'
NATIVE = MAIN / 'rrt/tmp/perf-round2/targets/contract-pair'
WASM = MAIN / 'rrt/tmp/perf-round2/targets/const-sha'
SELECTED = ['ver1/crates','ver1/tools','ver1/.cargo','ver1/rust-toolchain.toml','ver1/Cargo.toml','ver1/Cargo.lock',
 'rrt/crates','rrt/bench/fourcans','rrt/.cargo','rrt/Cargo.toml','rrt/Cargo.lock',
 'rrt/tests/fourcans-wire-verify','rrt/bench/fourcans-rsx/scripts/package-artifact.mjs',
 'ver1/research/experiments/build-parallel/build-parallel.py']
sha = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()
def run(args, **kwargs):
 return subprocess.run(args,cwd=ROOT,check=True,**kwargs)
def write(name,data):
 (OUT/name).write_text(json.dumps(data,indent=2)+'\n')

def verify_reuse(commit):
 historical_path=MAIN/'rrt/tmp/perf-round10/heartbeat/verifier-reuse.json'
 historical=json.loads(historical_path.read_text())
 control_source_path=CONTROL/'source.json'
 control_source=json.loads(control_source_path.read_text())
 archive=CONTROL/control_source['snapshot']
 assert sha(archive)==control_source['snapshot_sha256']
 captured=json.loads(gzip.decompress(archive.read_bytes()))
 saved=captured # This qualified control stores a path -> UTF-8 source map.
 baseline=json.loads((CONTROL/'frozen-inputs.json').read_text())['inputs']
 inputs={}
 git_proofs={}
 for path,old_hash in historical['inputs'].items():
  expected=baseline.get(path)
  if expected is None:
   if path in saved:
    expected=hashlib.sha256(saved[path].encode()).hexdigest()
   else:
    assert path.startswith('rrt/tests/fourcans-wire-verify/'), path
    blob=subprocess.check_output(['git','show',control_source['commit']+':'+path],cwd=ROOT)
    expected=hashlib.sha256(blob).hexdigest()
    git_proofs[path]={'commit':control_source['commit'],'sha256':expected}
  assert expected==old_hash, f'Historical verifier scope not from original control: {path}'
  assert sha(ROOT/path)==expected, f'Verifier contract changed: {path}'
  inputs[path]=expected
 def control_text(path):
  text=saved[path]
  assert hashlib.sha256(text.encode()).hexdigest()==baseline[path]
  return text
 metadata={}
 for path in ['rrt/Cargo.lock','rrt/Cargo.toml']:
  previous=control_text(path)
  current=(ROOT/path).read_text()
  a,b=tomllib.loads(previous),tomllib.loads(current)
  assert a==b, f'Resolved timer control metadata differs: {path}'
  row={'path':path,'control_sha256':hashlib.sha256(previous.encode()).hexdigest(),
   'candidate_sha256':sha(ROOT/path),'parsed_metadata_equal':True}
  if path.endswith('.lock'):
   registry=lambda x: sorted((p['name'],p['version'],p.get('source'),p.get('checksum')) for p in x['package'] if p.get('source'))
   assert registry(a)==registry(b)
   reactor=next(p for p in b['package'] if p['name']=='cdk-rsx-reactor')
   assert 'cdk-rsx-timers' in reactor['dependencies']
   row.update(registry_versions_checksums_equal=True,package_count=len(b['package']),reactor_dependencies=reactor['dependencies'])
  metadata[path]=row
 manifest=CONTROL/'fourcans/manifest.json'
 qualified=json.loads(manifest.read_text())
 assert sha(VERIFIER)==qualified['blockVerifier']['sha256']
 return {'source_commit':commit,'executable':str(VERIFIER),'executable_sha256':sha(VERIFIER),
  'qualified_manifest':str(manifest),'qualified_manifest_sha256':sha(manifest),
  'control_source_snapshot_sha256':sha(archive),
  'scope_definition':{'path':str(historical_path),'sha256':sha(historical_path)},
  'scope':'Unchanged typed Action/RelayMemo, verifier, Rechain, Reactor Wire limits and full SDK/codec sources. Re-established against original timer control source, plus exact parsed workspace/lock and registry metadata.',
  'not_claimed':'Admission implementation or its retained memory representation is byte-identical. No old-layout lifecycle or performance claim.',
  'inputs':inputs,'verifier_source_git_proofs':git_proofs,'dependency_metadata':metadata}

def main():
 parser=argparse.ArgumentParser(description=__doc__)
 parser.add_argument('--commit',required=True,help='Exact root-approved frozen commit')
 parser.add_argument('--server',type=Path,default=SERVER,help='Exact runtime server packaged for root-owned workload run')
 args=parser.parse_args()
 server=args.server.resolve(strict=True)
 OUT.mkdir(parents=True,exist_ok=True)
 commit=subprocess.check_output(['git','rev-parse',args.commit],cwd=ROOT,text=True).strip()
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()==commit
 assert not subprocess.check_output(['git','status','--porcelain','--',*SELECTED],cwd=ROOT), 'Build inputs are not committed/clean'
 assert not (OUT/'canonical').exists(), 'Use a fresh output directory; do not overwrite a qualified artifact'
 assert Path(os.environ['CARGO_TARGET_DIR']).resolve()==WASM
 assert os.environ['CARGO_BUILD_FINGERPRINT']=='content'
 assert os.environ['CARGO_UNSTABLE_CHECKSUM_FRESHNESS']=='true'
 # Full dependency resolution for both architectures; no package-discovery shortcut.
 for workspace,label in [('rrt','rrt'),('ver1','sdk')]:
  for platform in ['x86_64-unknown-linux-gnu','wasm64-unknown-unknown']:
   with (OUT/f'{label}-{platform}-metadata.json').open('w') as f:
    run(['cargo','metadata','--manifest-path',f'{workspace}/Cargo.toml','--locked','--offline','--format-version','1','--filter-platform',platform],stdout=f)
 files=subprocess.check_output(['git','ls-files','--',*SELECTED],cwd=ROOT,text=True).splitlines()
 records=[{'path':p,'sha256':sha(ROOT/p),'contents_base64':base64.b64encode((ROOT/p).read_bytes()).decode()} for p in files]
 inputs={v['path']:v['sha256'] for v in records}
 snapshot=OUT/'source-before.json.gz'
 snapshot.write_bytes(gzip.compress(json.dumps({'format':'cdk-rsx-exact-source-v1','commit':commit,'files':records}).encode(),mtime=0))
 snapshot_sha=sha(snapshot)
 write('source.json',{'snapshot':snapshot.name,'snapshot_sha256':snapshot_sha,'commit':commit,'files':files,
  'capturedAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),
  'scope':'All tracked SDK crates/tools/platform inputs, RRT crates/Fourcans sources, parallel driver, packager and verifier sources before canonical build.'})
 write('frozen-inputs.json',{'format':1,'package':'rrt-fourcans-canister','library':'rrt_fourcans_canister','feature_options':[],
  'page_profile':False,'inputs':inputs})
 baseline=json.loads((CONTROL/'frozen-inputs.json').read_text())['inputs']
 write('source-delta.json',{'baseline':str(CONTROL/'frozen-inputs.json'),'baseline_sha256':sha(CONTROL/'frozen-inputs.json'),
  'changed':[{'path':p,'before':h,'after':inputs.get(p)} for p,h in baseline.items() if inputs.get(p)!=h],
  'additional_pins':sorted(inputs.keys()-baseline.keys())})
 # Verifier source scope is inherited, but each expected byte and dependency is
 # re-established against the ORIGINAL timer control, not heartbeat metadata.
 reuse=verify_reuse(commit)
 write('verifier-reuse.json',reuse)
 assert inputs['rrt/crates/cdk-rsx-reactor/src/ic.rs']==baseline['rrt/crates/cdk-rsx-reactor/src/ic.rs'], 'Timer controller changed'
 server_sha=sha(server)
 command=['python3','ver1/research/experiments/build-parallel/build-parallel.py','--manifest-path','rrt/bench/fourcans/Cargo.toml',
  '--package','rrt-fourcans-canister','--name','rrt-fourcans-canister','--locked','--offline','--out-dir',str(OUT/'canonical'),
  '--native-target',str(NATIVE),'--frozen-inputs',str(OUT/'frozen-inputs.json'),'--source-root',str(ROOT),'--evidence',str(OUT/'stages')]
 write('launch.json',{'command':command,'cwd':str(ROOT),'commit':commit,
  'environment':{k:os.environ.get(k) for k in ['CARGO_TARGET_DIR','CARGO_HOME','CARGO_BUILD_JOBS','CARGO_BUILD_FINGERPRINT','CARGO_UNSTABLE_CHECKSUM_FRESHNESS']},
  'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'driver_sha256':sha(ROOT/command[1]),
  'coordinator_sha256':sha(Path(__file__)),'snapshot_sha256':snapshot_sha,'source_files':len(files),
  'server_path':str(server),'server_sha256':server_sha,'verifier_reuse_sha256':sha(OUT/'verifier-reuse.json')})
 start=time.monotonic()
 with (OUT/'build.log').open('w') as log:
  result=subprocess.run(command,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
 changed=[p for p,h in inputs.items() if not (ROOT/p).exists() or sha(ROOT/p)!=h]
 wasm=OUT/'canonical/rrt-fourcans-canister.wasm'
 receipt={'returncode':result.returncode,'wall_seconds':time.monotonic()-start,'source_unchanged_during_build':not changed,
  'changed_inputs':changed,'source_snapshot_sha256':snapshot_sha,'source_files':len(files),'source_commit':commit,
  'server_sha256':server_sha,'server_unchanged':sha(server)==server_sha,'wasm_sha256':sha(wasm) if wasm.exists() else None}
 write('source-build-receipt.json',receipt)
 assert result.returncode==0 and not changed and receipt['server_unchanged'],receipt
 # Canonical wasmparser prepare/check-wire/inspect remain authoritative. No
 # secondary handwritten Wasm parser: timer mode follows unchanged controller
 # source plus matching validated raw-method inventories and public interface.
 inspection=OUT/'canonical/rrt-fourcans-canister.inspect.json'
 memory=OUT/'canonical/rrt-fourcans-canister.memory.json'
 surface=json.loads(inspection.read_text())['raw_methods']
 control_surface=json.loads((CONTROL/'canonical/rrt-fourcans-canister.inspect.json').read_text())['raw_methods']
 assert surface==control_surface==json.loads(memory.read_text())['raw_methods']
 assert surface.get('reactor_turn')=='update'
 assert surface.get('<cdk-rsx internal> timer_executor')=='update'
 public_wire=OUT/'canonical/rrt-fourcans-canister.wire.json'
 assert sha(public_wire)==sha(CONTROL/'canonical/rrt-fourcans-canister.wire.json'), 'Public interface changed'
 write('timer-surface.json',{'mode':'ordinary timer controller',
  'proof':'Controller source matches qualified timer control; canonical check-wire validates public/raw exports; inspect and memory reports agree.',
  'controller_sha256':inputs['rrt/crates/cdk-rsx-reactor/src/ic.rs'],
  'inspection':{'path':str(inspection),'sha256':sha(inspection)},
  'memory':{'path':str(memory),'sha256':sha(memory)},'raw_methods':surface,
  'public_wire_sha256':sha(public_wire),'matches_control_public_interface':True})
 package=['node','rrt/bench/fourcans-rsx/scripts/package-artifact.mjs',str(OUT/'canonical/rrt-fourcans-canister'),
  str(OUT/'fourcans'),str(server),str(OUT/'source.json'),'--block-verifier='+str(VERIFIER)]
 with (OUT/'package.log').open('w') as log:run(package,stdout=log,stderr=subprocess.STDOUT)
 assert all(sha(ROOT/p)==h for p,h in inputs.items())
 write('source-after.json',inputs)
 print(json.dumps(receipt,indent=2),flush=True)
 print('PACKAGED '+str(OUT/'fourcans/manifest.json'),flush=True)
if __name__=='__main__':main()
