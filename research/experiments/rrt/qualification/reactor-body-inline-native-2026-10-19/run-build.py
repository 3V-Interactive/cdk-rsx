#!/usr/bin/env python3
import hashlib,json,os,re,shutil,subprocess,sys,time
from pathlib import Path
root=Path(sys.argv[2]) if len(sys.argv)>2 else Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round3/worktrees/reactor-wire-saved')
out=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round3/body-inline-native')
label=sys.argv[1]
paths=['rrt/crates/cdk-rsx-reactor/src/memory/v1.rs','rrt/crates/cdk-rsx-reactor/src/transport.rs','rrt/crates/cdk-rsx-reactor/src/tests.rs','ver1/crates/cdk-rsx-store/src/retained/dynamic.rs','ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs']
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def sources():return {p:sha(root/p) for p in paths}
before=sources()
(out/f'{label}.diff').write_bytes(subprocess.check_output(['git','diff','--binary'],cwd=root))
raw=subprocess.check_output(['bash','-c','source ver1/tools/env.sh; env -0'],cwd=root)
env=dict(e.split('=',1) for e in raw.decode().strip('\0').split('\0') if '=' in e)
env.update(CARGO_TARGET_DIR='/srv/shared/code/icrustmem/rrt/tmp/perf-round1/target-sdk',CARGO_BUILD_JOBS='16',CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true',CARGO_BUILD_FINGERPRINT='content')
command=['cargo','test','--manifest-path','rrt/Cargo.toml','-p','cdk-rsx-reactor','--lib','--locked','--offline','body_inline_allocation_probe','--','--nocapture']
start=time.time()
with (out/f'{label}.log').open('wb') as f:result=subprocess.run(command,cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT)
wall=time.time()-start
log=(out/f'{label}.log').read_text()
print(log)
receipt=dict(label=label,exit_code=result.returncode,wall_seconds=wall,command=command,cwd=str(root),jobs=16,checksum_freshness=env['CARGO_UNSTABLE_CHECKSUM_FRESHNESS'],fingerprint=env['CARGO_BUILD_FINGERPRINT'],source_before=before,source_after=sources(),compiler=subprocess.check_output([env['RUSTC'],'-vV'],env=env,text=True),git_head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),log_sha256=sha(out/f'{label}.log'))
assert before==receipt['source_after']
if result.returncode==0:
 match=re.search(r'Running unittests[^\n]*\(([^)]+)\)',log)
 assert match,log
 binary=Path(match[1]);dst=out/f'{label}.test';shutil.copy2(binary,dst)
 receipt.update(binary=str(dst),binary_sha256=sha(dst))
(out/f'{label}-build.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps({k:receipt[k] for k in ['label','exit_code','wall_seconds']},indent=2))
sys.exit(result.returncode)
