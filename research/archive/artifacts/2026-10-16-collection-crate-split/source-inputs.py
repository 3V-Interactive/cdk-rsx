#!/usr/bin/env python3
"""Freeze actual crate-split sources/configuration and verify unchanged builds."""
from pathlib import Path
import argparse, hashlib, json, os, tarfile
p = argparse.ArgumentParser(); p.add_argument('action', choices=['record', 'verify']); a = p.parse_args()
out = Path(__file__).resolve().parent
repo = next(p for p in out.parents if (p/'ver1/Cargo.toml').exists())
ignored = {'target','tmp','artifacts','results','reference','.git','.cargo-home','.rustup'}
outputs = {'ver1/tests/apps/report.json','ver1/tests/ic/measurements.json'}
files = set()
for tree in ['ver1','bench']:
    for current,dirs,names in os.walk(repo/tree):
        dirs[:] = [d for d in dirs if d not in ignored]
        for name in names:
            f = Path(current)/name
            if f.suffix in {'.rs','.toml','.lock','.sh','.py','.mo','.did','.json'} and str(f.relative_to(repo)) not in outputs:
                files.add(f)
for crate in ['cdk-rsx','cdk-rsx-management','cdk-rsx-macros']:
    files.add(repo/'ver1/crates'/crate/'README.md')
manifest = {str(f.relative_to(repo)):hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(files)}
record = out/'source.json'
if a.action == 'record':
    assert not record.exists(), 'evidence immutable: use a new namespace after production changes'
    record.write_text(json.dumps(manifest,indent=2)+'\n')
    with tarfile.open(out/'source.tar.gz','w:gz') as archive:
        for f in manifest:archive.add(repo/f,arcname=f)
else:
    previous=json.loads(record.read_text())
    assert manifest==previous, {p:(previous.get(p),manifest.get(p)) for p in previous.keys()|manifest.keys() if previous.get(p)!=manifest.get(p)}
    (out/'source-after.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(a.action,len(manifest),'source/config files')
