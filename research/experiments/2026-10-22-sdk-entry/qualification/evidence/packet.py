#!/usr/bin/env python3
"""Seal or verify a frozen qualification file list; never build or call a guest."""
import argparse
import hashlib
import importlib.util
import io
import json
import lzma
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile
import time
import zlib

HERE = Path(__file__).resolve().parent
ROOT = Path('/srv/shared/code/icrustmem')
INPUT = ROOT / 'playground/sdk-entry-20261022/results/census-main-gate/closed-packet-inputs.json'
INPUT_SHA = '57ed792c7db30d996de3c52a23a48223cde113795fa6d94b9ab42d5d7f6e72cb'
INPUT_LOGICAL = 'playground/sdk-entry-20261022/results/census-main-gate/closed-packet-inputs.json'
BASE = 'sdk-entry-c865-qualification-2026-10-22.tar.xz'
PART_BYTES = 95_000_000
spec = importlib.util.spec_from_file_location('codec', HERE / 'codec.py')
codec = importlib.util.module_from_spec(spec)
spec.loader.exec_module(codec)


def check_name(name):
    path = PurePosixPath(name)
    assert name and not path.is_absolute() and '..' not in path.parts
    assert codec.FORBIDDEN not in path.parts
    return path


def sha_chunks(chunks):
    digest = hashlib.sha256()
    size = 0
    for chunk in chunks:
        digest.update(chunk)
        size += len(chunk)
    return digest.hexdigest(), size


def validate_input(value):
    assert value['status'] == 'EXACT_CLOSED_INPUTS_FOR_LOSSLESS_QUALIFICATION_PACKET'
    assert value['candidate'] == 'c865965a5a028c2f96784f5da9d60b70188fcf50'
    assert value['fileCount'] == len(value['files']) == 21469
    assert value['logicalBytes'] == sum(row['bytes'] for row in value['files']) == 3777895491
    names = set()
    for row in value['files']:
        check_name(row['logicalPath'])
        assert codec.FORBIDDEN not in Path(row['path']).parts
        assert Path(row['path']).name not in {'pocket-ic', 'pocket-ic-server', 'pocket-ic-mode555'}
        assert row['logicalPath'] not in names
        assert re.fullmatch('[0-9a-f]{64}', row['sha256'])
        names.add(row['logicalPath'])
    assert INPUT_LOGICAL not in names


