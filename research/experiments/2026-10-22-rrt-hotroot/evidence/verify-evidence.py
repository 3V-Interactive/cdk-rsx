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
VERIFIED_PREFIX = {}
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
    starts = []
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
            if current['cell'] == 0 and row['function'] == 'canister_update start':
                starts.append({key: row[key] for key in ['sequence_number', 'instructions', 'page_access_instructions', 'accessed_pages', 'dirty_pages']})
            sequence = int(row['sequence_number'])
            assert sequence not in seen
            seen.add(sequence)
            assert row['module_hash'] == manifest['wasmSha256']
            assert row['module_hash_kind'] == 'installed_uncompressed_sha256'
            assert row.get('detail_truncated') is not True
            assert row['attempt']['status'] == 'completed'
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
            replicated = 'query' not in api and 'inspect' not in api and not api.startswith('composite ')
            if replicated:
                assert row['dirty_pages_tracked'] is True
            else:
                assert row['dirty_pages_tracked'] in (None, False)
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
    VERIFIED_PREFIX[name] = sorted(starts, key=lambda row: int(row['sequence_number']))[:64]
    return manifest


def main():
    for line in (ROOT / 'SHA256SUMS').read_text().splitlines():
        expected, name = line.split('  ', 1)
        assert '/' not in name and name != 'SHA256SUMS'
        assert sha((ROOT / name).read_bytes()) == expected, name
    names = ['original', 'scheduler', 'combined']
    if (ROOT / 'main-heavy16-audit.json').exists():
        names.append('main')
    manifests = {name: verify(name) for name in names}
    boundary = read('source-boundary.json')
    for row in boundary['productFiles']:
        record = next(x for x in manifests['combined']['sources'] if x['path'].endswith('/' + row['path']))
        assert record['sha256'] == row['sha256']
        if 'main' in manifests:
            main_record = next(x for x in manifests['main']['sources'] if x['path'].endswith('/' + row['path']))
            assert main_record['sha256'] == row['sha256']
    results = read('qualification-results.json')
    assert sha((ROOT / 'hotroot-only.patch').read_bytes()) == results['hotroot_patch_sha256']
    audits = {name: read(name + '-heavy16-audit.json') for name in manifests}
    combined = audits['combined']
    for name, audit in audits.items():
        assert audit['exact_work'] == combined['exact_work']
        assert audit['workflow_latency_millis'] == combined['workflow_latency_millis']
        assert manifests[name]['server']['sha256'] == manifests['combined']['server']['sha256']
    for name, values in results['combined_change_from'].items():
        before, after = audits[name]['complete']['replicated'], combined['complete']['replicated']
        for key in before:
            assert values[key] == after[key] - before[key]
    before, after = audits['scheduler']['complete']['replicated'], combined['complete']['replicated']
    if 'main' in audits:
        for name, values in results['main_change_from'].items():
            before_main, after_main = audits[name]['complete']['replicated'], audits['main']['complete']['replicated']
            for key in before_main:
                assert values[key] == after_main[key] - before_main[key]
        assert all(read('main-lifecycle.json')['checks'].values())
        assert read('main-heavy-process-receipt.json')['source_unchanged'] is True
        assert manifests['main']['commit'] == results['main_source_commit']
    assert after['instructions'] - before['instructions'] == after['pageAccessInstructions'] - before['pageAccessInstructions']
    small = json.loads(gzip.decompress((ROOT / 'all-small-comparisons.json.gz').read_bytes()))
    for value in small.values():
        assert value['exactWork'] == small['baseline']['exactWork']
        assert value['latencyMillis'] == small['baseline']['latencyMillis']
        assert value['rounds'] == small['baseline']['rounds']
    assert small['minima-hotroot']['complete']['replicated']['instructions'] > small['hotroot-control']['complete']['replicated']['instructions']
    for name in ('combined-lifecycle.json', 'hotroot-lifecycle.json', 'minima-hotroot-lifecycle.json'):
        assert all(read(name)['checks'].values())
    assert read('minima-storage-lifecycle.json')['status'] == 'PASS'
    assert len(read('minima-storage-lifecycle.json')['checks']) == 4
    for name, row in results['rejected_patches'].items():
        assert sha((ROOT / name).read_bytes()) == row['sha256']
    assert read('heavy-process-receipt.json')['source_unchanged'] is True
    for name, prefix in read('initial-ingress-prefix.json').items():
        assert prefix['rows'] == VERIFIED_PREFIX[name] and len(prefix['rows']) == 64
        assert prefix['source_ledger_sha256'] == sha((ROOT / (name + '-execution-costs.jsonl.gz')).read_bytes())
        assert prefix['mean_instructions'] == sum(int(row['instructions']) for row in prefix['rows']) / 64
        assert prefix['mean_page_fees'] == sum(int(row['page_access_instructions']) for row in prefix['rows']) / 64
    print('All portable hashes, costs, source boundaries and saved exact-work/lifecycle receipts pass.')



if __name__ == '__main__':
    main()
