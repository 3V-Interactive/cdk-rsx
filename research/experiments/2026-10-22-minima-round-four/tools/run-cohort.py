#!/usr/bin/env python3
import argparse,json,os,subprocess,time
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--source',required=True);p.add_argument('--output',required=True);a=p.parse_args()
s=Path(a.source).resolve();o=Path(a.output).resolve();pic='/home/devbox/.local/bin/pocket-ic'
lanes=[('batches','bench/minima/batches.mjs',['core']),('core','bench/minima/run.mjs',['core','core-reject']),('sketches','bench/minima/sketches.mjs',['core','core-reject']),('operations','bench/minima/operations.mjs',['core']),('papers','bench/minima-papers/run.mjs',['papers','papers-io','papers-reject'])]
pending=list(lanes);running=[];finished=[];deadline=time.time()+7200
env=os.environ.copy()
for n in ['RRT_PIC_SERVER_URL','POCKET_IC_MEMORY_ACCESS_VIEWER_PORT','POCKET_IC_MEMORY_ACCESS_VIEWER_URL']:env.pop(n,None)
while pending or running:
 if time.time()>deadline:raise SystemExit('cohort deadline exceeded')
 for lane in list(pending):
  name,host,artifacts=lane
  if not all(list((o/v).glob('*.SHA256SUMS')) for v in artifacts):continue
  args=['node',host,'--artifact',str(o/artifacts[0]),'--out',str(o/(name+'-run')),'--pocket-ic',pic]
  if name in ['core','sketches']:args+=['--reject-artifact',str(o/'core-reject')]
  if name=='papers':args+=['--reject-artifact',str(o/'papers-reject'),'--io-artifact',str(o/'papers-io')]
  log=(o/(name+'-run.log')).open('x');process=subprocess.Popen(args,cwd=s,env=env,stdout=log,stderr=subprocess.STDOUT)
  running.append((name,process,log,args,time.time()));pending.remove(lane)
  print(json.dumps({'started':name,'pid':process.pid}),flush=True)
 for task in list(running):
  name,process,log,args,started=task
  code=process.poll()
  if code is None:continue
  log.close();finished.append({'lane':name,'exitCode':code,'seconds':time.time()-started,'argv':args});running.remove(task)
  (o/'runs.json').write_text(json.dumps(finished,indent=2)+'\n');print(json.dumps(finished[-1]),flush=True)
 time.sleep(2)
if any(r['exitCode'] for r in finished):raise SystemExit(1)
