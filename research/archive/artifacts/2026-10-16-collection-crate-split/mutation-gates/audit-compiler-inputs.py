#!/usr/bin/env python3
"""Audit actual canister dep-info against its complete build source fingerprint."""
import hashlib
import json
import shutil
import sys
from pathlib import Path
here=Path(__file__).resolve().parent
repo=here.parents[3]
dest=here/'compiler-dep-info'
hash_file=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
manifest_file=here/'inputs/split/source-before.json'
manifest=json.loads(manifest_file.read_text())
source=repo/'bench/target/wasm64-unknown-unknown/release/rsx_mutation_gates_canister.d'
if sys.argv[1]=='capture':
    assert not dest.exists()
    dest.mkdir()
    shutil.copy2(source,dest/source.name)
else:
    assert sys.argv[1]=='verify'
p=dest/source.name
paths=[]
for word in p.read_text().splitlines()[0].split(': ',1)[1].split():
    f=Path(word).resolve()
    if f.is_relative_to(repo) and 'target' not in f.relative_to(repo).parts:
        assert str(f) in manifest,str(f)
        assert hash_file(f)==manifest[str(f)],str(f)
        paths.append(str(f))
record={'status':'pass','description':'Compiler-emitted Wasm dep-info archived after the final (stable) placement; both placements share source dependencies. Every local non-target dependency is present in the unchanged build source fingerprint.',
    'manifest_sha256':hash_file(manifest_file),'dep_info_sha256':hash_file(p),'dependencies':sorted(set(paths)),'missing':[]}
if sys.argv[1]=='capture':
    (here/'compiler-input-audit.json').write_text(json.dumps(record,indent=2)+'\n')
else:
    assert record==json.loads((here/'compiler-input-audit.json').read_text())
print('PASS:',len(record['dependencies']),'local compiler inputs frozen')
