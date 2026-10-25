from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import datetime, hashlib, json, os, subprocess, time
base=Path('/srv/shared/code/icrustmem')
root=Path.cwd()
folder=base/'rrt/tmp/perf-round3'
built=folder/'saved-completion-fourcans-canonical'
inputs=json.loads((built/'frozen-inputs.json').read_text())['inputs']
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
assert all(sha(root/p)==h for p,h in inputs.items())
assert json.loads((built/'comparison.json').read_text())['all_work_matches']
review=json.loads((built/'harness-source-review.json').read_text())
harness={p['path']:p['sha256'] for p in review['files']+review['extra_frozen_files']}
assert all(sha(p)==h for p,h in harness.items())
package=json.loads((built/'package-receipt.json').read_text())
def run(observed):
    mode='observer' if observed else 'ordinary'
    artifact=folder/('saved-completion-fourcans-outer' if observed else 'saved-completion-fourcans')
    assert sha(artifact/'reactor_cell.wasm')==package[mode]['sha256']
    out=folder/f'saved-completion-full-{mode}-8'
    out.mkdir(exist_ok=False)
    cmd=['bun','bench/diagnostic.mjs' if observed else 'bench/benchmark.mjs','--canisters=8','--workload=heavy','--rates=1000','--arrival-rounds=30','--round-ms=600','--batches=1024','--budget=500000000','--concurrency=4096','--callbacks=40','--max-rounds=1000',f'--results-dir={out}']
    launch={'command':cmd,'cwd':str(base/'rrt/bench/fourcans-rsx'),'artifact':str(artifact),'wasm_sha256':sha(artifact/'reactor_cell.wasm'),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'runtime':'1ee070bf','scope':'One exploratory full8 after mixed short; existing canonical artifact, no compile. Ordinary/observer separate fresh PIC servers run concurrently; host wall is not a sequential speed comparison.'}
    (out/'launch.json').write_text(json.dumps(launch,indent=2)+'\n')
    print(json.dumps({'launched':mode,**launch}),flush=True)
    t=time.monotonic()
    with (out/'run.log').open('wb') as f:r=subprocess.run(cmd,cwd=base/'rrt/bench/fourcans-rsx',env={**os.environ,'TAKT_BUILD_DIR':str(artifact)},stdout=f,stderr=subprocess.STDOUT)
    changed=[str(root/p) for p,h in inputs.items() if sha(root/p)!=h]+[p for p,h in harness.items() if sha(p)!=h]
    receipt={**launch,'returncode':r.returncode,'wall_seconds':time.monotonic()-t,'changed_inputs':changed,'source_guarded':len(inputs),'harness_guarded':len(harness)}
    (out/'process-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
    print(json.dumps({'finished':mode,**receipt}),flush=True)
    assert r.returncode==0 and not changed
with ThreadPoolExecutor(max_workers=2) as pool:
    jobs=[pool.submit(run,k) for k in (False,True)]
    for job in jobs:job.result()
