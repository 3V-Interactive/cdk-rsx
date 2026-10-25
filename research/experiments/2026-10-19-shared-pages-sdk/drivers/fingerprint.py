#!/usr/bin/env python3
import hashlib,json,sys
from pathlib import Path
root=Path(sys.argv[1]).resolve()
files=[]
for directory in ['bench/app-scenarios','bench/four-way/instrument','bench/transport','ver1/crates','ver1/tools','ver1/.cargo']:
    for p in (root/directory).rglob('*'):
        if p.is_file() and not any(x in {'target','__pycache__','results','artifacts'} for x in p.relative_to(root).parts) and p.suffix in {'.rs','.toml','.lock','.sh','.py','.md'}:
            files.append(p)
files += [root/'ver1/Cargo.toml',root/'ver1/Cargo.lock',root/'ver1/rust-toolchain.toml']
print(json.dumps({str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(set(files))},sort_keys=True,indent=2))
