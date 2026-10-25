#!/usr/bin/env python3
from pathlib import Path
import datetime,json,os,subprocess,time
base=Path('/srv/shared/code/icrustmem')
root=base/'rrt/bench/fourcans-rsx'
for observed in [False,True]:
    suffix='observer' if observed else 'ordinary'
    artifact=base/('rrt/tmp/perf-round2/phase7-fourcans-native-terminal-outer' if observed else 'rrt/tmp/perf-round2/phase7-fourcans-native-terminal')
    out=base/f'rrt/tmp/perf-round2/phase7-native-terminal-short-{suffix}'
    out.mkdir(exist_ok=False)
    if observed:
        command=['python3',str(root/'scripts/heavy-screen.py'),'--build-dir',str(artifact),'--results-dir',str(out)]
    else:
        command=['bun','bench/benchmark.mjs','--canisters=8','--workload=heavy','--rates=1000','--arrival-rounds=3','--round-ms=600','--batches=1024','--budget=500000000','--concurrency=4096','--callbacks=40','--max-rounds=1000',f'--results-dir={out}']
    launch={'command':command,'cwd':str(root),'artifact':str(artifact),'qualification':'explicit provisional screen','started_at':datetime.datetime.now(datetime.timezone.utc).isoformat()}
    (out/'launch.json').write_text(json.dumps(launch,indent=2)+'\n')
    start=time.monotonic()
    with (out/'run.log').open('wb') as log:
        status=subprocess.run(command,cwd=root,env={**os.environ,'TAKT_BUILD_DIR':str(artifact)},stdout=log,stderr=subprocess.STDOUT).returncode
    result={**launch,'wall_seconds':time.monotonic()-start,'returncode':status}
    (out/'process-receipt.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result),flush=True)
    if status: raise SystemExit(status)
