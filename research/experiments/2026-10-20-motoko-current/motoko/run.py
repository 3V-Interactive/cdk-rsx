#!/usr/bin/env python3
import hashlib,json,os,subprocess,time,datetime
from pathlib import Path
O=Path(__file__).resolve().parent; MAIN=Path('/srv/shared/code/icrustmem'); H=O/'harness'
SERVER=MAIN/'rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic'
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def save(n,v):(O/n).write_text(json.dumps(v,indent=2)+'\n')
assert sha(SERVER)=='1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c'
assert not (O/'run-start.json').exists()
inputs={str(O/x['copy']):x['sha256'] for x in json.loads((O/'source-before.json').read_text())}
inputs.update({str(H/p):h for p,h in json.loads((O/'harness-inputs.json').read_text()).items()})
for p in (MAIN/'rrt/bench/fourcans-rsx/node_modules').rglob('*'):
 if p.is_file():inputs[str(p)]=sha(p)
for p in [Path('/run/current-system/sw/bin/bun'),SERVER,*list((O/'artifacts').iterdir()),O/'build.json',O/'run.py']:
 if p.is_file():inputs[str(p)]=sha(p)
assert all(sha(p)==h for p,h in inputs.items())
save('run-inputs.json',inputs)
command=['/run/current-system/sw/bin/bun','examples/reactor/fourcans/test/benchmark.mjs','--workload=heavy','--canisters=16','--rates=1000','--arrival-rounds=30','--round-ms=600','--budget=500000000','--batches=1024','--batch-bytes=1900000','--concurrency=4096','--callbacks=40','--topology=same','--max-rounds=1000','--pocket-ic='+str(SERVER),'--build-manifest='+str(O/'build.json'),'--results-dir='+str(O/'run')]
env={**os.environ,'TAKT_BUILD_DIR':str(O/'artifacts'),'RRT_PIC_SERVER_URL':'http://127.0.0.1:42653','POCKET_IC_BIN':str(SERVER),'TMPDIR':str(O/'tmp')}
save('run-start.json',{'command':command,'cwd':str(H),'environment':{k:env[k] for k in ['TAKT_BUILD_DIR','RRT_PIC_SERVER_URL','POCKET_IC_BIN','TMPDIR']},'started_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'run_inputs_sha256':sha(O/'run-inputs.json'),'source_files':len(inputs),'replica_overrides':False,'guest_instrumentation':False,'review':'perf_ic read-only source review cleared launch; parent authorized current implementation comparison with timestamp/preparation differences reported separately'})
start=time.monotonic()
with (O/'run.log').open('w') as f:code=subprocess.run(command,cwd=H,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
changed=[p for p,h in inputs.items() if not Path(p).exists() or sha(p)!=h]
save('run-receipt.json',{'exitCode':code,'wall_seconds':time.monotonic()-start,'input_count':len(inputs),'inputs_unchanged':not changed,'changed':changed,'finished_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'shared_server':'No server process owned or stopped; session deletes only its created instance'})
print(json.dumps(json.loads((O/'run-receipt.json').read_text()),indent=2));raise SystemExit(code or bool(changed))
