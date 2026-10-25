#!/usr/bin/env python3
"""Adapt round-four compact packaging for this round's frozen evidence only."""
import gzip
import hashlib
import io
import json
import tarfile
from pathlib import Path, PurePosixPath

ROOT = next(p for p in Path(__file__).resolve().parents if (p / 'ver1').is_dir() and (p / 'research').is_dir())
LOCAL = ROOT / 'playground/minima-writes-20261022'
STUDY = ROOT / 'research/experiments/2026-10-22-minima-writes'
OUT = STUDY / 'evidence'
SELECTED = '2512e70ea26cf466d612e3302151fc38eafeec0d'
COHORTS = ['baseline', 'candidate', 'final-main', 'final-main-v2', 'final-main-v3']
GROUPS = ['tools', 'results/engine', 'results/filters', 'results/sketches', 'results/papers', 'results/bench']
TOP_RESULTS = ['combined-metadata.json', 'combined-native.log', 'final-native-metadata.json',
               'final-native.log', 'final-v2-write-native.log', 'final-build.log', 'final-run.log',
               'final-v2-build.log', 'final-v2-run.log', 'ic-source-pins.json', 'ic-write-source.md',
               'server-dedup.json', 'cache-cleanup.json', 'native-incremental-cleanup.json']
SUFFIXES = {'.json', '.jsonl', '.ndjson', '.md', '.csv', '.log', '.txt', '.mjs', '.ts', '.wasm',
            '.py', '.sh', '.patch', '.rs', '.toml', '.lock', '.sha256'}
OMIT_ENDS = ('.raw.wasm', '.wasm-tool', '.source-archive.json.gz', '.debug-sources.json.gz', '.source-before.json')
sha = lambda data: hashlib.sha256(data).hexdigest()
records, omissions, input_stats = [], [], {}
trace_count = execution_count = 0


def allowed(path):
    # Check the protected filename before stat/read/hash, even in explicit roots.
    return path.name != 'game_of_compute_and_memory.md' and not any(
        part in {'__pycache__', 'tmp', 'target', 'node_modules'} or part.startswith('.cdk-')
        for part in path.parts)


def read(path):
    assert allowed(path) and not path.is_symlink(), path
    before = path.stat()
    data = path.read_bytes()
    after = path.stat()
    assert (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns), path
    assert len(data) == before.st_size, path
    input_stats[str(path)] = (after.st_size, after.st_mtime_ns)
    return data


def load(path):
    return json.loads(read(path))


def ended(directory):
    value = load(directory / 'session/shutdown.json')
    assert value['exitCode'] == 0 and value.get('signal') is None
    assert value.get('teardownError') is None and value['temporaryDirectoryRemoved'] is True


def passed(directory, filename, count):
    value = load(directory / filename)
    assert value['status'] == 'PASS' and len(value['rows']) == count, directory
    assert not (directory / 'failure.json').exists(), directory
    ended(directory)


