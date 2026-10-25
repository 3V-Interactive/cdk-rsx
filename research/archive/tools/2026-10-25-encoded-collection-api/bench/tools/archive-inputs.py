#!/usr/bin/env python3
"""Preserve the exact source closure, independent of future working-tree edits."""
import hashlib,json,sys,tarfile
from pathlib import Path
root=Path(__file__).resolve().parents[1]
destination=Path(sys.argv[1]).resolve()
manifest=json.loads((root/'artifacts/source-manifest.json').read_text())
assert not (destination/'source-inputs.tar.gz').exists(), 'refuse overwriting source archive'
assert not (destination/'source-manifest.json').exists(), 'refuse overwriting source manifest'
with tarfile.open(destination/'source-inputs.tar.gz','w:gz') as archive:
    for relative,digest in manifest.items():
        source=root/relative
        assert hashlib.sha256(source.read_bytes()).hexdigest()==digest,relative
        archive.add(source,arcname='inputs/'+relative.replace('..','_parent'),recursive=False)
(destination/'source-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
