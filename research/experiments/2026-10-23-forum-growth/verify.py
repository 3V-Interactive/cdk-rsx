#!/usr/bin/env python3
"""Verify portable cost/page/reply/source evidence, without the build workspace."""
import collections
import csv
import gzip
import hashlib
import json
from functools import lru_cache
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
if (HERE / 'publication/experiment').is_dir():
    HERE = HERE / 'publication/experiment'


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


@lru_cache(maxsize=None)
def load(path):
    path = HERE / path
    raw = path.read_bytes()
    return json.loads(gzip.decompress(raw) if path.suffix == '.gz' else raw)


inventory = load('FILES.json')
for item in inventory:
    path = HERE / item['path']
    raw = path.read_bytes()
    assert len(raw) == item['bytes'] and sha(raw) == item['sha256'], item['path']
index = load('INDEX.json')
assert index['format'] == 'forum-growth-compact-evidence-v1'
for original, item in index['files'].items():
    raw = (HERE / item['stored']).read_bytes()
    if item['encoding'] == 'gzip':
        raw = gzip.decompress(raw)
    assert len(raw) == item['bytes'] and sha(raw) == item['sha256'], original


def original(path):
    return load(index['files'][path]['stored'])


def count_ranges(ranges):
    count = 0
    last = -1
    for start, end in ranges:
        start, end = int(start), int(end)
        assert start >= last and end > start
        count += end - start
        last = end
    return count


ledgers = {}
execution_count = 0
with gzip.open(HERE / 'execution-ledgers.jsonl.gz', 'rt') as stream:
    for line in stream:
        record = json.loads(line)
        identity, trace = record['original'], record['projection']
        assert identity['path'] not in ledgers
        assert trace['format_version'] == 2 and int(trace['wasm_page_size']) == 65536
        assert trace['truncated'] is False and trace['dropped_instructions_incomplete'] is False
        assert int(trace['dropped_executions']) == int(trace['dropped_instructions']) == 0
        assert trace['server_binary_hash'] == '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'
        rules = load('charge-rules/' + trace['chargeRulesSha256'] + '.json.gz')
        compact = (json.dumps(rules, sort_keys=True, separators=(',', ':')) + '\n').encode()
        assert sha(compact) == trace['chargeRulesSha256']
        totals = collections.Counter()
        functions = collections.defaultdict(collections.Counter)
        states = collections.Counter()
        previous = -1
        for row in trace['executions']:
            assert int(row['sequence_number']) > previous
            previous = int(row['sequence_number'])
            assert row['detail_truncated'] is False
            attempt = row['attempt']
            assert attempt['instructions_available'] and attempt['memory_details_available']
            assert attempt['slice_details_truncated'] is False
            assert 'instruction_profile' not in row
            access, dirty = count_ranges(row['accessed_pages']), count_ranges(row['dirty_pages'])
            fees, instructions = int(row['page_access_instructions']), int(row['instructions'])
            assert fees == 80000 * (access + dirty), identity['path']
            assert instructions >= fees
            states[row['disposition']['state']] += 1
            api = row['api_type'].lower()
            if 'inspect' not in api:
                for target in [totals, functions[row['function']]]:
                    target.update(calls=1, instructions=instructions, fees=fees, access=access, dirty=dirty)
            execution_count += 1
        ledgers[identity['path']] = {'identity': identity, 'totals': totals, 'functions': dict(functions), 'states': states}
assert len(ledgers) == index['ledger']['traces']
assert execution_count == index['ledger']['executions']


def stats(value, total):
    assert int(value['total']) == total
    exact = Fraction(total, int(value['samples']))
    if isinstance(value['mean'], str):
        # Host summaries print at most six fractional digits. The integer
        # total/sample denominator remains the exact quantity qualified here.
        assert abs(Fraction(value['mean']) - exact) < Fraction(1, 1000000)
    else:
        assert abs(float(exact) - value['mean']) < max(1e-7, abs(float(exact)) * 1e-14)
    assert Fraction(str(value['min'])) <= exact <= Fraction(str(value['max']))


