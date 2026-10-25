#!/usr/bin/env python3
"""Run six independent PocketIC instances; only each fixture's cases serialize."""
import concurrent.futures
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import shutil
import tempfile
import sys
import time

experiment = Path(__file__).resolve().parents[1]
repo = experiment.parents[2]
evidence = Path(sys.argv[1]).resolve()
assert evidence.is_relative_to(repo)
runner = repo / "bench/target/x86_64-unknown-linux-gnu/release/map-insert-profile-runner"
assert runner.is_file()
spec=importlib.util.spec_from_file_location("owned_pocketic_cleanup",repo/"bench/tools/run-api-shards.py")
cleanup=importlib.util.module_from_spec(spec)
spec.loader.exec_module(cleanup)

def work(job):
    mode, placement = job
    name = f"{mode}-{placement}"
    tmp = Path(tempfile.mkdtemp(prefix="ip",dir=repo/"bench/tmp"))
    env = dict(os.environ, TMPDIR=str(tmp), POCKET_IC_MUTE_SERVER="1")
    command = [str(runner), str(evidence/"wasm"/f"{name}.wasm"),str(evidence/f"{name}.json"),mode,placement,"1" if mode=="trace" else "3"]
    started=time.time()
    with (evidence/f"{name}.log").open("x") as log:
        result=subprocess.Popen(command,env=env,stdout=log,stderr=subprocess.STDOUT)
        code=result.wait()
    server=(repo/"ver1/tmp/pocketic16/pocket-ic").resolve()
    port=tmp/f"pocket_ic_{result.pid}.port"
    stopped=[cleanup.stop_server(identity,server,port) for identity in cleanup.owned_servers(server,port)]
    assert all(row["stopped"] for row in stopped)
    shutil.rmtree(tmp)
    row={"name":name,"command":command,"exit_code":code,"elapsed_seconds":time.time()-started,"temporary_directory":str(tmp),"temporary_removed":True,"server_cleanup":stopped}
    print(json.dumps(row),flush=True)
    return row

jobs=[(mode,placement) for placement in ("retained","stable") for mode in ("control","profile","trace")]
started=time.time()
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
    workers=list(pool.map(work,jobs))
report={"workers":workers,"elapsed_seconds":time.time()-started,"runner_sha256":hashlib.sha256(runner.read_bytes()).hexdigest(),"status":"complete" if all(w["exit_code"]==0 for w in workers) else "failed"}
(evidence/"execution.json").write_text(json.dumps(report,indent=2)+"\n")
assert report["status"]=="complete"
