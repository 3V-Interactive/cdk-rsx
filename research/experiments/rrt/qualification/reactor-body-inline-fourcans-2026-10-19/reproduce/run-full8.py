from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import datetime,hashlib,json,os,subprocess,time
base=Path('/srv/shared/code/icrustmem');folder=base/'rrt/tmp/perf-round3';root=base/'rrt/tmp/perf-round3/worktrees/reactor-wire-saved';built=folder/'body-inline-fourcans-canonical'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
inputs=json.loads((built/'frozen-inputs.json').read_text())['inputs']
review=json.loads((built/'harness-source-review.json').read_text());harness={p['path']:p['sha256'] for p in review['files']+review['extra_frozen_files']}
assert all(sha(root/p)==h for p,h in inputs.items());assert all(sha(p)==h for p,h in harness.items())
def run_one(flavor):
 control=json.loads((folder/f'join-results-full-{flavor}-8/launch.json').read_text());out=folder/f'body-inline-full-{flavor}-8';out.mkdir(exist_ok=False)
 artifact=folder/('body-inline-fourcans-outer' if flavor=='observer' else 'body-inline-fourcans')
 command=[f'--results-dir={out}' if a.startswith('--results-dir=') else a for a in control['command']]
 launch=dict(command=command,cwd=control['cwd'],artifact=str(artifact),wasm_sha256=sha(artifact/'reactor_cell.wasm'),started_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),runtime=['7e7f9601','584133b4','44babe7b'],base='8b239b71',scope='Exact matched full8 gate, unchanged qualified artifacts; ordinary/observer independent fresh PIC servers run concurrently. No host-wall comparison to sequential control.')
 (out/'launch.json').write_text(json.dumps(launch,indent=2)+'\n');print(json.dumps(launch),flush=True)
 start=time.monotonic()
 with (out/'run.log').open('wb') as log:r=subprocess.run(command,cwd=control['cwd'],env={**os.environ,'TAKT_BUILD_DIR':str(artifact)},stdout=log,stderr=subprocess.STDOUT)
 changed=[p for p,h in inputs.items() if sha(root/p)!=h]+[p for p,h in harness.items() if sha(p)!=h]
 receipt={**launch,'returncode':r.returncode,'wall_seconds':time.monotonic()-start,'changed_inputs':changed};(out/'process-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt),flush=True)
 assert r.returncode==0 and not changed
with ThreadPoolExecutor(max_workers=2) as pool:
 futures=[pool.submit(run_one,label) for label in ['ordinary','observer']]
 for f in futures:f.result()
