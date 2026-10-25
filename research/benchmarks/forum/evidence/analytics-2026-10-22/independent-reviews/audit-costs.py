#!/usr/bin/env python3
"""Read-only independent cost/coverage audit of one saved forum run."""
import gzip
import hashlib
import json
from pathlib import Path
import argparse
import tarfile
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('results', type=Path, help='Fixture results.json or results.json.gz')
parser.add_argument('traces', type=Path, help='raw-traces.tar.gz or original fixture directory')
parser.add_argument('--out', type=Path, help='Write a new receipt; default prints to stdout')
args = parser.parse_args()
archive = tarfile.open(args.traces, 'r:gz') if args.traces.is_file() else None

def stored(path):
    if archive is not None:
        matches = [member for member in archive.getmembers() if member.name == path]
        assert len(matches) == 1 and matches[0].isfile(), path
        with archive.extractfile(matches[0]) as source:
            return source.read()
    return (args.traces / path).read_bytes()
PIN = '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'

def sha(data):
    return hashlib.sha256(data).hexdigest()

def ranges(pairs):
    return sum(int(end) - int(start) for start, end in pairs)

saved_bytes = args.results.read_bytes()
record = gzip.decompress(saved_bytes) if saved_bytes.startswith(b'\x1f\x8b') else saved_bytes
saved = json.loads(record)
terminal = saved['status']
assert terminal == 'PASS'
rows = saved['rows']
assert rows and len({r['label'] for r in rows}) == len(rows)
artifact = saved['artifact']['wasmSha256']
receipts, summary = [], []
all_calls = all_instructions = all_fees = 0
counts = {'query': 0, 'replicated': 0, 'inspection': 0}

for row in rows:
    assert re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]*', row['label'])
    trace_directory = f"traces/{row['label']}"
    compressed = stored(trace_directory + '/trace.json.gz')
    raw = gzip.decompress(compressed)
    trace = json.loads(raw)
    receipt_name = trace_directory + '/receipt.json'
    receipt_bytes = stored(receipt_name)
    receipt = json.loads(receipt_bytes)
    assert receipt['rawSha256'] == sha(raw) and receipt['gzipSha256'] == sha(compressed)
    assert trace['server_binary_hash'] == PIN and trace['format_version'] == 2
    assert not trace['truncated'] and int(trace['dropped_executions']) == 0
    assert int(trace['dropped_instructions']) == 0 and not trace['dropped_instructions_incomplete']
    assert receipt['summary']['instructionTotalsComplete'] and receipt['summary']['memoryDetailsComplete']
    raw_rows = trace['executions']
    assert len(raw_rows) == row['calls'] == sum(row['callsPerSample'])
    assert row['samples'] == len(row['callsPerSample'])
    if not row.get('profiles'):
        assert row['samples'] >= 16
    cursor, samples = 0, []
    group = {name: {'calls': 0, 'instructions': 0, 'fees': 0, 'accessed': 0,
                    'dirty': 0, 'dirty_tracked': True} for name in counts}
    for count in row['callsPerSample']:
        part = raw_rows[cursor:cursor + count]
        cursor += count
        instructions = fees = accessed = dirty = 0
        tracked = True
        for execution in part:
            api = execution['api_type'].lower()
            category = 'inspection' if 'inspect' in api else 'query' if ('non replicated' in api or api.startswith('composite ')) else 'replicated'
            assert category != 'inspection'
            assert execution['attempt']['status'] == 'completed'
            assert execution['attempt']['instructions_available'] and execution['attempt']['memory_details_available']
            assert not execution['detail_truncated']
            assert execution['disposition']['state'] == ('not_applicable' if category == 'query' else 'committed')
            assert execution['module_hash'] == artifact
            assert execution['module_hash_kind'] == 'installed_uncompressed_sha256'
            n, f = int(execution['instructions']), int(execution['page_access_instructions'])
            a, d = ranges(execution['accessed_pages']), ranges(execution['dirty_pages'])
            covered = execution['dirty_pages_tracked'] is True
            instructions += n; fees += f; accessed += a; dirty += d; tracked &= covered
            g = group[category]
            g['calls'] += 1; g['instructions'] += n; g['fees'] += f
            g['accessed'] += a; g['dirty'] += d; g['dirty_tracked'] &= covered
        samples.append({'instructions': instructions, 'fees': fees, 'accessed': accessed,
                        'dirty': dirty if tracked else None})
    assert cursor == len(raw_rows)
    for key, field in [('instructions', 'instructions'), ('fees', 'heapPageFees'), ('accessed', 'heapAccessRegions')]:
        values = [s[key] for s in samples]
        observed = row[field]
        assert int(observed['total']) == sum(values)
        assert int(observed['min']) == min(values) and int(observed['max']) == max(values)
        assert observed['samples'] == len(values)
    tracked = all(s['dirty'] is not None for s in samples)
    assert row['dirtyPageTrackingComplete'] is tracked
    if not tracked:
        assert row['heapDirtyRegions'] is None
    else:
        assert int(row['heapDirtyRegions']['total']) == sum(s['dirty'] for s in samples)
    assert row['stablePageFees'] is None
    for name, totals in group.items():
        declared = row['groups'][name]
        assert declared['executions'] == totals['calls']
        assert int(declared['instructions']) == totals['instructions']
        assert int(declared['pageAccessInstructions']) == totals['fees']
        assert int(declared['accessedPages']) == totals['accessed']
        if totals['dirty_tracked']:
            assert int(declared['dirtyPages']) == totals['dirty']
        else:
            assert declared['dirtyPages'] is None
        counts[name] += totals['calls']
    before = json.loads(stored(trace_directory + '/cycles-before.json'))['cycles']
    after = json.loads(stored(trace_directory + '/cycles-after.json'))['cycles']
    assert int(row['cycleDebit']) == before - after == int(receipt['cycleDebit'])
    all_calls += len(raw_rows)
    all_instructions += sum(s['instructions'] for s in samples)
    all_fees += sum(s['fees'] for s in samples)
    summary.append({'label': row['label'], 'samples': row['samples'], 'calls': row['calls'],
                    'queryCalls': group['query']['calls'], 'replicatedCalls': group['replicated']['calls'],
                    'dirtyTrackingComplete': tracked, 'instructions': sum(s['instructions'] for s in samples),
                    'pageFees': sum(s['fees'] for s in samples), 'traceSha256': sha(raw)})
    receipts.append({'path': receipt_name, 'sha256': sha(receipt_bytes)})

result = {'status': 'PASS_SAVED_ROWS', 'terminalRunStatus': terminal,
          'results': str(args.results), 'traces': str(args.traces), 'recordSha256': sha(saved_bytes), 'rawRecordSha256': sha(record),
          'wasmSha256': artifact, 'serverSha256': PIN,
          'scenarioRows': len(rows), 'calls': all_calls, 'categories': counts,
          'summedScenarioInstructions': all_instructions, 'summedScenarioPageFees': all_fees,
          'rows': summary, 'receipts': receipts,
          'scope': 'Independent reconciliation of saved explicit scenario calls, per-interaction denominators, exact instruction/page/cycle totals, query disposition and unavailable dirty tracking. Summed scenario totals are an audit checksum, not a pooled workload score. Seed/lifecycle rows and source-build receipts are outside this script.'}
encoded = json.dumps(result, indent=2) + '\n'
if args.out:
    with args.out.open('x') as output:
        output.write(encoded)
if archive is not None:
    archive.close()
print(encoded, end='')
