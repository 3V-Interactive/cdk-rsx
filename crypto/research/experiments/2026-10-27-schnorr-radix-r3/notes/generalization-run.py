import concurrent.futures, json, os, subprocess, time
from pathlib import Path
base=Path('/dev/shm/newstack-schnorr-radix-r3-20261027')
cwd=base/'integration'
env=dict(os.environ,CDK_RSX_BENCH_TMPDIR='/dev/shm/radix-pic')
jobs=[]
for seed in (1,2,3):
 for pop in ('distinct','ten-shared','ten-groups'):
  variants=[('selected',16,6),('selected',16,7),('control',16,7 if pop=='ten-shared' else 6)]
  if pop=='ten-groups': variants.append(('selected',20,6))
  for label,b,w in variants:
   name=f'generalization-s{seed}-{pop}-{label}-b{b}-w{w}'
   artifact=base/'artifacts/xyzz' if label=='selected' else Path('/dev/shm/newstack-schnorr-radix-r2-20261026/artifacts/second')
   cmd=['node','crypto/bench/radix-checkpoints.mjs','--artifact',str(artifact),'--out',str(base/name),'--pocket-ic',str(base/'frozen/pocket-ic'),'--population',pop,'--corpus',str(base/f'generalization-corpora/seed{seed}-{pop}.json'),'--transport','packed' if label=='selected' else 'records','--samples','1','--digit-bits',str(b),'--query-window','6','--update-window',str(w)]
   jobs.append((name,cmd))
(base/'generalization-plan.json').write_text(json.dumps(jobs,indent=2)+'\n')
def run(job):
 name,cmd=job
 start=time.time()
 with open(base/f'{name}.log','w') as log: result=subprocess.run(cmd,cwd=cwd,env=env,stdout=log,stderr=subprocess.STDOUT)
 receipt={'name':name,'exitCode':result.returncode,'seconds':time.time()-start}
 print(json.dumps(receipt),flush=True)
 return receipt
with concurrent.futures.ThreadPoolExecutor(max_workers=5) as pool: results=list(pool.map(run,jobs))
(base/'generalization-executions.json').write_text(json.dumps(results,indent=2)+'\n')
raise SystemExit(any(r['exitCode'] for r in results))