forum_count = 0
for name, source in index['results'].items():
    result = load(source['stored'])
    assert result['status'] == 'PASS'
    assert result['artifact']['sourceUnchangedDuringBuild'] if 'sourceUnchangedDuringBuild' in result['artifact'] else True
    for row in result['rows']:
        if row.get('profiles'):
            # Exact costs/flags remain in the original result. Full profile
            # dictionaries are an explicit omission, not a primary qualification.
            continue
        ledger = ledgers[row['tracePath']]
        totals = ledger['totals']
        assert totals['calls'] == row.get('calls', row['samples'])
        stats(row['instructions'], totals['instructions'])
        stats(row.get('heapPageFees', row.get('pageFees')), totals['fees'])
        if 'heapAccessRegions' in row:
            stats(row['heapAccessRegions'], totals['access'])
        if row.get('heapDirtyRegions'):
            stats(row['heapDirtyRegions'], totals['dirty'])
        if 'functions' in row:
            assert row['functions'].keys() == ledger['functions'].keys()
            for function, values in row['functions'].items():
                actual = ledger['functions'][function]
                assert values['calls'] == actual['calls']
                stats(values['instructions'], actual['instructions'])
                stats(values['pageFees'], actual['fees'])
        forum_count += 1
    for stage in result['lifecycle']:
        assert stage['status'] == 'PASS'
        if 'tracePath' in stage and ('trap' in stage['name'] or 'rollback' in stage['name']):
            assert ledgers[stage['tracePath']]['states']['discarded'] >= 1
    if name in {'baseline-small', 'selected-small', 'baseline-large', 'selected-large'}:
        for setup in ['population', 'growthSetup']:
            totals = collections.Counter()
            for chunk in result[setup].get('chunks', result[setup].get('measuredChunks', [])):
                totals.update(ledgers[chunk['tracePath']]['totals'])
            assert totals['instructions'] == int(result[setup]['instructions'])
            assert totals['fees'] == int(result[setup]['pageFees'])
    if name.startswith('selected-'):
        before = load(index['results'][name.replace('selected-', 'baseline-')]['stored'])
        for key in ['fixture', 'samples', 'config', 'host', 'populationVerification', 'accuracy', 'discoveryAccuracy',
                    'usefulAccuracy', 'growthAccuracy', 'finalAccuracy', 'finalGrowthAccuracy', 'longResolution']:
            assert result[key] == before[key], (name, key)
        for left, right in zip(before['rows'], result['rows']):
            for key in ['label', 'samples', 'calls', 'callsPerSample', 'replies', 'replyDigest']:
                assert left[key] == right[key], (name, left['label'], key)
    if name == 'report-selected':
        before = load(index['results']['report-baseline']['stored'])
        for key in ['count', 'boundaries', 'config', 'host', 'accuracy']:
            assert result[key] == before[key]
        for left, right in zip(before['rows'], result['rows']):
            for key in ['label', 'samples', 'inputs', 'replies', 'replyDigest']:
                assert left[key] == right[key]

audit = load('minima/independent-audit.json.gz')
outcomes = collections.Counter()
for row in audit['rows']:
    for side in ['Before', 'After']:
        reference = row['raw' + side]
        ledger = ledgers[reference['path']]
        assert reference['sha256'] == ledger['identity']['sha256']
        assert int(reference['executions']) == ledger['totals']['calls']
        assert int(reference['instructions']) == ledger['totals']['instructions']
        assert int(reference['heapFees']) == ledger['totals']['fees']
        mean = Fraction(int(reference['instructions']), int(reference['executions']))
        assert mean == Fraction(row[side.lower()])
    difference = Fraction(row['after']) - Fraction(row['before'])
    assert difference == Fraction(row['delta'])
    outcome = 'cheaper' if difference < 0 else 'costlier' if difference > 0 else 'tie'
    assert row['outcome'] == outcome
    assert row['heapBefore'] == row['heapAfter']
    outcomes[outcome] += 1
assert len(audit['rows']) == 596 and outcomes == {'tie': 592, 'cheaper': 4}
reply_rows = 0
def business(value):
    if isinstance(value, list):
        return [business(item) for item in value]
    if isinstance(value, dict):
        return {key: business(item) for key, item in value.items() if key not in {'body_instructions', 'bodyCounter0', 'reserved_blocks', 'sample'}}
    return value

