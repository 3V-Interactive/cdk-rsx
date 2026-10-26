#!/usr/bin/env python3
"""Verify imported Dalek files, ordered immutable patches and current source."""
from pathlib import Path
import hashlib
import json
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[4]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def file_digest(path):
    """None records an absent file at an added/deleted layer boundary."""
    return digest(path.read_bytes()) if path.is_file() else None


def compiled_files(package):
    files = {str(path.relative_to(package)): digest(path.read_bytes())
             for path in (package / 'src').rglob('*') if path.is_file()}
    for name in ('Cargo.toml', 'Cargo.toml.orig', 'LICENSE', 'build.rs'):
        if (package / name).exists():
            files[name] = digest((package / name).read_bytes())
    return dict(sorted(files.items()))


(ROOT / 'crypto/tmp').mkdir(parents=True, exist_ok=True)

for name in ('curve25519-dalek', 'ed25519-dalek'):
    package = ROOT / 'crypto/algo/curves/vendor' / name
    receipt = json.loads((package / 'COMBINED.json').read_text())
    source = json.loads((package / receipt['importedSourceReceipt']).read_text())
    current = compiled_files(package)
    assert current == receipt['compiledFileHashes'], (name, 'current source differs from COMBINED')
    assert len(current) == receipt['compiledFilesVerified'], (name, 'compiled count')
    assert len(source['files_copied']) == receipt['importedFilesVerified'], (name, 'imported count')
    for relative, expected in receipt.get('supportingFileHashes', {}).items():
        assert file_digest(package / relative) == expected, (name, relative, 'supporting file hash')
    with tempfile.TemporaryDirectory(prefix=name + '-replay-', dir=ROOT / 'crypto/tmp') as temporary:
        replay = Path(temporary)
        # Isolate git-style patch paths from the outer workspace repository.
        subprocess.run(['git', 'init', '--quiet'], cwd=replay, check=True)
        for relative, expected in source['files_copied'].items():
            data = (Path(source['origin']) / relative).read_bytes()
            assert digest(data) == expected, (name, relative, 'original import hash')
            target = replay / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        for layer in receipt['layers']:
            patch = package / layer['path']
            assert digest(patch.read_bytes()) == layer['sha256'], (name, layer['path'], 'layer hash')
            if 'sourceReceipt' in layer:
                assert file_digest(package / layer['sourceReceipt']) == layer['sourceReceiptSha256'], (name, layer['sourceReceipt'], 'layer source receipt hash')
            for relative, hashes in layer.get('changedFiles', {}).items():
                assert file_digest(replay / relative) == hashes['beforeSha256'], (name, relative, 'layer input')
            subprocess.run(['git', 'apply', '--unidiff-zero', '-p1', str(patch)], cwd=replay, check=True)
            for relative, hashes in layer.get('changedFiles', {}).items():
                assert file_digest(replay / relative) == hashes['afterSha256'], (name, relative, 'layer output')
        assert compiled_files(replay) == current, (name, 'full replay differs')
    assert compiled_files(package) == current, (name, 'source changed during verification')
    for relative, expected in receipt.get('supportingFileHashes', {}).items():
        assert file_digest(package / relative) == expected, (name, relative, 'supporting file changed during verification')
    print(name, receipt['importedFilesVerified'], 'imported files,',
          receipt['compiledFilesVerified'], 'compiled files,', len(receipt['layers']), 'layers: replay PASS')
