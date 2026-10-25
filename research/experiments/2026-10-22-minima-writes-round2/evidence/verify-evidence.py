#!/usr/bin/env python3
"""Verify published stored bytes without extracting files to disk or executing payloads."""
import hashlib,json,sys,tarfile
from pathlib import Path,PurePosixPath
root=Path(sys.argv[1]);sha=lambda b:hashlib.sha256(b).hexdigest()
r=json.loads((root/'verification.json').read_bytes());archive=root/r['archive']
assert archive.stat().st_size==r['bytes'] and sha(archive.read_bytes())==r['sha256']
for name,key in [('members.json','membersManifest'),('omissions.json','omissionsManifest')]:
 b=(root/name).read_bytes();assert len(b)==r[key]['bytes'] and sha(b)==r[key]['sha256']
rows=json.loads((root/'members.json').read_bytes());expected={x['path']:x for x in rows};assert len(rows)==len(expected)
seen=set()
with tarfile.open(archive,'r:xz') as tar:
 for m in tar:
  p=PurePosixPath(m.name);assert not p.is_absolute() and '..' not in p.parts
  assert m.isfile() and m.name in expected and m.name not in seen
  x=expected[m.name];b=tar.extractfile(m).read()
  assert m.size==x['bytes']==len(b) and sha(b)==x['sha256'];seen.add(m.name)
assert seen==set(expected)
print(json.dumps({'status':'PASS_STORED_BYTES','members':len(seen),'archiveSha256':r['sha256']}))
