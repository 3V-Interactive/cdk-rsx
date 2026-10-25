#!/usr/bin/env python3
"""Snapshot reproducible inputs; runner validates them before and after execution."""
from pathlib import Path
import hashlib,json
root=Path(__file__).resolve().parents[1]
repo=root.parent
old=repo.parent/'cdk-rs-bench'
files=set()
for folder in [repo/'ver1/crates',root,old]:
    for p in folder.rglob('*'):
        if any(part in {'target','tmp','artifacts','results','reference','.git'} for part in p.relative_to(folder).parts):continue
        if p.is_file() and (p.suffix in {'.rs','.toml','.lock','.sh','.py'}):files.add(p)
for p in [repo/'ver1/.cargo/config.toml',repo/'ver1/rust-toolchain.toml',repo/'ver1/Cargo.lock',repo/'ver1/Cargo.toml',repo/'ver1/tools/env.sh',repo/'ver1/tools/wasm-retain/env.sh']:
    files.add(p)
import os
manifest={os.path.relpath(p,root):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}
(root/'artifacts/source-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(f'Fingerprinted {len(manifest)} source/config inputs.')
