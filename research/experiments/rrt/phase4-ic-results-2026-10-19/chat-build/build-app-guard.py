#!/usr/bin/env python3
from pathlib import Path
import argparse,datetime,gzip,hashlib,json,os,subprocess,sys
p=argparse.ArgumentParser();p.add_argument('--root',required=True);p.add_argument('--app',choices=['chat','fourcans'],required=True);p.add_argument('--out',required=True);p.add_argument('--target',required=True);p.add_argument('--jobs',type=int,default=4);a=p.parse_args()
root=Path(a.root).resolve();out=Path(a.out).resolve();out.mkdir(parents=True,exist_ok=True)
app={'chat':'rrt/examples/chat','fourcans':'rrt/bench/fourcans'}[a.app];package='rrt-'+a.app+'-canister'
folders=['ver1/crates','ver1/tools','rrt/crates',app];fixed=['ver1/Cargo.toml','ver1/Cargo.lock','ver1/rust-toolchain.toml','ver1/.cargo/config.toml','rrt/Cargo.toml','rrt/Cargo.lock']
def inputs():
 rows={}
 for folder in folders:
  for path in (root/folder).rglob('*'):
   parts=path.relative_to(root/folder).parts
   if path.is_file() and not any(v in {'target','__pycache__','tests'} for v in parts) and path.suffix in {'.rs','.toml','.json','.did','.sh','.py','.md'}: rows[str(path.relative_to(root))]=path.read_text()
 for name in fixed: rows[name]=(root/name).read_text()
 return rows
before=inputs();hashes={k:hashlib.sha256(v.encode()).hexdigest() for k,v in before.items()}
blob=gzip.compress(json.dumps(before,sort_keys=True).encode(),mtime=0);(out/'source.json.gz').write_bytes(blob)
metadata={'snapshot':'source.json.gz','snapshot_sha256':hashlib.sha256(blob).hexdigest(),'scope':'Exact SDK, RRT and application source plus pinned build tools/configuration captured before candidate canonical build, verified unchanged afterwards; integration tests excluded. External dependencies are pinned by lockfiles.','capturedAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'files':[{'path':k,'sha256':v}for k,v in sorted(hashes.items())]}
(out/'source.json').write_text(json.dumps(metadata,indent=2)+'\n');(out/'source-before.json').write_text(json.dumps(hashes,indent=2)+'\n')
env=os.environ.copy();env.update(CARGO_TARGET_DIR=str(Path(a.target).resolve()),CARGO_BUILD_JOBS=str(a.jobs),CARGO_INCREMENTAL='0')
command=[sys.executable,'ver1/tools/build-app.py','--manifest-path',app+'/Cargo.toml','--package',package,'--locked','--out-dir',str(out)]
with (out/'build.log').open('w') as log:result=subprocess.run(command,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
after=inputs();delta=[k for k in before.keys()|after.keys() if before.get(k)!=after.get(k)]
if delta:(out/'source-drift.json').write_text(json.dumps(delta));raise RuntimeError('Candidate source changed during build: '+str(delta))
result.check_returncode();wasm=out/(package+'.wasm')
receipt={'source_snapshot_sha256':metadata['snapshot_sha256'],'source_files':len(hashes),'source_unchanged_during_build':True,'wasm_sha256':hashlib.sha256(wasm.read_bytes()).hexdigest(),'wasm_bytes':wasm.stat().st_size,'gitHead':subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),'gitDiff':subprocess.check_output(['git','status','--short'],cwd=root,text=True),'features':[]}
(out/'source-build-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2),flush=True)
