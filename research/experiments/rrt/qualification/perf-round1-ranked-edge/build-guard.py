from pathlib import Path
import argparse,datetime,gzip,hashlib,json,os,subprocess,sys
p=argparse.ArgumentParser();p.add_argument('--root',type=Path,required=True);p.add_argument('--out',type=Path,required=True);p.add_argument('--target',type=Path,required=True);a=p.parse_args();root=a.root.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=True)
def sources():
 rows={}
 for f in ['ver1/crates','ver1/tools','rrt/bench/native-safety/canister']:
  for x in (root/f).rglob('*'):
   if x.is_file() and x.suffix in {'.rs','.toml','.json','.did','.sh','.py','.md'} and not any(v in {'target','__pycache__','tests'} for v in x.relative_to(root/f).parts):rows[str(x.relative_to(root))]=x.read_text()
 for f in ['ver1/Cargo.toml','ver1/Cargo.lock','ver1/rust-toolchain.toml','ver1/.cargo/config.toml','rrt/Cargo.toml','rrt/Cargo.lock']:rows[f]=(root/f).read_text()
 return rows
before=sources();blob=gzip.compress(json.dumps(before,sort_keys=True).encode(),mtime=0);(out/'source.json.gz').write_bytes(blob);meta={'scope':'SDK/tool and existing native-safety V1 fixture captured before canonical build and checked unchanged afterwards; dependency versions pinned by locks. No production changes.','capturedAt':datetime.datetime.now(datetime.timezone.utc).isoformat(),'gitHeadBefore':subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),'snapshot':'source.json.gz','snapshot_sha256':hashlib.sha256(blob).hexdigest(),'files':[{'path':k,'sha256':hashlib.sha256(v.encode()).hexdigest()} for k,v in sorted(before.items())]};(out/'source.json').write_text(json.dumps(meta,indent=2)+'\n')
cmd=[sys.executable,'ver1/tools/build-app.py','--manifest-path','rrt/bench/native-safety/canister/Cargo.toml','--package','rrt-native-safety-canister','--locked','--out-dir',str(out)];env={**os.environ,'CARGO_TARGET_DIR':str(a.target.resolve()),'CARGO_BUILD_JOBS':'4','CARGO_INCREMENTAL':'0'}
with (out/'build.log').open('w') as log:subprocess.run(cmd,cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
after=sources();changed=[k for k in before.keys()|after.keys() if before.get(k)!=after.get(k)];assert not changed,changed
wasm=out/'rrt-native-safety-canister.wasm';receipt={'scope':meta['scope'],'source_snapshot_sha256':meta['snapshot_sha256'],'source_files':len(before),'source_unchanged_during_build':True,'gitHead':subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),'wasm_sha256':hashlib.sha256(wasm.read_bytes()).hexdigest(),'wasm_bytes':wasm.stat().st_size,'command':cmd};(out/'source-build-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt,indent=2))