def preflight():
    # Partial captures remain FAIL; never apply successful-result assertions to them.
    for cohort in ['baseline', 'candidate']:
        directory = LOCAL / 'results' / cohort / 'writes-run'
        failure = load(directory / 'failure.json')
        assert failure['status'] == 'FAIL' and len(failure['rows']) == 131
        ended(directory)
    passed(LOCAL / 'results/baseline/writes-retry-run', 'result.json', 144)
    passed(LOCAL / 'results/baseline/writes-final-run', 'result.json', 156)
    for cohort in ['candidate', 'final-main-v2', 'final-main-v3']:
        for lane, filename, count in [('core', 'results.json', 159), ('sketches', 'results.json', 150),
                                      ('papers', 'result.json', 32), ('operations', 'results.json', 37),
                                      ('batches', 'results.json', 48)]:
            passed(LOCAL / 'results' / cohort / (lane + '-run'), filename, count)
    passed(LOCAL / 'results/final-main-v2/writes-run', 'result.json', 156)
    passed(LOCAL / 'results/final-main-v3/writes-run', 'result.json', 156)
    for cohort in ['final-main-v2', 'final-main-v3']:
        builds = load(LOCAL / 'results' / cohort / 'builds.json')
        runs = load(LOCAL / 'results' / cohort / 'runs.json')
        assert len(builds) == 7 and all(row['exitCode'] == 0 for row in builds)
        assert len(runs) == 6 and all(row['exitCode'] == 0 for row in runs)
    for rel in ['results/papers/existing426-comparison/comparison.json',
                'results/papers/main-v2-existing426-comparison/comparison.json',
                'results/papers/final-existing426-comparison/comparison.json']:
        assert load(LOCAL / rel)['status'] == 'PASS'
    assert load(LOCAL / 'results/papers/final-existing426-comparison/comparison.json')['candidateSource'] == SELECTED
    runtime = load(LOCAL / 'results/papers/final-main-v3-runtime-protection.json')
    assert runtime['status'] == 'PASS_SELECTED_MAIN_SOURCE_ONLY_RRT_QUALIFICATION_REUSE' and runtime['mainCommit'] == SELECTED
    source = load(LOCAL / 'results/papers/final-v3-source-freeze.json')
    assert source['status'] == 'PASS_SELECTED_SOURCE_CAPSULE' and source['selectedCommit'] == SELECTED
    assert (STUDY / 'writes/comparison.json').exists(), 'Parent-owned final156 comparison not published'
    assert (STUDY / 'reviews/final-write-audit.json').exists(), 'Independent final156 audit not published'
    for rel in ['writes/comparison.json', 'reviews/final-write-audit.json']:
        assert load(STUDY / rel)['status'] == 'PASS', rel
    comparison = load(STUDY / 'writes/comparison.json')
    assert comparison['afterArtifact']['commit'] == SELECTED
    report = load(ROOT / 'research/benchmarks/minima/writes-2026-10-22.json')
    existing = load(STUDY / 'existing426/comparison.json')
    assert report['source'] == existing['candidateSource'] == SELECTED
    assert report['existingCases'] == existing['summary']
    audit = load(STUDY / 'reviews/final-write-audit.json')
    assert audit['after']['artifacts']['normal']['receipt']['commit'] == SELECTED
    for side, directory in [('before', LOCAL / 'results/baseline/writes-final-run'),
                            ('after', LOCAL / 'results/final-main-v3/writes-run')]:
        digest = sha(read(directory / 'result.json'))
        assert audit[side]['resultSha256'] == audit['comparison'][side + 'ResultSha256'] == digest


def add(tar, name, data):
    path = PurePosixPath(name)
    assert not path.is_absolute() and '..' not in path.parts and str(path) == name
    assert name not in {row['path'] for row in records}
    info = tarfile.TarInfo(name)
    info.size, info.mtime, info.mode = len(data), 0, 0o644
    tar.addfile(info, io.BytesIO(data))
    records.append({'path': name, 'bytes': len(data), 'sha256': sha(data)})


def include(tar, path, name):
    global trace_count, execution_count
    if not allowed(path) or not path.is_file():
        return
    if path.name == 'trace.json.gz':
        compressed = read(path)
        raw = gzip.decompress(compressed)
        trace = json.loads(raw)
        receipt = load(path.with_name('receipt.json'))
        assert (sha(compressed), sha(raw), len(compressed), len(raw)) == (
            receipt['gzipSha256'], receipt['rawSha256'], receipt['gzipBytes'], receipt['rawBytes'])
        modules = trace.pop('modules', None)
        payload = {'format': 'minima-derived-trace-v1', 'original': str(path),
                   'gzipSha256': sha(compressed), 'rawSha256': sha(raw),
                   'omittedModuleKeys': sorted(modules) if isinstance(modules, dict) else [], 'trace': trace}
        data = json.dumps(payload, separators=(',', ':'), ensure_ascii=False, allow_nan=False).encode()
        assert json.loads(data)['trace'] == trace
        add(tar, name.removesuffix('trace.json.gz') + 'trace-without-modules.json', data)
        trace_count += 1
        execution_count += len(trace.get('executions', []))
        omissions.append({'path': str(path), 'bytes': len(compressed), 'sha256': sha(compressed),
                          'reason': 'Only top-level modules omitted; every other parsed JSON value preserved, including attempt/discard/runtime-cost values'})
    elif path.name == 'pocket-ic' or path.name.endswith(OMIT_ENDS):
        data = read(path)
        omissions.append({'path': str(path), 'bytes': len(data), 'sha256': sha(data),
                          'reason': 'Pinned original retained in ignored playground; large runtime/raw/debug/source wrapper'})
    elif path.suffix in SUFFIXES or path.name.endswith(('.SHA256SUMS', '.metadata.json.gz', '-host-source-archive.json.gz')):
        add(tar, name, read(path))


