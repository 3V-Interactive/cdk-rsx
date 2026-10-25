#!/usr/bin/env python3
from pathlib import Path
import hashlib,json
here=Path(__file__).resolve().parent
accepted=here.parent
original=accepted.parent
repo=here.parents[4]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
phases=[]
for label,artifacts,manifest,before in [
    ("baseline",original/"baseline/source/bench/artifacts/collections",original/"baseline/source/bench/artifacts/source-manifest.json",None),
    ("pre-affinity",original/"collections-active-pilot-inputs",original/"collections-active-pilot-inputs/source-manifest.json",original/"collections-active-pilot-inputs/source-before-build.json"),
    ("accepted",accepted/"inputs/collections",accepted/"inputs/source-manifest.json",accepted/"source-before-build.json"),
]:
    inputs={}
    for placement in ["retained","stable"]:
        path=artifacts/f"deque-{placement}.wasm"
        inputs[placement]={"path":str(path),"sha256":sha(path)}
    phases.append({"name":label,"artifacts":inputs,"source_manifest":str(manifest),"source_before_build":str(before) if before else None})
config={"runner_source":str(here/"runner"),"protocol_source":str(repo/"bench/protocol"),"phases":phases}
out=here/"run-inputs.json"
assert not out.exists(),"refusing to overwrite prior input config"
out.write_text(json.dumps(config,indent=2)+"\n")
