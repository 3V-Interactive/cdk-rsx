#!/usr/bin/env python3
import hashlib,json,sys,tarfile
from pathlib import Path
root=Path(sys.argv[1]);sha=lambda b:hashlib.sha256(b).hexdigest()
receipt=json.loads((root/'verification.json').read_bytes());archive=root/receipt['archive']
assert archive.stat().st_size==receipt['bytes'] and sha(archive.read_bytes())==receipt['sha256']
expected={r['path']:r for r in json.loads((root/'members.json').read_bytes())};seen=set()
with tarfile.open(archive,'r:xz') as tar:
 for m in tar:
  assert m.isfile() and m.name in expected and m.name not in seen
  r=expected[m.name];data=tar.extractfile(m).read()
  assert m.size==r['bytes']==len(data) and sha(data)==r['sha256'];seen.add(m.name)
assert seen==set(expected)
print(json.dumps({'status':'PASS_STORED_BYTES','members':len(seen),'archiveSha256':receipt['sha256']}))
