from pathlib import Path
import datetime,hashlib,json,subprocess,sys,time
base=Path('/srv/shared/code/icrustmem');root=base/'rrt/tmp/perf-round4/worktrees/final-value-lifecycle';family=sys.argv[1];out=base/f'rrt/tmp/perf-round4/final-compact-body-{family}-lifecycle'
source={'value':'value-slot-ic','abi':'value-slot-abi-ic','partial':'partial-join-ic'}[family];runner=root/f'ver1/research/experiments/{source}/run.mjs'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
receipt=json.loads((out/'build-receipt.json').read_text());assert receipt['status']=='built_with_unchanged_sources';inputs=receipt['source_hashes'];assert all(sha(root/p)==h for p,h in inputs.items())
command=['node',str(runner),str(out),str(base)];launch={'command':command,'cwd':str(root),'runtime':'623f8d6b','fixture_source':'31cd0987','runner_sha256':sha(runner),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_guarded':len(inputs),'scope':'Existing source-identical actualIC fixture on final623 production; controls reused byhash. No performance claim.'};(out/'run-launch.json').write_text(json.dumps(launch,indent=2)+'\n');t=time.monotonic()
with (out/'run.log').open('wb') as f:r=subprocess.run(command,cwd=root,stdout=f,stderr=subprocess.STDOUT)
changed=[p for p,h in inputs.items() if sha(root/p)!=h];result={**launch,'returncode':r.returncode,'wall_seconds':time.monotonic()-t,'changed_inputs':changed}
(out/'run-process.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result),flush=True);assert r.returncode==0 and not changed
