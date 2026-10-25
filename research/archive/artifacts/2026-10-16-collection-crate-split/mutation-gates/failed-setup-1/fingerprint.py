#!/usr/bin/env python3
import argparse, hashlib, json, os
from pathlib import Path
parser=argparse.ArgumentParser()
parser.add_argument("action",choices=["record","verify"])
parser.add_argument("record",type=Path)
parser.add_argument("source",type=Path)
parser.add_argument("fixture",type=Path)
a=parser.parse_args()
paths=[]
pruned={"target","tmp",".cargo-home",".rustup",".git","artifacts","results"}
for root in [a.source.resolve()/"ver1",a.fixture.resolve()]:
    for directory,dirs,files in os.walk(root):
        dirs[:]=[name for name in dirs if name not in pruned]
        paths += [Path(directory)/name for name in files if Path(name).suffix in {".rs",".toml",".lock"}]
paths += [a.source.resolve()/"ver1/crates"/crate/"README.md" for crate in ["cdk-rsx", "cdk-rsx-macros", "cdk-rsx-management-canister"]]
manifest={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(set(paths))}
if a.action=="record":
    assert not a.record.exists(),"manifest already exists"
    a.record.write_text(json.dumps(manifest,indent=2)+"\n")
else:
    assert manifest==json.loads(a.record.read_text()),"build input changed"
