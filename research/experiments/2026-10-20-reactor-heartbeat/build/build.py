#!/usr/bin/env python3
"""Freeze and canonically build the reviewed heartbeat experiment; no workload run."""
import argparse, base64, datetime, gzip, hashlib, json, os, subprocess, time
from pathlib import Path

ROOT = Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round10/worktrees/reactor-heartbeat')
MAIN = Path('/srv/shared/code/icrustmem')
OUT = MAIN / 'rrt/tmp/perf-round10/heartbeat'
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
def main():
 parser=argparse.ArgumentParser(description=__doc__)
 parser.add_argument('--commit',required=True,help='Exact root-approved frozen commit')
 args=parser.parse_args()
 commit=subprocess.check_output(['git','rev-parse',args.commit],cwd=ROOT,text=True).strip()
 assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()==commit
 assert not subprocess.check_output(['git','status','--porcelain','--',*SELECTED],cwd=ROOT), 'Build inputs are not committed/clean'
 assert not (OUT/'canonical').exists(), 'Use a fresh output directory; do not overwrite a qualified artifact'
 assert Path(os.environ['CARGO_TARGET_DIR']).resolve()==WASM
 assert os.environ['CARGO_BUILD_FINGERPRINT']=='content'
 assert os.environ['CARGO_UNSTABLE_CHECKSUM_FRESHNESS']=='true'
 # Full dependency resolution, before freezing; no package-discovery shortcut.
 for workspace,label in [('rrt','rrt'),('ver1','sdk')]:
  with (OUT/f'{label}-metadata.json').open('w') as f:
   run(['cargo','metadata','--manifest-path',f'{workspace}/Cargo.toml','--locked','--offline','--format-version','1'],stdout=f)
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
 # Verifier reuse has its own reviewed typed-contract closure, recorded separately.
 reuse=json.loads((OUT/'verifier-reuse.json').read_text())
 assert reuse['executable_sha256']==sha(VERIFIER)
 for p,h in reuse['inputs'].items():assert sha(ROOT/p)==h, f'verifier contract changed: {p}'
 assert sha(ROOT/reuse['lock_metadata']['path'])==reuse['lock_metadata']['after_sha256']
 assert sha(ROOT/reuse['workspace_metadata']['path'])==reuse['workspace_metadata']['after_sha256']
 server_sha=sha(SERVER)
 assert server_sha=='1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c'
 command=['python3','ver1/research/experiments/build-parallel/build-parallel.py','--manifest-path','rrt/bench/fourcans/Cargo.toml',
  '--package','rrt-fourcans-canister','--name','rrt-fourcans-canister','--locked','--offline','--out-dir',str(OUT/'canonical'),
  '--native-target',str(NATIVE),'--frozen-inputs',str(OUT/'frozen-inputs.json'),'--source-root',str(ROOT),'--evidence',str(OUT/'stages')]
 write('launch.json',{'command':command,'cwd':str(ROOT),'commit':commit,
  'environment':{k:os.environ.get(k) for k in ['CARGO_TARGET_DIR','CARGO_HOME','CARGO_BUILD_JOBS','CARGO_BUILD_FINGERPRINT','CARGO_UNSTABLE_CHECKSUM_FRESHNESS']},
  'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'driver_sha256':sha(ROOT/command[1]),
  'coordinator_sha256':sha(Path(__file__)),'snapshot_sha256':snapshot_sha,'source_files':len(files),
  'server_path':str(SERVER),'server_sha256':server_sha,'verifier_reuse_sha256':sha(OUT/'verifier-reuse.json')})
 start=time.monotonic()
 with (OUT/'build.log').open('w') as log:
  result=subprocess.run(command,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
 changed=[p for p,h in inputs.items() if not (ROOT/p).exists() or sha(ROOT/p)!=h]
 wasm=OUT/'canonical/rrt-fourcans-canister.wasm'
 receipt={'returncode':result.returncode,'wall_seconds':time.monotonic()-start,'source_unchanged_during_build':not changed,
  'changed_inputs':changed,'source_snapshot_sha256':snapshot_sha,'source_files':len(files),'source_commit':commit,
  'server_sha256':server_sha,'server_unchanged':sha(SERVER)==server_sha,'wasm_sha256':sha(wasm) if wasm.exists() else None}
 write('source-build-receipt.json',receipt)
 assert result.returncode==0 and not changed and receipt['server_unchanged'],receipt
 # Read only the standard export section; canonical wasmparser validation above
 # remains authoritative for signatures and module validity.
 data=wasm.read_bytes()
 def leb(pos):
  value=0;shift=0
  while True:
   byte=data[pos];pos+=1;value|=(byte&127)<<shift
   if byte<128:return value,pos
   shift+=7
 exports=[];pos=8
 while pos<len(data):
  section=data[pos];pos+=1;size,pos=leb(pos);end=pos+size
  if section==7:
   count,pos=leb(pos)
   for _ in range(count):
    size,pos=leb(pos);name=data[pos:pos+size].decode();pos+=size
    kind=data[pos];pos+=1;index,pos=leb(pos)
    exports.append({'name':name,'kind':kind,'index':index})
   assert pos==end
  pos=end
 names={e['name'] for e in exports}
 assert 'canister_heartbeat' in names
 assert 'canister_update reactor_turn' not in names
 write('export-surface.json',{'wasm_sha256':sha(wasm),'heartbeat_present':True,'raw_self_turn_absent':True,
  'ic_exports':[e for e in exports if e['name'].startswith('canister_')]})
 package=['node','rrt/bench/fourcans-rsx/scripts/package-artifact.mjs',str(OUT/'canonical/rrt-fourcans-canister'),
  str(OUT/'fourcans'),str(SERVER),str(OUT/'source.json'),'--block-verifier='+str(VERIFIER)]
 with (OUT/'package.log').open('w') as log:run(package,stdout=log,stderr=subprocess.STDOUT)
 assert all(sha(ROOT/p)==h for p,h in inputs.items())
 write('source-after.json',inputs)
 print(json.dumps(receipt,indent=2),flush=True)
 print('PACKAGED '+str(OUT/'fourcans/manifest.json'),flush=True)
if __name__=='__main__':main()
