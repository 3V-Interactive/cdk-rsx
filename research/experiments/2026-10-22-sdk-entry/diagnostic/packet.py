#!/usr/bin/env python3
"""Package closed diagnostics only; never build, capture, or read live source."""
import argparse
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import tarfile
import tempfile
import time
import zlib

HERE = Path(__file__).resolve().parent
ROOT = Path('/srv/shared/code/icrustmem')
SEGMENTS = ROOT / 'playground/segments'
RESULTS = ROOT / 'playground/sdk-entry-20261022/results'
spec = importlib.util.spec_from_file_location('codec', HERE / 'codec.py')
codec = importlib.util.module_from_spec(spec)
spec.loader.exec_module(codec)
COMMITS = {
    '7516': '7516eaf425c4098a38588526a3c57a100dd8fe81',
    '5c': '5c2237f70547470fa5d5a0b79076dcb2b07911ed',
    'c865': 'c865965a5a028c2f96784f5da9d60b70188fcf50',
}
ARCHIVE = 'sdk-entry-root-census-diagnostic-2026-10-22.tar.xz'


def check_name(name):
    path = PurePosixPath(name)
    assert not path.is_absolute() and '..' not in path.parts
    assert path.name != codec.FORBIDDEN
    return path


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT)


def add_tree(builder, source, logical, context=False):
    for directory, children, files in os.walk(source, followlinks=False):
        children[:] = sorted(n for n in children if n not in {'packet', '__pycache__'}
                             and not (Path(directory) / n).is_symlink())
        for name in sorted(files):
            path = Path(directory) / name
            if path.is_symlink() or name in {codec.FORBIDDEN, 'server.log', 'server-port'}:
                continue
            if context and not (path.suffix == '.png' or path.suffix == '.json'
                                and name != 'source-attribution.json'):
                continue
            builder.add(path, str(PurePosixPath(logical) / path.relative_to(source).as_posix()))


