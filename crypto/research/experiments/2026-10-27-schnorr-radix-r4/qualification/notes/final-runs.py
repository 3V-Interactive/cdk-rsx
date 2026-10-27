import concurrent.futures,json,subprocess,os,time
from pathlib import Path
b=Path('/dev/shm/newstack-schnorr-radix-r4-20261027');old=Path('/dev/shm/newstack-schnorr-radix-r3-20261027');cwd=b/'integration';env=dict(os.environ,CDK_RSX_BENCH_TMPDIR='/dev/shm/radix-pic')
jobs=[]
for label,pop,w,source in [('distinct','distinct',6,'final-distinct'),('ten-shared','ten-shared',7,'final-ten-shared'),('ten-groups','ten-groups',6,'final-b16-ten-groups'),('ten-shared-scattered','ten-shared',7,'final-ten-shared-scattered')]:
 name='final-'+label;cmd=['node','crypto/bench/radix-checkpoints.mjs','--artifact',str(b/'artifacts/selected'),'--out',str(b/name),'--pocket-ic',str(b/'frozen/pocket-ic'),'--population',pop,'--corpus',str(old/source/'generated-corpus.json'),'--transport','packed','--samples','3','--digit-bits','16','--challenge-bits','128','--query-window','6','--update-window',str(w)];jobs.append((name,cmd))
jobs.append(('replay-selected',['node',str(b/'replay.mjs'),'--root',str(cwd),'--artifact',str(b/'artifacts/selected'),'--out',str(b/'replay-selected'),'--binary',str(b/'frozen/pocket-ic'),'--plan',str(b/'replay-plan.json')]))
jobs.append(('profile-selected',['node',str(old/'profile-packet.mjs'),'--root',str(cwd),'--artifact',str(b/'artifacts/selected'),'--out',str(b/'profile-selected'),'--binary',str(b/'frozen/pocket-ic'),'--request',str(old/'final-distinct/wire/checkpoints-s2-update.request.wire'),'--method','fresh_schnorr_radix_packed_verify']))
(b/'final-plan.json').write_text(json.dumps(jobs,indent=2)+'\n')
def run(job):
 name,cmd=job;start=time.time()
 with open(b/(name+'.log'),'w')as f:r=subprocess.run(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT)
 row={'name':name,'exitCode':r.returncode,'seconds':time.time()-start};print(json.dumps(row),flush=True);return row
with concurrent.futures.ThreadPoolExecutor(max_workers=5)as pool:rows=list(pool.map(run,jobs))
(b/'final-executions.json').write_text(json.dumps(rows,indent=2)+'\n');raise SystemExit(any(r['exitCode']for r in rows))
