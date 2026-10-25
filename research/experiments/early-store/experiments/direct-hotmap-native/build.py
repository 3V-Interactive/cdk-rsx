from pathlib import Path
import hashlib,json,os,shutil,subprocess,time
root=Path.cwd();out=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round5/direct-hotmap-native');manifest='ver1/research/experiments/tracing-arena/Cargo.toml'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
paths=[p for d in ['ver1/crates','ver1/research/experiments/tracing-arena'] for p in (root/d).rglob('*') if p.is_file() and p.suffix in {'.rs','.toml','.lock'}]
before={str(p.relative_to(root)):sha(p) for p in sorted(paths)};(out/'source-before.json').write_text(json.dumps(before,indent=2)+'\n')
cmd=['cargo','rustc','--manifest-path',manifest,'--bin','hotmap','--release','--locked','--offline','--','--emit=link,llvm-ir'];t=time.monotonic()
with (out/'build.log').open('wb') as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT)
changed=[p for p,h in before.items() if sha(root/p)!=h];receipt={'command':cmd,'returncode':r.returncode,'wall_seconds':time.monotonic()-t,'source_files':len(before),'changed_files':changed,'environment':{k:os.environ.get(k) for k in ['CARGO_TARGET_DIR','CARGO_BUILD_JOBS','CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT']}}
if r.returncode==0:
 target=Path(os.environ['CARGO_TARGET_DIR'])/os.environ['CARGO_BUILD_TARGET']/'release';binary=out/'hotmap';shutil.copy2(target/'hotmap',binary);receipt['binary']={'path':str(binary),'sha256':sha(binary),'bytes':binary.stat().st_size}
 irs=list((target/'build/tracing-arena-experiment').rglob('hotmap.hotmap.*.ll'));assert irs;ir=max(irs,key=lambda p:p.stat().st_mtime_ns);dest=out/'hotmap.ll';shutil.copy2(ir,dest);receipt['llvm_ir']={'path':str(dest),'sha256':sha(dest),'origin':str(ir)}
(out/'build-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt),flush=True);raise SystemExit(r.returncode or bool(changed))
