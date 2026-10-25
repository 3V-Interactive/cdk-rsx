#!/usr/bin/env python3
"""Freeze actual source bytes, including the canonical pipeline and fixture."""
import hashlib
import json
from pathlib import Path
import sys
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
def sources():
    files = {ROOT / 'ver1' / name for name in ['Cargo.toml','Cargo.lock','rust-toolchain.toml','.cargo/config.toml']}
    for package in (ROOT/'ver1/crates').iterdir():
        files.update(package.rglob('*.rs'))
        files.update(package.glob('Cargo.toml'))
        files.update(package.glob('README.md'))
    files.update((ROOT/'ver1/tools').rglob('*.py'))
    files.update((ROOT/'ver1/tools').rglob('*.sh'))
    for folder in ['canister','wide-canister','runner','profile']:
        files.update((HERE/folder).rglob('*.rs'))
        files.update((HERE/folder).glob('Cargo.toml'))
        files.update((HERE/folder).glob('Cargo.lock'))
    files.update(HERE.glob('*.py'))
    return {str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}
if __name__=='__main__':
    mode,path=sys.argv[1:];path=Path(path)
    if mode=='freeze':
        assert not path.exists();path.write_text(json.dumps(sources(),indent=2)+'\n')
    elif mode=='verify':
        assert json.loads(path.read_text())==sources(),'qualification inputs changed'
    else:raise ValueError(mode)
