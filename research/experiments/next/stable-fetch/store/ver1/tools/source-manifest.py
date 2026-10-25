#!/usr/bin/env python3
"""Fingerprint all source inputs shared by the Store and cdk-rsx canister builds."""
import hashlib
from pathlib import Path
import sys
root=Path(__file__).resolve().parents[1]
files={root/'Cargo.toml',root/'Cargo.lock',root/'.cargo/config.toml',root/'rust-toolchain.toml'}
for folder in ('crates','canisters'):
    for package in (root/folder).iterdir():
        if not package.is_dir():continue
        files.update(package.rglob('*.rs'))
        files.update(package.glob('Cargo.toml'))
        files.update(package.glob('*.did'))
for path in (root/'tools').rglob('*'):
    if path.suffix in ('.sh','.py'): files.add(path)
text=''.join(f'{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.relative_to(root)}\n' for path in sorted(files))
Path(sys.argv[1]).write_text(text)
