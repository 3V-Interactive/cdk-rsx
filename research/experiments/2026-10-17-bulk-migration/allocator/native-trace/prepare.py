#!/usr/bin/env python3
"""Materialize the exact original driver SDK without editing any worktree source."""
import argparse
import hashlib
import io
import json
import pathlib
import shutil
import subprocess
import tarfile

ROOT = pathlib.Path(__file__).resolve().parents[5]
COMMIT = '6c8f9990839637badef9fdd8a98ada9b6f39571e'
BASE = '1eadee26811bbee62521ae24abee52154adda695'
DEST = ROOT / 'tmp/trace-sdk'
CRATES = ('cdk-rsx-store', 'cdk-rsx-store-derive', 'cdk-rsx-collections')
PINNED = {
    'ver1/crates/cdk-rsx-store/src/module/consuming.rs': 'bbdd19aa72ba92425f9b4ff746f794ffe3280fabab1f30a1c3705cebbe99998e',
    'ver1/crates/cdk-rsx-collections/src/map/consuming.rs': '9e30bb41f5fa93dda78a61373cd50c0ba031589606ac32cd7f427e1a4afbd0d0',
}
parser = argparse.ArgumentParser()
parser.add_argument('--driver-source', type=pathlib.Path,
    default=pathlib.Path(__file__).resolve().parents[2] / 'driver/source')
args = parser.parse_args()
patch = (args.driver_source / 'flat-consuming.patch').resolve()
assert hashlib.sha256(patch.read_bytes()).hexdigest() == '6802da474e32805cfa3d0175faf6c8a2f159913b86eace3ae9dcb39ee4a64f01'
archive = subprocess.check_output(['git', '-C', ROOT, 'archive', BASE, *('ver1/crates/' + c for c in CRATES)])
if DEST.exists():
    shutil.rmtree(DEST)
DEST.mkdir(parents=True, exist_ok=True)
with tarfile.open(fileobj=io.BytesIO(archive)) as source:
    source.extractall(DEST, filter='data')
subprocess.run(['git', '-C', ROOT, 'apply', '--unidiff-zero',
                '--directory=tmp/trace-sdk', str(patch)], check=True)
(DEST / 'Cargo.toml').write_text('''[workspace]
members = ["ver1/crates/cdk-rsx-store", "ver1/crates/cdk-rsx-store-derive", "ver1/crates/cdk-rsx-collections"]
resolver = "3"
[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.99"
license = "Apache-2.0"
''')
for name, digest in PINNED.items():
    assert hashlib.sha256((DEST / name).read_bytes()).hexdigest() == digest, name
lines = [f'{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.relative_to(DEST)}\n'
         for p in sorted(DEST.rglob('*')) if p.is_file()]
manifest = ''.join(lines)
assert hashlib.sha256(manifest.encode()).hexdigest() == 'e030e7bf46203fe1b701540f0e89ad0444405f63fd2b80ff57b67eea1b5a183b'
evidence = ROOT / 'research/experiments/2026-10-17-bulk-migration/allocator/evidence'
(evidence / 'native-ranges-sdk.sha256').write_text(manifest)
print(json.dumps({'source': COMMIT, 'snapshot': str(DEST), 'files': len(lines),
                  'manifest_sha256': hashlib.sha256(manifest.encode()).hexdigest()}))
