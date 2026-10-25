from pathlib import Path
import hashlib,json,os,subprocess,time
root=Path.cwd();out=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round4/final-compact-body-focused');out.mkdir(exist_ok=False)
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
paths=[p for d in ['ver1/crates','rrt/crates'] for p in (root/d).rglob('*') if p.is_file() and p.suffix in {'.rs','.toml','.lock'}]
before={str(p.relative_to(root)):sha(p) for p in paths};(out/'source-before.json').write_text(json.dumps(before,indent=2)+'\n')
commands=[['cargo','test','--manifest-path','ver1/Cargo.toml','-p','cdk-rsx-store','--features','derive','--test','byte_slot_policy','--test','inline_values','--locked','--offline'],['cargo','test','--manifest-path','ver1/Cargo.toml','-p','cdk-rsx-collections','--test','retained_indirect','--test','native_map','--locked','--offline'],['cargo','test','--manifest-path','rrt/Cargo.toml','-p','cdk-rsx-reactor','--lib','--locked','--offline']]
rows=[]
for i,cmd in enumerate(commands):
 t=time.monotonic()
 with (out/f'gate-{i}.log').open('wb') as f:r=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT)
 row={'command':cmd,'wall_seconds':time.monotonic()-t,'returncode':r.returncode};rows.append(row);print(json.dumps(row),flush=True)
 changed=[p for p,h in before.items() if sha(root/p)!=h]
 (out/'receipt.json').write_text(json.dumps({'source':'623f8d6b9ef538bf9663b2638b386f5bee713348','source_files':len(before),'changed':changed,'commands':rows,'environment':{k:os.environ.get(k) for k in ['CARGO_TARGET_DIR','CARGO_BUILD_JOBS','CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT']}},indent=2)+'\n')
 assert r.returncode==0 and not changed
