#!/usr/bin/env python3
from pathlib import Path
import argparse,gzip,hashlib,json,tarfile
p=argparse.ArgumentParser();p.add_argument("packet",type=Path);a=p.parse_args()
with tarfile.open(a.packet,"r:xz") as t:
 m=json.load(t.extractfile("manifest.json"))
 for row in m["members"]:
  b=t.extractfile(row["path"]).read()
  assert len(b)==row["bytes"] and hashlib.sha256(b).hexdigest()==row["sha256"],row["path"]
 r=json.load(t.extractfile("run/result.json"));b=json.load(t.extractfile("build/transient-probe.manifest.json"))
 w=gzip.decompress(t.extractfile("build/transient-probe.wasm.gz").read())
 assert r["status"]=="PASS" and b["sourceUnchangedDuringBuild"]
 assert hashlib.sha256(w).hexdigest()==r["wasmSha256"]==b["wasmSha256"]
 for c in r["cases"]:
  s=c["summary"];g=s["groups"]["replicated"]
  assert g["executions"]==g["committed"]==32 and s["instructionTotalsComplete"] and s["memoryDetailsComplete"]
  assert not s["truncated"] and int(s["droppedExecutions"])==0
 assert r["query"]["groups"]["query"]["executions"]==32
 clean=json.load(t.extractfile("owned-process-cleanup.json"))
 assert all(v["shutdown_exit_code"]==0 and not v["process_still_exists"] for v in clean["sessions"])
print(f"Verified {len(m['members'])} members, exact installed Wasm, complete PASS cohort and owned-session shutdowns.")
print("Matched controls/common fixture are in the checksum-pinned paired rejected-cache packet.")
