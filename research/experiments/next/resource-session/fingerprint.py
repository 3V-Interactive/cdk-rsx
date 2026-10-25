#!/usr/bin/env python3
import hashlib,json,os
from pathlib import Path
root=Path(__file__).resolve().parent
files=[]
for base in [root/'ver1',root/'bench']:
 for directory,dirs,names in os.walk(base):
  dirs[:]=[x for x in dirs if x not in {'target','tmp','artifacts','results','reference','.git','.cargo-home','.rustup'}]
  files += [Path(directory)/name for name in names if Path(name).suffix in {'.rs','.toml','.lock','.sh','.py','.md'}]
files += [root/'build.sh',root/'build-deque.sh',root/'fingerprint.py']
manifest={os.path.relpath(p,root/'bench'):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}
(root/'bench/artifacts/source-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(f'{len(manifest)} inputs')
