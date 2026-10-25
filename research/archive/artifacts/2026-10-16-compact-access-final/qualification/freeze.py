#!/usr/bin/env python3
"""Capture or verify the complete qualification inputs, including test runners."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
VER1 = ROOT / 'ver1'
p = argparse.ArgumentParser()
p.add_argument('mode', choices=('capture', 'verify'))
args = p.parse_args()
manifest = HERE / 'source.json'

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

if args.mode == 'capture':
    if manifest.exists():
        raise SystemExit('Refusing to overwrite an existing qualification freeze')
    shared = HERE / 'source-build.sha256'
    subprocess.run(['python3', str(VER1 / 'tools/source-manifest.py'), str(shared)], check=True)
    paths = {VER1 / line.split('  ', 1)[1] for line in shared.read_text().splitlines()}
    for harness in ('apps', 'ic'):
        base = VER1 / 'tests' / harness
        paths.update(base.glob('Cargo.*'))
        paths.update((base / 'src').rglob('*.rs'))
    paths.add(VER1 / 'examples/custom-collections/README.md')
    paths.add(Path(__file__).resolve())
    values = {str(path.relative_to(ROOT)): digest(path) for path in sorted(paths)}
    manifest.write_text(json.dumps(values, indent=2) + '\n')
    with tarfile.open(HERE / 'source.tar.gz', 'w:gz') as archive:
        for relative in values:
            archive.add(ROOT / relative, arcname=relative)
    print(f'Captured {len(values)} source, configuration, tool and harness files')
else:
    values = json.loads(manifest.read_text())
    failures = [relative for relative, expected in values.items()
                if not (ROOT / relative).is_file() or digest(ROOT / relative) != expected]
    if failures:
        raise SystemExit('Changed qualification inputs: ' + ', '.join(failures))
    print(f'PASS: all {len(values)} qualification input hashes match')