for suite in audit['suites']:
    before, after = original(suite['beforePath']), original(suite['afterPath'])
    assert len(before['rows']) == len(after['rows']) == suite['expectedRows']
    for left, right in zip(before['rows'], after['rows']):
        assert left['label'] == right['label']
        if 'replies' in left:
            assert business(left['replies']) == business(right['replies']), (suite['suite'], left['label'])
            assert [item.get('reserved_blocks') for item in left['replies']] == [item.get('reserved_blocks') for item in right['replies']]
            reply_rows += 1
        for key in ['starts', 'keys', 'count', 'iterations', 'lookups', 'operationsPerCall', 'models', 'oracle', 'oracles', 'work', 'reservedBlocks']:
            if key in left:
                assert business(left[key]) == business(right[key]), (suite['suite'], left['label'], key)
assert reply_rows == 595

local = load('local-source.json.gz')
for source in local:
    raw = source['text'].encode()
    assert len(raw) == source['bytes'] and sha(raw) == source['sha256']
local_by_commit = collections.defaultdict(dict)
for source in local:
    local_by_commit[source['commit']][source['path']] = source
manifest_sources = 0
selected_manifest = None
for item in index['manifests']:
    manifest = load(item['stored'])
    assert manifest['sourceUnchangedDuringBuild'] is True
    assert manifest['wasmSha256'] == item['wasmSha256']
    output = next(row for row in manifest['outputs'] if row['path'].endswith('.wasm') and not row['path'].endswith('.raw.wasm'))
    assert output['sha256'] == manifest['wasmSha256']
    manifest_sources += len(manifest['sources'])
    if manifest['commit'] == 'bf45d776f9b3b8949b8db31f2d17c40b8f5fea49':
        selected_manifest = manifest
    source_rows = local_by_commit.get(manifest['commit'], {})
    for source in manifest['sources']:
        for name, retained in source_rows.items():
            if source['path'].endswith('/' + name):
                assert source['sha256'] == retained['sha256'] and source['bytes'] == retained['bytes']

committed = load('receipts/selected-main-committed-source-identity.json.gz')
assert committed['status'] == 'PASS' and committed['matchedCommittedSourceInputs'] == 504
assert committed['mainCodeCommit'] == 'eedd3e27172d3f93665fd1bd403f08e218da9760'
assert committed['measuredAppCommit'] == selected_manifest['commit']
assert committed['preparedWasmSha256'] == selected_manifest['wasmSha256']
manifest_map = {item['path'].split('/forum-growth-20261023/app/', 1)[1]: item for item in selected_manifest['sources']}
assert len(manifest_map) == len(committed['sources']) == 504
for item in committed['sources']:
    match = manifest_map[item['path']]
    assert item['sha256'] == match['sha256'] and item['bytes'] == match['bytes']

# Published tabular fractions must equal the exact result means.
table_rows = list(csv.DictReader((HERE / 'forum.csv').open()))
for row in table_rows:
    fixture, label = row['fixture'], row['scenario']
    before = load(index['results']['baseline-' + fixture]['stored'])
    after = load(index['results']['selected-' + fixture]['stored'])
    left = next(value for value in before['rows'] if value['label'] == label)
    right = next(value for value in after['rows'] if value['label'] == label)
    assert Fraction(row['beforeInstructions']) == Fraction(left['instructions']['mean'])
    assert Fraction(row['afterInstructions']) == Fraction(right['instructions']['mean'])
    assert Fraction(row['instructionDelta']) == Fraction(row['afterInstructions']) - Fraction(row['beforeInstructions'])
    assert Fraction(row['beforeHeapFees']) == Fraction(left['heapPageFees']['mean'])
    assert Fraction(row['afterHeapFees']) == Fraction(right['heapPageFees']['mean'])

print(json.dumps({'status': 'PASS', 'packetStatus': index['status'], 'files': len(inventory),
                  'ledgerTraces': len(ledgers), 'ledgerExecutions': execution_count,
                  'forumPrimaryRowsIncludingRejectedVariants': forum_count,
                  'minimaCases': 596, 'minimaBusinessReplyRowsEqual': reply_rows,
                  'minimaOutcomes': outcomes, 'canonicalManifestInputRows': manifest_sources,
                  'localSourceSnapshots': len(local), 'publishedForumRows': len(table_rows)}, indent=2))