def commit_sources(builder, package_paths):
    pins = {'scope': 'Exact Git objects for the frozen package-path set, not the full repository. '
            'Actual dirty-Main compiled bytes are independently preserved in complete canonical capsules.',
            'commits': {}}
    for label, commit in COMMITS.items():
        commit_bytes = git('cat-file', 'commit', commit)
        assert hashlib.sha1(b'commit ' + str(len(commit_bytes)).encode() + b'\0' + commit_bytes).hexdigest() == commit
        blob = builder.put(commit_bytes)
        builder.rows.append({'path': f'source/{label}/commit-object.txt', 'bytes': len(commit_bytes),
                             'sha256': blob, 'encoding': 'identity', 'object': blob, 'mode': 0o644})
        entries = git('ls-tree', '-r', '-z', '--full-tree', commit, '--', *package_paths).split(b'\0')
        rows = []
        process = subprocess.Popen(['git', 'cat-file', '--batch'], cwd=ROOT,
                                   stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        for entry in entries:
            if not entry:
                continue
            metadata, name = entry.split(b'\t', 1)
            mode, kind, object_id = metadata.decode().split()
            name = name.decode()
            check_name(name)
            assert kind == 'blob' and mode in {'100644', '100755'}
            process.stdin.write(object_id.encode() + b'\n')
            process.stdin.flush()
            header = process.stdout.readline().decode().split()
            assert header[:2] == [object_id, 'blob']
            contents = process.stdout.read(int(header[2]))
            assert process.stdout.read(1) == b'\n'
            assert hashlib.sha1(b'blob ' + str(len(contents)).encode() + b'\0' + contents).hexdigest() == object_id
            checksum = builder.put(contents)
            logical = f'source/{label}/tree/{name}'
            builder.rows.append({'path': logical, 'bytes': len(contents), 'sha256': checksum,
                                 'encoding': 'identity', 'object': checksum, 'mode': int(mode, 8) & 0o777})
            rows.append({'path': name, 'git_blob': object_id, 'sha256': checksum, 'bytes': len(contents), 'mode': mode})
        process.stdin.close()
        assert process.wait() == 0
        pins['commits'][label] = {'commit': commit, 'commit_object_sha256': blob, 'files': rows}
    for before, after in [('7516', '5c'), ('5c', 'c865'), ('7516', 'c865')]:
        patch = git('diff', '--binary', COMMITS[before], COMMITS[after], '--', *package_paths)
        checksum = builder.put(patch)
        logical = f'source/{before}-to-{after}.patch'
        builder.rows.append({'path': logical, 'bytes': len(patch), 'sha256': checksum,
                             'encoding': 'identity', 'object': checksum, 'mode': 0o644})
        pins.setdefault('patches', []).append({'path': logical, 'sha256': checksum})
    path = HERE / 'source-identity.json'
    path.write_text(json.dumps(pins, indent=2) + '\n')
    builder.add(path, 'source/identity.json')
    print('source snapshots pinned', {k: len(v['files']) for k, v in pins['commits'].items()}, flush=True)


def build():
    objects = HERE / 'objects'
    objects.mkdir()
    builder = codec.Builder(objects)
    for cohort in ['root-hot', 'census']:
        add_tree(builder, SEGMENTS / cohort, 'captures/' + cohort)
    for label, directory in [('main7c', 'capture-20261022/main'),
                             ('packed32', 'capture-packed32-20261022/packed32')]:
        add_tree(builder, SEGMENTS / directory, 'context/' + label, context=True)
    for label, directory in [('5c', 'root-hot-main-gate'), ('c865', 'census-main-gate')]:
        artifact = RESULTS / directory / 'artifacts/core'
        manifest_path = artifact / 'minima-bench-canister.manifest.json'
        manifest = json.loads(manifest_path.read_text())
        builder.add(manifest_path, f'artifacts/{label}/' + manifest_path.name)
        for row in manifest['outputs']:
            path = artifact / Path(row['path']).name
            assert path.stat().st_size == row['bytes'] and codec.digest(path) == row['sha256']
            builder.add(path, f'artifacts/{label}/' + path.name)
        for name in ['freeze.json', 'build-core-receipt.json']:
            builder.add(RESULTS / directory / name, f'canonical/{label}/' + name)
        print('complete exact artifact pinned', label, manifest['wasmSha256'], flush=True)
    add_tree(builder, RESULTS / 'global-census', 'native/census')
    for name in ['root-hot-source-peer-review.json', 'global-census-source-peer-review.json']:
        builder.add(RESULTS / 'ic' / name, 'reviews/' + name)
    # Existing closed RootHot native proof; omit failed attempts and duplicate precommit patch.
    for name in ['NOTES.md', 'receipt.json', 'summary.json', 'COMMANDS.txt', 'candidate.patch',
                 'source-receipt.json', 'tested-source.tar.gz', 'sdk.log', 'profile.log',
                 'root-slot.log', 'rrt.log', 'rrts.log', 'root-v2.log', 'core.log', 'writes.log']:
        builder.add(RESULTS / 'root-hot' / name, 'native/root-hot/' + name)
    for name in ['server-pin.json', 'catalog-source-review.json', 'catalog-new.compact.json',
                 'tools-notes.md', 'INDEX.md', 'capture.mjs', 'capture-census.mjs', 'attribute.py']:
        builder.add(SEGMENTS / name, 'original-tools/' + name)
    for name in ['wasm-symbolize.py', 'build-app.py']:
        builder.add(ROOT / 'ver1/tools' / name, 'tools/' + name)
    freeze = json.loads((RESULTS / 'census-main-gate/freeze.json').read_text())
    paths = sorted(freeze['sources'])
    assert len(paths) == 1737 and all(PurePosixPath(p).name != codec.FORBIDDEN for p in paths)
    commit_sources(builder, paths)
    for name in ['README.md', 'INDEX.md', 'packet.py', 'codec.py', 'codec-adaptation.json']:
        builder.add(HERE / name, name)
    names = [r['path'] for r in builder.rows]
    assert len(names) == len(set(names))
    index = {'format': 'sdk-entry-closed-diagnostic-packet-v1', 'source_commits': COMMITS,
             'zlib': zlib.ZLIB_RUNTIME_VERSION, 'trace_storage': 'original compressed bytes verbatim',
             'source_capsules': 'Existing proven lossless source-byte deduplication; original gzip hashes verified.',
             'files': sorted(builder.rows, key=lambda row: row['path']),
             'objects': [{'sha256': k, 'bytes': v} for k, v in sorted(builder.object_sizes.items())],
             'omissions': ['PocketIC server binaries, targets and caches, temporary instances, live mutable logs.',
                           'Earlier Main7c/packed32 raw traces and DWARF bundles are context-only outside this packet.',
                           'No production qualification is inferred from these48c diagnostic captures.']}
    data = codec.encoded(index)
    (HERE / 'index.json').write_bytes(data)
    print('packing', len(builder.rows), 'logical files;', sum(builder.object_sizes.values()), 'unique bytes', flush=True)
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
    output = HERE / ARCHIVE
    with output.open('xb') as destination:
        subprocess.run(['xz', '-6', '-T4', '--memlimit-compress=1536MiB', '-c', str(temporary)],
                       stdout=destination, check=True)
    assert output.stat().st_size <= 60_000_000, 'Packet exceeds authorized60MB; preserve and report.'
    summary = {'status': 'BUILT_PENDING_VERIFY', 'archive': ARCHIVE, 'bytes': output.stat().st_size,
               'sha256': codec.digest(output), 'indexSha256': hashlib.sha256(data).hexdigest(),
               'logicalFiles': len(index['files']), 'objects': len(index['objects']),
               'uniqueBytesBeforeXz': sum(builder.object_sizes.values()), 'source_commits': COMMITS}
    (HERE / 'packet.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary), flush=True)


def verify(extract=None):
    summary = json.loads((HERE / 'packet.json').read_text())
    assert codec.digest(HERE / summary['archive']) == summary['sha256']
    with tempfile.TemporaryDirectory(prefix='.verify-', dir=HERE) as scratch:
        objects = Path(scratch)
        with tarfile.open(HERE / summary['archive'], 'r|xz') as archive:
            members = iter(archive)
            first = next(members)
            assert first.name == 'index.json' and first.isfile()
            data = archive.extractfile(first).read()
            assert hashlib.sha256(data).hexdigest() == summary['indexSha256']
            index = json.loads(data)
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
        names = set()
        for row in index['files']:
            check_name(row['path'])
            assert row['path'] not in names
            names.add(row['path'])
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
        result = {'status': 'PASS_EXACT_STORED_AND_RECONSTRUCTED_BYTES', 'files': len(names),
                  'objects': len(found), 'archiveSha256': summary['sha256'], 'zlib': zlib.ZLIB_RUNTIME_VERSION,
                  'sourceCapsulesReconstructedExactly': True, 'traceGzipVerbatim': True,
                  'guestRunsOrBuilds': False}
        (HERE / 'verification.json').write_text(json.dumps(result, indent=2) + '\n')
        print(json.dumps(result), flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=['build', 'verify'])
    parser.add_argument('--extract')
    args = parser.parse_args()
    if args.command == 'build':
        build()
    else:
        verify(args.extract)
