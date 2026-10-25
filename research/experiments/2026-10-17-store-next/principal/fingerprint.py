#!/usr/bin/env python3
"""Freeze the local SDK and focused probe inputs; no parent checkout writes."""
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]

def sources():
    files = {ROOT / 'ver1' / name for name in
             ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml']}
    for package in (ROOT / 'ver1/crates').iterdir():
        files.update(package.rglob('*.rs'))
        files.update(package.glob('Cargo.toml'))
        files.update(package.glob('README.md'))
    files.update((ROOT / 'ver1/tools').rglob('*.py'))
    files.update((ROOT / 'ver1/tools').rglob('*.sh'))
    for folder in ['canister', 'sequence-canister', 'runner']:
        files.update((HERE / folder).rglob('*.rs'))
        files.update((HERE / folder).glob('Cargo.toml'))
        files.update((HERE / folder).glob('Cargo.lock'))
    files.update(HERE.glob('*.py'))
    files.update(HERE.glob('*.sh'))
    return {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted(files)}

mode, path = sys.argv[1:]
path = Path(path)
if mode == 'freeze':
    assert not path.exists()
    path.write_text(json.dumps(sources(), indent=2) + '\n')
elif mode == 'verify':
    expected = json.loads(path.read_text())
    assert sources() == expected, 'qualification inputs changed since freeze'
else:
    raise ValueError(mode)
