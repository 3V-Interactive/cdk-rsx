#!/usr/bin/env python3
"""Build one frozen Minima cohort with the canonical builder and one leased target."""
import argparse,fcntl,json,os,subprocess,time
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--source',required=True);p.add_argument('--output',required=True);a=p.parse_args()
source=Path(a.source).resolve();output=Path(a.output).resolve();output.mkdir(parents=True,exist_ok=False)
root=Path('/srv/shared/code/icrustmem')
target=root/'playground/transient-allocator-20261021/results/compact/target'
lease=root/'playground/allocator-papers-20261021/results/page-bins/target.lock'
variants=[('core','bench/minima/Cargo.toml',None),('core-reject','bench/minima/Cargo.toml','reject-contract'),('papers','bench/minima-papers/Cargo.toml',None),('papers-io','bench/minima-papers/Cargo.toml','io-counts'),('papers-reject','bench/minima-papers/Cargo.toml','reject-contract')]
env=os.environ.copy();env['CARGO_TARGET_DIR']=str(target);env['CARGO_BUILD_JOBS']='16'
rows=[]
with lease.open('a+') as lock:
 fcntl.flock(lock,fcntl.LOCK_EX)
 for name,manifest,features in variants:
  argv=['python3',str(source/'ver1/tools/build-app.py'),'--manifest-path',str(source/manifest),'--out-dir',str(output/name),'--offline','--locked','--debug-artifacts']
  if features:argv+=['--features',features]
  started=time.time();log=output/(name+'-build.log')
  print(json.dumps({'building':name,'source':str(source),'log':str(log)}),flush=True)
  # Source the pinned environment before invoking the canonical structured argv.
  with log.open('x') as stream:
   result=subprocess.run(['bash','-c','source "$1/ver1/tools/env.sh" && shift && exec "$@"','minima-build',str(source),*argv],cwd=source,env=env,stdout=stream,stderr=subprocess.STDOUT)
  rows.append({'variant':name,'argv':argv,'log':str(log),'seconds':time.time()-started,'exitCode':result.returncode})
  (output/'builds.json').write_text(json.dumps(rows,indent=2)+'\n')
  if result.returncode:raise SystemExit(result.returncode)
  markers=list((output/name).glob('*.SHA256SUMS'));assert len(markers)==1,(name,markers)
  print(json.dumps({'complete':name,'seconds':rows[-1]['seconds']}),flush=True)
print(json.dumps({'status':'ALL_FIVE_CANONICAL_BUILDS_PASS','source':str(source),'output':str(output)}),flush=True)
