"""Verify portable file hashes and reconcile every recorded execution cost.

Uses only Python's standard library. This checks the portable cost evidence;
binary, source-capsule, business-work and certificate re-audits need the larger
original artifacts described in README.md.
"""
import gzip
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
FIELDS = ('executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors')


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(name):
    return json.loads((ROOT / name).read_text())


def blank():
    return dict.fromkeys(FIELDS, 0)


def add(target, values):
    for field in FIELDS:
        target[field] += values[field]


def ranges_count(ranges, limit):
    previous = -1
    count = 0
    for start, end in ranges:
        start, end = int(start), int(end)
        assert 0 <= start < end <= limit and start >= previous
        count += end - start
        previous = end
    return count


def verify(name):
    audit = read(name + '-heavy16-audit.json')
    manifest = json.loads(gzip.decompress((ROOT / (name + '-canonical-manifest.json.gz')).read_bytes()))
    assert audit['status'] == 'PASS' and manifest['sourceUnchangedDuringBuild'] is True
    assert manifest['format'] == 'rrt-typed-root-artifacts-v1' and manifest['features'] == []
    assert manifest['wasmSha256'] == audit['artifact_sha256']
    totals = {phase: {bucket: blank() for bucket in ('replicated', 'discarded')}
              for phase in ('primary', 'complete')}
    functions, seen = {}, set()
    current, counts, rows = None, None, 0

    def end_shard():
        if current is not None:
            assert rows == current['rows']
            for bucket in ('replicated', 'discarded'):
                assert counts[bucket] == current[bucket]

    with gzip.open(ROOT / (name + '-execution-costs.jsonl.gz'), 'rt') as stream:
        header = json.loads(next(stream))
        assert header['format'] == 'rrt-execution-cost-ledger-v1'
        assert header['artifact_sha256'] == manifest['wasmSha256']
        assert header['server'] == manifest['server']
        assert header['audit_sha256'] == sha((ROOT / (name + '-heavy16-audit.json')).read_bytes())
        for line in stream:
            record = json.loads(line)
            if record['kind'] == 'shard':
                end_shard()
                current, rows = record, 0
                counts = {bucket: blank() for bucket in ('replicated', 'discarded')}
                continue
            assert record['kind'] == 'execution' and current is not None
            row = record['row']
            sequence = int(row['sequence_number'])
            assert sequence not in seen
            seen.add(sequence)
            assert row['module_hash'] == manifest['wasmSha256']
            assert row['module_hash_kind'] == 'installed_uncompressed_sha256'
            assert row.get('detail_truncated') is not True
            assert row.get('attempt', {}).get('instructions_available') is not False
            assert row.get('attempt', {}).get('memory_details_available') is not False
            limit = int(row['wasm_memory_size'])
            access = ranges_count(row['accessed_pages'], limit)
            dirty = ranges_count(row['dirty_pages'], limit)
            for start, end in row['dirty_pages']:
                assert any(int(a) <= int(start) and int(end) <= int(b) for a, b in row['accessed_pages'])
            instructions, fees = int(row['instructions']), int(row['page_access_instructions'])
            assert fees == 80_000 * (access + dirty) and fees <= instructions
            api = row['api_type'].lower()
            replicated = (row['dirty_pages_tracked'] and 'query' not in api
                          and 'inspect' not in api and not api.startswith('composite '))
            bucket = 'replicated' if replicated else 'discarded'
            values = dict(zip(FIELDS, (1, instructions, fees, access, dirty, int(row['outcome'] == 'error'))))
            add(counts[bucket], values)
            add(totals['complete'][bucket], values)
            if current['primary']:
                add(totals['primary'][bucket], values)
            if replicated:
                add(functions.setdefault(row['function'], blank()), values)
            rows += 1
    end_shard()
    assert len(seen) == audit['checked_trace_rows']
    assert totals['primary'] == audit['primary']
    assert totals['complete'] == audit['complete']
    assert functions == audit['functions']
    tail = {field: totals['complete']['replicated'][field] - totals['primary']['replicated'][field]
            for field in FIELDS}
    assert tail == audit['tail']
    print(name, len(seen), 'rows;', totals['complete']['replicated']['instructions'], 'replicated instructions; PASS')
    return manifest


def main():
    for line in (ROOT / 'SHA256SUMS').read_text().splitlines():
        expected, name = line.split('  ', 1)
        assert '/' not in name and name != 'SHA256SUMS'
        assert sha((ROOT / name).read_bytes()) == expected, name
    control = verify('control')
    candidate = verify('candidate')
    boundary = read('source-boundary.json')
    scheduler = next(row for row in candidate['sources'] if row['path'].endswith('/cdk-rsx-reactor/src/scheduler.rs'))
    assert scheduler['sha256'] == boundary['rust_sha256']
    assert sha((ROOT / 'qualified-implementation.patch').read_bytes()) == boundary['qualified_patch_sha256']
    assert read('control-heavy16-audit.json')['exact_work'] == read('candidate-heavy16-audit.json')['exact_work']
    assert control['server']['sha256'] == candidate['server']['sha256']
    print('All portable file hashes, per-shard totals, phase/function totals and source boundaries pass.')


if __name__ == '__main__':
    main()