def build():
    assert codec.digest(INPUT) == INPUT_SHA
    frozen = json.loads(INPUT.read_text())
    validate_input(frozen)
    assert shutil.disk_usage(HERE).free >= 8_000_000_000, 'Need8GB scratch headroom.'
    objects = HERE / 'objects'
    objects.mkdir()
    builder = codec.Builder(objects)
    started = last_report = time.monotonic()
    for number, expected in enumerate(frozen['files'], 1):
        source = Path(expected['path'])
        status = source.lstat()
        assert stat.S_ISREG(status.st_mode), source
        assert status.st_size == expected['bytes'] and stat.S_IMODE(status.st_mode) == expected['mode'], source
        builder.add(source, expected['logicalPath'])
        actual = builder.rows[-1]
        assert actual['sha256'] == expected['sha256'] and actual['bytes'] == expected['bytes'], source
        actual['groups'] = expected['groups']
        actual['originalPhysicalPath'] = expected['path']
        if time.monotonic() - last_report >= 15 or number == len(frozen['files']):
            print(json.dumps({'phase': 'pin-and-exact-roundtrip', 'files': number,
                  'total': len(frozen['files']), 'uniqueObjects': len(builder.object_sizes),
                  'uniqueBytes': sum(builder.object_sizes.values()),
                  'seconds': round(time.monotonic() - started, 1), 'current': expected['logicalPath']}), flush=True)
            last_report = time.monotonic()
    builder.add(INPUT, INPUT_LOGICAL)
    assert builder.rows[-1]['sha256'] == INPUT_SHA
    for name in ['README.md', 'packet.py', 'codec.py', 'codec-adaptation.json']:
        builder.add(HERE / name, '_packet/' + name)
    index = {
        'format': 'sdk-entry-closed-qualification-packet-v1',
        'zlib': zlib.ZLIB_RUNTIME_VERSION,
        'closedInput': {'path': INPUT_LOGICAL, 'sha256': INPUT_SHA,
                        'files': frozen['fileCount'], 'bytes': frozen['logicalBytes']},
        'sourceSnapshotDependency': frozen['sourceSnapshotDependency'],
        'storage': 'Proven lossless SHA256 objects, exact raw gzip byte slices and closed source-byte recipes. '
                   'Every original compressed SHA is checked before publication and during verification.',
        'files': sorted(builder.rows, key=lambda row: row['path']),
        'objects': [{'sha256': key, 'bytes': size} for key, size in sorted(builder.object_sizes.items())],
        'scope': frozen['scope'], 'omissions': frozen['omissions']}
    data = codec.encoded(index)
    (HERE / 'index.json').write_bytes(data)
    print(json.dumps({'phase': 'tar-xz', 'files': len(index['files']), 'objects': len(index['objects']),
                      'uniqueBytes': sum(builder.object_sizes.values())}), flush=True)
    temporary = HERE / 'packet.tar'
    with tarfile.open(temporary, 'w') as archive:
        def add(name, path):
            info = tarfile.TarInfo(name)
            info.size = path.stat().st_size
            info.mode = 0o644
            info.mtime = 0
            with path.open('rb') as stream:
                archive.addfile(info, stream)
        add('index.json', HERE / 'index.json')
        for row in index['objects']:
            add('objects/' + row['sha256'], objects / row['sha256'])
    output = HERE / BASE
    with output.open('xb') as destination:
        subprocess.run(['xz', '-6', '-T4', '--memlimit-compress=1536MiB', '-c', str(temporary)],
                       stdout=destination, check=True)
    full_sha = codec.digest(output)
    full_size = output.stat().st_size
    if full_size > PART_BYTES:
        pieces = []
        with output.open('rb') as stream:
            number = 1
            while chunk := stream.read(PART_BYTES):
                path = HERE / (BASE + f'.part{number:03d}')
                with path.open('xb') as part:
                    part.write(chunk)
                pieces.append(path)
                number += 1
        assert sum(path.stat().st_size for path in pieces) == full_size
        assert sha_chunks(chunk for path in pieces for chunk in codec.file_chunks(path)) == (full_sha, full_size)
        output.unlink()
    else:
        pieces = [output]
    summary = {'status': 'BUILT_PENDING_VERIFY', 'archiveFormat': 'Standard tar.xz; ordered parts concatenate to one stream.',
               'archiveSha256': full_sha, 'archiveBytes': full_size,
               'parts': [{'path': p.name, 'bytes': p.stat().st_size, 'sha256': codec.digest(p)} for p in pieces],
               'indexSha256': hashlib.sha256(data).hexdigest(), 'closedInputSha256': INPUT_SHA,
               'originalLogicalFiles': frozen['fileCount'], 'originalLogicalBytes': frozen['logicalBytes'],
               'totalLogicalFiles': len(index['files']), 'objects': len(index['objects']),
               'uniqueBytesBeforeXz': sum(builder.object_sizes.values()),
               'candidateSource': frozen['candidate'], 'sourceSnapshotDependency': frozen['sourceSnapshotDependency'],
               'seconds': round(time.monotonic() - started, 1)}
    (HERE / 'packet.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary), flush=True)


class ConcatenatedReader(io.RawIOBase):
    """Read ordinary split-file pieces as their original concatenated stream."""
    def __init__(self, paths):
        self.paths = iter(paths)
        self.stream = None

    def readable(self):
        return True

    def readinto(self, buffer):
        while True:
            if self.stream is None:
                path = next(self.paths, None)
                if path is None:
                    return 0
                self.stream = path.open('rb')
            size = self.stream.readinto(buffer)
            if size:
                return size
            self.stream.close()
            self.stream = None

    def close(self):
        if self.stream is not None:
            self.stream.close()
        super().close()


def verify(extract=None):
    started = last_report = time.monotonic()
    summary = json.loads((HERE / 'packet.json').read_text())
    pieces = []
    for row in summary['parts']:
        check_name(row['path'])
        path = HERE / row['path']
        assert path.stat().st_size == row['bytes'] < 100_000_000
        assert codec.digest(path) == row['sha256']
        pieces.append(path)
    assert sha_chunks(chunk for path in pieces for chunk in codec.file_chunks(path)) == (
        summary['archiveSha256'], summary['archiveBytes'])
    with tempfile.TemporaryDirectory(prefix='.verify-', dir=HERE) as scratch:
        objects = Path(scratch)
        with io.BufferedReader(ConcatenatedReader(pieces)) as compressed:
            with lzma.LZMAFile(compressed) as uncompressed:
                with tarfile.open(fileobj=uncompressed, mode='r|') as archive:
                    members = iter(archive)
                    first = next(members)
                    assert first.name == 'index.json' and first.isfile()
                    data = archive.extractfile(first).read()
                    assert hashlib.sha256(data).hexdigest() == summary['indexSha256']
                    index = json.loads(data)
                    assert index['format'] == 'sdk-entry-closed-qualification-packet-v1'
                    assert index['zlib'] == zlib.ZLIB_RUNTIME_VERSION, 'Original gzip reconstruction requires recorded zlib.'
                    expected = {r['sha256']: r['bytes'] for r in index['objects']}
                    found = set()
                    for member in members:
                        assert member.isfile() and re.fullmatch('objects/[0-9a-f]{64}', member.name)
                        checksum = member.name.split('/')[1]
                        assert checksum not in found and member.size == expected[checksum]
                        found.add(checksum)
                        with (objects / checksum).open('wb') as dest:
                            shutil.copyfileobj(archive.extractfile(member), dest)
                        assert codec.digest(objects / checksum) == checksum
                    assert found == set(expected)
        names, rows = set(), {}
        for number, row in enumerate(index['files'], 1):
            check_name(row['path'])
            assert row['path'] not in names
            names.add(row['path'])
            rows[row['path']] = row
            result = hashlib.sha256()
            size = 0
            target = Path(extract) / row['path'] if extract else None
            if target:
                target.parent.mkdir(parents=True, exist_ok=True)
            with target.open('xb') if target else io.BytesIO() as stream:
                for chunk in codec.logical_chunks(row, objects):
                    result.update(chunk)
                    size += len(chunk)
                    if target:
                        stream.write(chunk)
            assert size == row['bytes'] and result.hexdigest() == row['sha256'], row['path']
            if target:
                target.chmod(row.get('mode', 0o644))
            if time.monotonic() - last_report >= 15:
                print(json.dumps({'phase': 'verify-original-bytes', 'files': number,
                      'total': len(index['files']), 'seconds': round(time.monotonic() - started, 1),
                      'current': row['path']}), flush=True)
                last_report = time.monotonic()
        manifest_row = rows[INPUT_LOGICAL]
        manifest_data = b''.join(codec.logical_chunks(manifest_row, objects))
        assert hashlib.sha256(manifest_data).hexdigest() == INPUT_SHA
        frozen = json.loads(manifest_data)
        validate_input(frozen)
        for expected_row in frozen['files']:
            actual = rows[expected_row['logicalPath']]
            for key in ['bytes', 'sha256', 'mode', 'groups']:
                assert actual[key] == expected_row[key], (actual['path'], key)
            assert actual['originalPhysicalPath'] == expected_row['path']
        assert len(rows) == len(frozen['files']) + 5
        result = {'status': 'PASS_EXACT_STORED_AND_RECONSTRUCTED_BYTES',
                  'originalLogicalFiles': len(frozen['files']), 'originalLogicalBytes': frozen['logicalBytes'],
                  'totalLogicalFiles': len(rows), 'objects': len(found),
                  'archiveSha256': summary['archiveSha256'], 'closedInputSha256': INPUT_SHA,
                  'zlib': zlib.ZLIB_RUNTIME_VERSION, 'allOriginalGzipSha256Exact': True,
                  'sourceCapsulesReconstructedExactly': True, 'allDictionariesAndCanonicalOutputsRetained': True,
                  'guestRunsOrBuilds': False, 'seconds': round(time.monotonic() - started, 1)}
        (HERE / 'verification.json').write_text(json.dumps(result, indent=2) + '\n')
        print(json.dumps(result), flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['build', 'verify'])
    parser.add_argument('--extract', help='Restore original logical files into a new directory (at least3.8GB).')
    args = parser.parse_args()
    if args.command == 'build':
        build()
    else:
        verify(args.extract)
