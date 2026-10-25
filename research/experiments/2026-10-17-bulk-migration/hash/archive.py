#!/usr/bin/env python3
"""Lossless deterministic compression; original evidence is never deleted."""
import gzip
import hashlib
import io
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE / 'evidence'
manifest = ROOT / 'archive-manifest.json'
if sys.argv[1:] == ['restore']:
    for row in json.loads(manifest.read_text()):
        compressed = ROOT / row['compressed']
        encoded = compressed.read_bytes()
        assert hashlib.sha256(encoded).hexdigest() == row['compressed_sha256']
        raw = gzip.decompress(encoded)
        assert hashlib.sha256(raw).hexdigest() == row['original_sha256']
        target = ROOT / row['original']
        if target.exists():
            assert target.read_bytes() == raw
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(raw)
    print('restored and verified', len(json.loads(manifest.read_text())), 'files')
else:
    assert not sys.argv[1:]
    rows = []
    for path in sorted(ROOT.rglob('*')):
        if not path.is_file() or path.is_symlink():
            continue
        if path.suffix != '.log' and path.name not in ['ic.json', 'paired-view.json', 'partial-pairs.json', 'samples.csv', 'summary.json']:
            continue
        raw = path.read_bytes()
        buffer = io.BytesIO()
        with gzip.GzipFile(fileobj=buffer, mode='wb', filename='', mtime=0) as stream:
            stream.write(raw)
        encoded = buffer.getvalue()
        compressed = path.with_name(path.name + '.gz')
        if compressed.exists():
            assert compressed.read_bytes() == encoded, compressed
        else:
            compressed.write_bytes(encoded)
        rows.append({'original': str(path.relative_to(ROOT)), 'original_bytes': len(raw), 'original_sha256': hashlib.sha256(raw).hexdigest(), 'compressed': str(compressed.relative_to(ROOT)), 'compressed_bytes': len(encoded), 'compressed_sha256': hashlib.sha256(encoded).hexdigest()})
    manifest.write_text(json.dumps(rows, indent=2) + '\n')
    print(json.dumps({'files': len(rows), 'original_bytes': sum(row['original_bytes'] for row in rows), 'compressed_bytes': sum(row['compressed_bytes'] for row in rows)}))
