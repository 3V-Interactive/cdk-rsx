#!/usr/bin/env python3
from pathlib import Path
import hashlib,json,os,subprocess,time
root=Path('/srv/shared/code/icrustmem');drivers=root/'rrt/tmp/perf-round9/shared-pages-sdk';archive=drivers/'main-be687a22';server=Path('/home/devbox/.local/bin/pocket-ic')
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert not (archive/'results.json').exists(), 'refuse to overwrite a completed run'
assert sha(server)=='1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c'
source=(archive/'source-before.json').read_bytes();assert source==(archive/'source-after-build.json').read_bytes()
artifacts=json.loads((archive/'artifacts.json').read_text());assert all(sha(archive/k)==v['sha256'] for k,v in artifacts.items())
extra={str(p):sha(p) for p in [server,archive/'runner',drivers/'fingerprint.py',drivers/'build.sh',Path(__file__)]}
(archive/'execution-before.json').write_text(json.dumps(extra,indent=2)+'\n')
env=os.environ|{'APP_SCENARIOS_ARCHIVE':str(archive),'POCKET_IC_BIN':str(server),'TMPDIR':str(root/'rrt/tmp/p9-shared-sdk'),'BENCH_SIZES':'100,100000','BENCH_TRIALS':'1','BENCH_JOBS':'4'}
Path(env['TMPDIR']).mkdir(exist_ok=True);started=time.time()
with (archive/'run.log').open('w') as f:result=subprocess.run([str(archive/'runner')],cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT)
after=subprocess.check_output(['python3',str(drivers/'fingerprint.py'),str(root)],cwd=root);(archive/'source-after-run.json').write_bytes(after)
assert after==source
assert all(sha(archive/k)==v['sha256'] for k,v in artifacts.items())
post={p:sha(Path(p)) for p in extra};assert extra==post
(archive/'execution-after.json').write_text(json.dumps(post,indent=2)+'\n')
(archive/'execution.json').write_text(json.dumps({'returncode':result.returncode,'seconds':time.time()-started,'sizes':[100,100000],'trials':1,'all_source_artifact_execution_hashes_unchanged':True},indent=2)+'\n')
if result.returncode:raise SystemExit(result.returncode)
print('PASS',archive)
