#!/usr/bin/env python3
from pathlib import Path
import argparse, gzip, hashlib, json, tarfile
p=argparse.ArgumentParser(); p.add_argument("packet",type=Path); a=p.parse_args()
with tarfile.open(a.packet,"r:xz") as t:
    manifest=json.load(t.extractfile("manifest.json"))
    for row in manifest["members"]:
        data=t.extractfile(row["path"]).read()
        assert len(data)==row["bytes"] and hashlib.sha256(data).hexdigest()==row["sha256"],row["path"]
    runner=None
    for label in ["baseline","compact-v1","warm-v1","compact-warm-v1"]:
        report=json.load(t.extractfile(f"runs/{label}/result.json"))
        build=json.load(t.extractfile(f"build/{label}/transient-probe.manifest.json"))
        wasm=gzip.decompress(t.extractfile(f"build/{label}/transient-probe.wasm.gz").read())
        assert report["status"]=="PASS" and build["sourceUnchangedDuringBuild"]
        assert hashlib.sha256(wasm).hexdigest()==report["wasmSha256"]==build["wasmSha256"]
        assert len(report["cases"])==11
        for case in report["cases"]:
            summary=case["summary"]; group=summary["groups"]["replicated"]
            assert group["executions"]==group["committed"]==32
            assert summary["instructionTotalsComplete"] and summary["memoryDetailsComplete"]
            assert not summary["truncated"] and int(summary["droppedExecutions"])==0
        assert report["query"]["groups"]["query"]["executions"]==32
        if runner is None: runner=report["runnerSha256"]
        assert runner==report["runnerSha256"]
print(f"Verified {len(manifest['members'])} packet members and four exact Wasm/PASS receipts.")
print("Large external source/debug archives are checksum references in manifest.json, not required for this check.")
