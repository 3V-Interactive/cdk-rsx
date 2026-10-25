#!/usr/bin/env python3
import hashlib,json,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]
paths=[]
for prefix in ['ver1','bench','runner','tools','analysis']:
 paths.extend(p for p in (root/prefix).rglob('*') if p.is_file() and p.suffix not in ['.pyc'])
paths.extend(root/p for p in ['Cargo.toml','Cargo.lock','baseline-manifest.json','README.md','store-phase-locations.json','instrument-store.py'] if (root/p).is_file())
manifest={str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}
p=Path(sys.argv[1])
if len(sys.argv)>2:
 assert json.loads(p.read_text())==manifest,'frozen experiment source changed'
 print('Source freeze verified',len(manifest))
else:p.write_text(json.dumps(manifest,indent=2)+'\n')
