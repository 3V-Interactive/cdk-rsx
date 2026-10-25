#!/usr/bin/env python3
"""Verify a relocated Minima publication archive without an SDK, build or server."""
import argparse
import base64
import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import tarfile

PIN = '360cc26cccf9d90d38070ed8d7104f4b4a2ca4e586b197af6f1cdd47e9c9fd67'


def digest(stream):
    result, size = hashlib.sha256(), 0
    for chunk in iter(lambda: stream.read(1024 * 1024), b''):
        result.update(chunk)
        size += len(chunk)
    return result.hexdigest(), size


def verify(path):
    checked, source_files, hardlinks, regulars = {}, 0, 0, 0
    with tarfile.open(path, 'r|xz') as archive:
        members = iter(archive)
        first = next(members)
        assert first.name == 'publication-manifest.json' and first.isfile()
        raw_manifest = archive.extractfile(first).read()
        manifest = json.loads(raw_manifest)
        assert manifest['format'] == 'minima-publication-evidence-v1'
        assert manifest['required_external_server']['sha256'] == PIN
        assert not manifest['runtime_self_contained']
        expected = {row['path']: row for row in manifest['retained_files']}
        assert len(expected) == len(manifest['retained_files'])
        expected.update(manifest['metadata_files'])
        assert not any(name.startswith('working-tree-qualification/') and (
            name.endswith('/effective-source.tar.gz') or name.endswith('.patch')) for name in expected)
        assert not set(expected) & {row['path'] for row in manifest['omitted_files']}
        assert not set(expected) & {row['path'] for row in manifest['omitted_server_executables']}
        for member in members:
            name = PurePosixPath(member.name)
            assert not name.is_absolute() and '..' not in name.parts
            assert name.name != 'pocket-ic' and not member.issym()
            assert member.name in expected and member.name not in checked, member.name
            row = expected[member.name]
            if member.islnk():
                assert member.linkname in checked, member.linkname
                actual = checked[member.linkname]
                hardlinks += 1
            else:
                assert member.isfile() and member.size == row['bytes'], member.name
                stream = archive.extractfile(member)
                if member.name.endswith('.source-archive.json.gz'):
                    contents = stream.read()
                    actual = hashlib.sha256(contents).hexdigest(), len(contents)
                    value = json.loads(gzip.decompress(contents))
                    for source in value['files']:
                        source_name = PurePosixPath(source['path'])
                        assert not source_name.is_absolute() and '..' not in source_name.parts
                        assert source_name.name != 'game_of_compute_and_memory.md'
                        source_bytes = base64.b64decode(source['contents_base64'], validate=True)
                        assert len(source_bytes) == source['bytes']
                        assert hashlib.sha256(source_bytes).hexdigest() == source['sha256']
                        source_files += 1
                else:
                    actual = digest(stream)
                regulars += 1
            assert actual == (row['sha256'], row['bytes']), member.name
            checked[member.name] = actual
        assert set(checked) == set(expected), sorted(set(expected) - set(checked))
        assert len(manifest['selected_representative_raw_traces']) > 0
        assert set(manifest['selected_representative_raw_traces']) <= set(checked)
        assert all(row['sha256'] == PIN and row['bytes'] == 320704832
                   for row in manifest['omitted_server_executables'])
    return {'status': 'PASS', 'retained_records_checked': len(checked),
            'regular_contents_checked': regulars, 'content_identical_hardlinks_checked': hardlinks,
            'embedded_source_files_checked': source_files,
            'omitted_files_explicit': len(manifest['omitted_files']),
            'omitted_server_executables': len(manifest['omitted_server_executables']),
            'selected_raw_traces': len(manifest['selected_representative_raw_traces']),
            'manifest_sha256': hashlib.sha256(raw_manifest).hexdigest(),
            'runtime_self_contained': False, 'required_external_server_sha256': PIN}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path)
    parser.add_argument('--receipt', type=Path)
    args = parser.parse_args()
    receipt = json.loads(args.receipt.read_text()) if args.receipt else None
    if receipt:
        with args.archive.open('rb') as stream:
            archive_digest, archive_size = digest(stream)
        assert receipt['sha256'] == archive_digest and receipt['bytes'] == archive_size
    result = verify(args.archive)
    if receipt:
        assert result['manifest_sha256'] == receipt['manifest_sha256']
    print(json.dumps(result, indent=2))
