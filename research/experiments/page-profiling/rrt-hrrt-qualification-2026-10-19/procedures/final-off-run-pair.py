from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import datetime,hashlib,json,os,subprocess,sys,time
base=Path('/srv/shared/code/icrustmem');source=base/'rrt/tmp/page-profile/worktrees/integration';outbase=base/'rrt/tmp/page-profile/integration/final-off';kind=sys.argv[1];assert kind in ['rrt','hrrt'];out=outbase/kind
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
if kind=='rrt':
 inputs={str(source/p):h for p,h in json.loads((out/'canonical/frozen-inputs.json').read_text())['inputs'].items()};artifacts=[out/'fourcans',out/'fourcans-outer'];control=base/'rrt/tmp/perf-round8/rrt-candid-direct-wire'
else:
 manifest=json.loads((base/'rrt/tmp/hrrt/fourcans-page-profile-final-off/manifest.json').read_text());inputs={row['path']:row['sha256'] for row in manifest['sources']};artifacts=[base/'rrt/tmp/hrrt/fourcans-page-profile-final-off',base/'rrt/tmp/hrrt/fourcans-page-profile-final-off-outer'];control=base/'rrt/tmp/perf-round8/combined-candid-wire-admission/hrrt'
assert all(sha(p)==h for p,h in inputs.items())
hostfiles=[]
for folder in ['rrt/bench/fourcans-rsx/bench','rrt/bench/fourcans-rsx/support','rrt/bench/chat-rsx/bench']:
 hostfiles.extend(p for p in(source/folder).glob('*.mjs'))
hostpins={str(p):sha(p) for p in hostfiles};(out/'host-pins.json').write_text(json.dumps(hostpins,indent=2)+'\n')
def flag(args,name,value):
 prefix='--'+name;args=[str(x) for x in args];result=[];i=0;found=False
 while i<len(args):
  if args[i]==prefix:assert not found;found=True;result.extend([prefix,str(value)]);i+=2
  elif args[i].startswith(prefix+'='):assert not found;found=True;result.append(prefix+'='+str(value));i+=1
  else:result.append(args[i]);i+=1
 if not found:result.append(prefix+'='+str(value))
 return result

def run(flavor,artifact):
 prior=control/f'full-{flavor}-16/launch.json';launch0=json.loads(prior.read_text());folder=out/f'full-{flavor}-16';folder.mkdir(exist_ok=False);wasm=sha(artifact/'reactor_cell.wasm');command=flag(launch0['command'],'results-dir',folder);command=flag(command,'expected-wasm-sha256',wasm)
 for key,value in [('build-dir',artifact),('build-manifest',artifact/'manifest.json')]:
  if any(a.startswith('--'+key) for a in command):command=flag(command,key,value)
 assert '--canisters=16'in command and '--arrival-rounds=30'in command and '--workload=heavy'in command
 launch={'command':command,'cwd':str(source/'rrt/bench/fourcans-rsx'),'artifact':str(artifact),'wasm_sha256':wasm,'runtime':'da571347bfbe8a8ba549edd74e3218c1e7de775f','source_root':str(source),'control_launch':str(prior),'control_launch_sha256':sha(prior),'RRT_PIC_STATE_DIR':str(base/'rrt/tmp/pic'),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'scope':'Final page profiler DEFAULT OFF: internal direct blocks restored before monomorphization, promoted tool ordinary path. No markers, scratch reservation or artifact page transformation. Fresh DID/canonical build and exact heavy16, normal primary plus publication tail. Original selected control reused by hash. Exact coherent source and locked dependencies; qualified selected control reused unchanged.'}
 (folder/'launch.json').write_text(json.dumps(launch,indent=2)+'\n');print(json.dumps({'started':flavor,'kind':kind,'folder':str(folder)}),flush=True);start=time.monotonic()
 with(folder/'run.log').open('xb')as log:result=subprocess.run(command,cwd=launch['cwd'],env={**os.environ,'TAKT_BUILD_DIR':str(artifact),'RRT_PIC_STATE_DIR':launch['RRT_PIC_STATE_DIR']},stdout=log,stderr=subprocess.STDOUT)
 changed=[p for p,h in {**inputs,**hostpins}.items()if sha(p)!=h];receipt={**launch,'returncode':result.returncode,'wall_seconds':time.monotonic()-start,'changed_inputs':changed};(folder/'process-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps({'finished':flavor,'kind':kind,'status':result.returncode,'changed':changed}),flush=True);assert result.returncode==0 and not changed
with ThreadPoolExecutor(max_workers=2)as pool:
 futures=[pool.submit(run,label,artifact)for label,artifact in zip(['ordinary','observer'],artifacts)]
 for future in futures:future.result()