def main():
    preflight()
    OUT.mkdir(exist_ok=False)
    archive = OUT / 'minima-writes-2026-10-22.tar.xz'
    with tarfile.open(archive, 'w:xz', preset=6) as tar:
        for cohort in COHORTS:
            base = LOCAL / 'results' / cohort
            for path in sorted(base.rglob('*')):
                include(tar, path, 'results/' + cohort + '/' + str(path.relative_to(base)))
        for group in GROUPS:
            for path in sorted((LOCAL / group).rglob('*')):
                include(tar, path, 'local/' + str(path.relative_to(LOCAL)))
        for name in TOP_RESULTS:
            path = LOCAL / 'results' / name
            assert path.exists(), path
            include(tar, path, 'local/results/' + name)
        # These study products contain only this round's derived comparisons/reviews.
        # Do not recurse through evidence/ or through old control trees.
        for group in ['tools', 'existing426', 'writes', 'reviews', 'intermediate']:
            for path in sorted((STUDY / group).rglob('*')):
                include(tar, path, 'study/' + str(path.relative_to(STUDY)))
        for name in ['screened-variants.json', 'reused-controls.json', 'README.md', 'render.py']:
            include(tar, STUDY / name, 'study/' + name)
        for suffix in ['.md', '.json']:
            path = ROOT / ('research/benchmarks/minima/writes-2026-10-22' + suffix)
            include(tar, path, 'report/' + path.name)
        for path in sorted((LOCAL / 'results').glob('final-v3*')):
            include(tar, path, 'local/results/' + path.name)
    # Recheck input identity after reading, then verify the stored byte stream independently.
    for filename, signature in input_stats.items():
        value = Path(filename).stat()
        assert (value.st_size, value.st_mtime_ns) == signature, filename
    expected = {row['path']: row for row in records}
    seen = set()
    with tarfile.open(archive, 'r:xz') as tar:
        for member in tar:
            assert member.isfile() and member.name in expected and member.name not in seen
            data = tar.extractfile(member).read()
            row = expected[member.name]
            assert len(data) == row['bytes'] and sha(data) == row['sha256']
            seen.add(member.name)
    assert seen == set(expected)
    (OUT / 'members.json').write_text(json.dumps(records, indent=2) + '\n')
    (OUT / 'omissions.json').write_text(json.dumps(omissions, indent=2) + '\n')
    receipt = {'status': 'PASS_STORED_MEMBER_HASHES', 'archive': archive.name,
               'bytes': archive.stat().st_size, 'sha256': sha(archive.read_bytes()), 'members': len(records),
               'derivedTraces': trace_count, 'executionRecords': execution_count,
               'scope': 'Fresh write baseline156, selected Main-v3 156+426, intermediate Main-v2 156+426, initial C426/failed131, prior retry144 and initial failed native/build/capture history. Only top-level trace modules omitted. All other parsed trace values preserved. Large raw/debug/source wrappers and server binaries remain at pinned ignored paths. Old426 controls are referenced by exact hashes without repackaging. This verifies stored bytes, not full raw-auditor/source/environment reconstruction.'}
    (OUT / 'verification.json').write_text(json.dumps(receipt, indent=2) + '\n')
    (OUT / 'SHA256SUMS').write_text(''.join(sha(path.read_bytes()) + '  ' + path.name + '\n'
                                           for path in sorted(OUT.iterdir()) if path.is_file() and path.name != 'SHA256SUMS'))
    print(json.dumps(receipt))


if __name__ == '__main__':
    main()
