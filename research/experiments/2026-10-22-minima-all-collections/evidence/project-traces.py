#!/usr/bin/env python3
"""Project saved traces without top-level module maps; never executes IC work."""
from concurrent.futures import ProcessPoolExecutor, as_completed
from pathlib import Path
import collections
import gzip
import hashlib
import json
import sys


def sha(data):
    return hashlib.sha256(data).hexdigest()


def project(arguments):
    source_name, source_root, destination_root = arguments
    source = Path(source_name)
    before = source.stat()
    compressed = source.read_bytes()
    raw = gzip.decompress(compressed)
    raw_sha = sha(raw)
    trace = json.loads(raw)
    raw_bytes = len(raw)
    del raw
    receipt_path = source.with_name('receipt.json')
    receipt_pin = None
    if receipt_path.exists():
        receipt_bytes = receipt_path.read_bytes()
        receipt = json.loads(receipt_bytes)
        assert receipt['gzipSha256'] == sha(compressed), str(source)
        assert receipt['rawSha256'] == raw_sha, str(source)
        assert receipt['gzipBytes'] == len(compressed) and receipt['rawBytes'] == raw_bytes
        receipt_pin = {'path': str(receipt_path), 'sha256': sha(receipt_bytes)}
    modules = trace.pop('modules', None)
    module_keys = sorted(modules) if isinstance(modules, dict) else []
    del modules
    relative = source.relative_to(source_root)
    destination = Path(destination_root) / relative.with_name('trace-without-modules.json')
    destination.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        'format': 'minima-trace-without-module-maps-v1',
        'scope': 'Derived data, not an original raw trace. Only top-level modules is removed; every other JSON value is preserved. Module instrumentation/origin maps and matching external artifacts are required for origin attribution and unchanged raw-auditor rechecks.',
        'original': {'path': str(source), 'gzipSha256': sha(compressed), 'rawSha256': raw_sha,
                     'gzipBytes': len(compressed), 'rawBytes': raw_bytes, 'receipt': receipt_pin},
        'omittedModuleKeys': module_keys,
        'trace': trace,
    }
    data = json.dumps(payload, separators=(',', ':'), ensure_ascii=False, allow_nan=False).encode() + b'\n'
    restored = json.loads(data)
    assert restored['trace'] == trace, str(source)
    assert 'modules' not in restored['trace']
    with destination.open('xb') as stream:
        stream.write(data)
    after = source.stat()
    assert (before.st_size, before.st_mtime_ns) == (after.st_size, after.st_mtime_ns), str(source)
    dispositions = collections.Counter(row.get('disposition', {}).get('state', 'unavailable')
                                       for row in trace.get('executions', []))
    return {'original': payload['original'], 'relativeProjectionPath': str(destination.relative_to(destination_root)),
            'bytes': len(data), 'sha256': sha(data), 'executionRecords': len(trace.get('executions', [])),
            'dispositions': dict(dispositions), 'omittedModuleKeys': module_keys,
            'allOtherJsonValuesRoundTripEqual': True}


def main(source_root, destination_root):
    source_root = Path(source_root).resolve()
    destination_root = Path(destination_root).resolve()
    assert not destination_root.exists()
    destination_root.mkdir(parents=True)
    sources = sorted(source_root.glob('**/trace.json.gz'))
    records = []
    with ProcessPoolExecutor(max_workers=3) as executor:
        futures = [executor.submit(project, (str(path), str(source_root), str(destination_root))) for path in sources]
        for future in as_completed(futures):
            records.append(future.result())
            if len(records) % 100 == 0:
                print(json.dumps({'projected': len(records), 'total': len(sources)}), flush=True)
    records.sort(key=lambda row: row['original']['path'])
    index = {'status': 'PASS_DERIVED_NON_MODULE_VALUES_PRESERVED', 'sourceRoot': str(source_root),
             'traceFiles': len(records), 'executionRecords': sum(x['executionRecords'] for x in records),
             'projectionBytes': sum(x['bytes'] for x in records),
             'scope': 'Includes intermediates and failed attempts; execution records are not a combined benchmark total. Each projection pins its original gzip/raw SHA and preserves all JSON values except top-level module instrumentation/origin maps. Omitted originals are needed to independently repeat the derivation check; this is not full raw/source/origin replay.',
             'projectorSha256': sha(Path(__file__).read_bytes()), 'records': records}
    with (destination_root / 'index.json').open('x') as stream:
        stream.write(json.dumps(index, indent=2) + '\n')
    print(json.dumps({key: index[key] for key in ['status', 'traceFiles', 'executionRecords', 'projectionBytes']}, indent=2), flush=True)


if __name__ == '__main__':
    main(*sys.argv[1:])
