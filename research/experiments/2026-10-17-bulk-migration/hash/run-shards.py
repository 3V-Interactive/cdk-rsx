#!/usr/bin/env python3
"""Disjoint cohorts over the existing typed client and server lifecycle."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
HERE=Path(__file__).resolve().parent
label,suite=sys.argv[1:]
assert Path(label).name==label and suite in ["smoke","full"]
count=8
out=HERE/"evidence"/label
out.mkdir(parents=True,exist_ok=True)
assert not (out/"ic.json").exists()
def run(index):
    env=os.environ.copy()
    env.update(HASH_BULK_LABEL=f"{label}-shard-{index}",HASH_BULK_SHARD_INDEX=str(index),HASH_BULK_SHARD_COUNT=str(count))
    with (out/f"shard-{index}.log").open("xb") as log:
        subprocess.run([sys.executable,str(HERE/"run.py"),suite],env=env,check=True,stdout=log,stderr=subprocess.STDOUT)
    print(f"completed shard {index}",flush=True)
with ThreadPoolExecutor(max_workers=count) as pool:list(pool.map(run,range(count)))
reports=[]
receipts=[]
for i in range(count):
    directory=HERE/"evidence"/f"{label}-shard-{i}"
    raw=(directory/"ic.json").read_bytes(); execution=(directory/"execution.json").read_bytes()
    d=json.loads(raw);e=json.loads(execution)
    assert d["status"]==e["status"]=="complete"
    assert d["shard"]=={"index":i,"count":count}
    assert e["exit_code"]==0 and e["remaining_owned_servers"]==0 and e["temporary_removed"]
    assert e["runner_sha256"]==d["runner_binary_sha256"]
    reports.append(d)
    receipts.append({"index":i,"report":str(directory/"ic.json"),"report_sha256":hashlib.sha256(raw).hexdigest(),"execution_sha256":hashlib.sha256(execution).hexdigest()})
common=["suite","artifacts","pocket_ic_version","pocket_ic_sha256","runner_source_sha256","runner_binary_sha256","canister_execution_rate_limiting","measurement","store_fields","matrix_cohorts_total"]
for d in reports[1:]:
    for key in common:assert d[key]==reports[0][key],key
cohorts=[tuple(c)for d in reports for c in d["selected_cohorts"]]
assert len(cohorts)==len(set(cohorts))==reports[0]["matrix_cohorts_total"]
merged=dict(reports[0]);merged["shard"]={"count":count,"merged":True};merged["selected_cohorts"]=sorted(cohorts);merged["shards"]=receipts
merged["cases"]=[r for d in reports for r in d["cases"]]
assert len(merged["cases"])==4*len(cohorts)
seen=set()
for r in merged["cases"]:
    cohort=(r["placement"]=="stable",r["kind"],r["population"],r["trial"])
    assert cohort in set(cohorts) and r["verification_all_entries"]
    key=(r["path"],r["variant"],*cohort)
    assert key not in seen;seen.add(key)
    assert r["path"]in["fresh","migration"] and r["variant"]in["baseline","candidate"]
merged["cases"].sort(key=lambda r:(r["placement"],r["kind"],r["population"],r["trial"],r["path"],r["variant"]))
(out/"ic.json").write_text(json.dumps(merged,indent=2)+"\n")
subprocess.run([sys.executable,str(HERE/"compare.py"),str(out/"ic.json"),str(out/"comparison")],check=True)
print(json.dumps({"status":"complete","cohorts":len(cohorts),"rows":len(merged["cases"]),"report_sha256":hashlib.sha256((out/"ic.json").read_bytes()).hexdigest()}))
