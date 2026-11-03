#!/usr/bin/env python3
"""Reuse exact baseline direct-control samples without changing original evidence."""
import argparse
import hashlib
import json
from pathlib import Path

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("runs",nargs="+",type=Path)
    p.add_argument("--variant",required=True)
    p.add_argument("--output",required=True,type=Path)
    args=p.parse_args()
    args.output.mkdir(parents=True,exist_ok=False)
    receipts=[]
    for number,path in enumerate(args.runs,1):
        path=path.resolve();raw=path.read_bytes();source=json.loads(raw)
        assert source["format"]=="ashroot-overhead-run-v1" and not source.get("failures")
        rows=[r for r in source["measurements"] if r["role"] in ("reference","flat")]
        assert rows and all(r["status"] in ("PASS","NOT_APPLICABLE") for r in rows)
        for row in rows:
            if row["status"]=="PASS":
                assert Path(row["state"]["path"]).is_file() and Path(row["trace"]["path"]).is_file()
        receipt={"path":str(path),"sha256":hashlib.sha256(raw).hexdigest(),
            "variant":source.get("variant"),"samples":len(rows),
            "scope":"Exact existing samples, states, traces and immutable binaries; no rebuild or fresh-run claim."}
        result={**source,"variant":args.variant,"status":"INCOMPLETE","measurements":rows,
            "artifacts":{key:value for key,value in source["artifacts"].items()
                if key.split(":")[1] in ("reference","flat")},
            "scope":{**source["scope"],"roles":["reference","flat"],"completeMatrix":False},
            "provenance":{**source["provenance"],"reusedControlSource":receipt}}
        output=args.output/f"controls-{number:02d}.json"
        data=(json.dumps(result,indent=2)+"\n").encode();output.write_bytes(data)
        receipts.append({**receipt,"composedPath":str(output.resolve()),
            "composedSha256":hashlib.sha256(data).hexdigest()})
    (args.output/"receipt.json").write_text(json.dumps({"format":"ashroot-exact-control-reuse-v1",
        "variant":args.variant,"sources":receipts},indent=2)+"\n")
    print(json.dumps({"status":"COMPOSED_PARTIAL_PROFILE","files":len(receipts)}))
if __name__=="__main__":main()
