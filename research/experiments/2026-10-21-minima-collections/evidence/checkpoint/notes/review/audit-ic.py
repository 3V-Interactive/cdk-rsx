#!/usr/bin/env python3
"""Independent, read-only audit of a completed Minima IC packet.

All series receipts are checked. Full trace decompression is restricted to the
sixteen bounded profiles and their adjacent one-execution companions.
"""
import datetime
from fractions import Fraction
import gzip
import hashlib
import json
from pathlib import Path
import re
import sys

ROOT = Path('/srv/shared/code/icrustmem')
RESULTS = ROOT / 'playground/minima-collections-20261021/results'
PACKET = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else RESULTS / 'ic-v1'
OUT = RESULTS / 'review'
POP = 100_000
MASK = (1 << 64) - 1
XOR = 0xd6e8feb86659fd93
BINARY = '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'
STARTS = [((i + 1) * 7919 + 17) % POP for i in range(32)]
KINDS = ['fixed-vec', 'slot-arena', 'bitmap', 'frozen-hash', 'frozen-sorted',
         'hylix-map', 'hylix-vec', 'hylix-set', 'nyxus-map', 'prefix-sums', 'frozen-hash-set']


def load(path):
    assert path.name != 'game_of_compute_and_memory.md'
    return json.loads(path.read_text())


def digest(data):
    return hashlib.sha256(data).hexdigest()


def value(index):
    return (((index << 17) | (index >> 47)) & MASK) ^ XOR


def prefix(end):
    cycles, tail = divmod(end, 17)
    return cycles * 153 + tail * (tail + 1) // 2


def model(row, start):
    """Return independently derived reply checksum/found/misses."""
    method = row['method']
    count = row['count']
    if method == 'hll_observe':
        return (None if row['newItems'] else 0), count, 0
    if method == 'modify':
        return value(start) ^ 0x0123456789abcdef, 1, 0
    if method == 'scan':
        end = min(start % POP + count, POP)
        return sum(value(i) for i in range(start % POP, end)) & MASK, end - start % POP, 0
    checksum = found = missed = 0
    pattern = row.get('pattern', 2)
    for i in range(count):
        index = start % POP if pattern == 0 else (start + i * (1 if pattern == 1 else 104729)) % POP
        absent = ((start + i * 37) % 100 < row['missPercent']) if method == 'bloom_lookup' else pattern == 3
        if absent:
            missed += 1
            continue
        kind = row.get('kind')
        item = prefix(min(index + 4096, POP)) - prefix(index) if kind == 9 else 1 if kind in [2, 7, 10] else value(index)
        checksum = (checksum + item) & MASK
        found += 1
    return checksum, found, missed


def check_stats(record, observed):
    numbers = [int(x) for x in observed]
    assert record['samples'] == len(numbers)
    assert int(record['total']) == sum(numbers)
    assert int(record['min']) == min(numbers)
    assert int(record['max']) == max(numbers)
    assert int(record['meanNumerator']) == sum(numbers)
    assert int(record['meanDenominator']) == len(numbers)
    assert Fraction(record['mean']) == Fraction(sum(numbers), len(numbers))


def receipt(path, count, method, module):
    record = load(path)
    assert record['expectedCalls'] == count
    assert record['callError'] is None
    assert int(record['beforeCycles']) - int(record['afterCycles']) == int(record['cycleDebit'])
    compressed = (path.parent / 'trace.json.gz').read_bytes()
    assert digest(compressed) == record['gzipSha256']
    assert len(compressed) == record['gzipBytes']
    summary = record['summary']
    for flag in ['truncated', 'droppedInstructionsIncomplete', 'cacheOrNoWasmExecution',
                 'runtimeCostsTruncated', 'subnetRuntimeCostsTruncated',
                 'runtimeCostTotalsIncomplete', 'subnetRuntimeCostTotalsIncomplete']:
        assert summary[flag] is False, (path, flag)
    for flag in ['instructionTotalsComplete', 'memoryDetailsComplete']:
        assert summary[flag] is True
    assert int(summary['droppedExecutions']) == int(summary['droppedInstructions']) == 0
    assert summary['serverBinaryHash'] == BINARY
    assert summary['observedExecutions'] == count
    assert summary['missingExecutionRows'] == 0
    assert summary['groups']['query']['executions'] == summary['groups']['inspection']['executions'] == 0
    rows = summary['rows']
    assert len(rows) == count
    assert all(int(left['sequence']) < int(right['sequence']) for left, right in zip(rows, rows[1:]))
    for row in rows:
        assert row['function'] == f'canister_update {method}'
        assert row['category'] == 'replicated'
        assert row['instructionsAvailable'] and row['memoryAvailable'] and not row['detailTruncated']
        assert row['attempt']['status'] == 'completed'
        assert row['disposition']['state'] == 'committed'
        assert row['moduleHash'] == module
        assert row['moduleHashKind'] == 'installed_uncompressed_sha256'
        assert int(row['pageAccessInstructions']) == 80_000 * (int(row['accessedPages']) + int(row['dirtyPages']))
        assert int(row['instructions']) >= int(row['pageAccessInstructions'])
    aggregate = summary['groups']['replicated']
    assert aggregate['executions'] == aggregate['completed'] == aggregate['committed'] == count
    assert aggregate['aborted'] == aggregate['discarded'] == 0
    for field in ['instructions', 'pageAccessInstructions', 'accessedPages', 'dirtyPages']:
        assert int(aggregate[field]) == sum(int(row[field]) for row in rows)
    return record, rows


def main():
    result = load(PACKET / 'results.json')
    assert result['status'] == 'PASS'
    has_set = any(row.get('kind') == 10 for row in result['rows'])
    expected_rows, expected_profiles = (159, 17) if has_set else (151, 16)
    assert len(result['rows']) == expected_rows
    assert len(result['profiles']) == expected_profiles
    assert len({row['label'] for row in result['rows']}) == expected_rows
    artifacts = load(PACKET / 'artifacts.json')
    module = artifacts['normal']['wasmSha256']
    assert module != artifacts['reject']['wasmSha256']
    source_checks = []
    for label, item in artifacts.items():
        if not item:
            continue
        for field, expected_field in [('wasmPath', 'wasmSha256'), ('interfacePath', 'interfaceSha256'), ('manifestPath', 'manifestSha256')]:
            path = Path(item[field])
            assert path.name != 'game_of_compute_and_memory.md'
            assert digest(path.read_bytes()) == item[expected_field]
        manifest = load(Path(item['manifestPath']))
        assert manifest['sourceUnchangedDuringBuild'] is True
        assert manifest['wasmSha256'] == item['wasmSha256']
    host = load(PACKET / 'host-receipt.json')
    assert host['samples'] == 32 and int(host['population']) == POP
    assert [int(x) for x in host['starts']] == STARTS
    assert result['provenance'] == host['provenance']
    for name, item in host['provenance'].items():
        path = Path(item['path'])
        assert path.name != 'game_of_compute_and_memory.md'
        data = path.read_bytes()
        assert len(data) == item['bytes'] and digest(data) == item['sha256'], name
        source_checks.append(name)
    session = load(PACKET / 'session/receipt.json')
    assert session['binarySha256'] == BINARY
    assert digest((PACKET / 'session/computation-catalog.json').read_bytes()) == session['catalogSha256']
    assert session['catalogSha256'] == 'e09dd4cc3c8f6899db1e6ab43f250280f20e6904f1fe745b79fa5e8d344f046b'

    method_counts = {}
    total_instructions = 0
    seen_executions = set()
    server_generations = set()
    for row in result['rows']:
        method = row['method']
        method_counts[method] = method_counts.get(method, 0) + 1
        path = Path(row['tracePath']).parent / 'receipt.json'
        record, executions = receipt(path, 32, method, module)
        assert record['label'] == row['label'] and record['profile'] is False
        server_generations.add(record['summary']['serverGeneration'])
        for execution in executions:
            identity = (record['summary']['serverGeneration'], execution['sequence'])
            assert identity not in seen_executions
            seen_executions.add(identity)
        for stat, field in [('instructions', 'instructions'), ('heapPageFees', 'pageAccessInstructions'),
                            ('accessedHeapRegions', 'accessedPages'), ('dirtyHeapRegions', 'dirtyPages')]:
            check_stats(row[stat], [entry[field] for entry in executions])
        total_instructions += int(row['instructions']['total'])
        if 'bodyCounter0' in row:
            assert 0 < int(row['bodyCounter0']['min']) <= int(row['bodyCounter0']['max']) < int(row['instructions']['max'])
        if 'cycleDebit' in row:
            assert row['cycleDebit'] == record['cycleDebit']
        if method not in ['noop', 'hll_estimate']:
            starts = STARTS
            if method == 'hll_observe':
                starts = [200_000 + i * row['count'] for i in range(32)] if row['newItems'] else [s % (POP - row['count'] + 1) for s in STARTS]
            assert [int(x) for x in row['starts']] == starts
            models = [model(row, start) for start in starts]
            found = sum(item[1] for item in models)
            misses = sum(item[2] for item in models)
            assert int(row['found']) == found and int(row['misses']) == misses
            if method not in ['hll_observe', 'scan', 'modify']:
                exact = int(row['exactLookups']['total'])
                assert found <= exact <= row['count'] * 32
                assert int(row['excessExactLookups']) == exact - found
                if method != 'bloom_lookup' or not row['filtered']:
                    assert exact == row['count'] * 32
                else:
                    assert int(row['filterFalsePositives']) == exact - found
            else:
                assert int(row['exactLookups']['total']) == 0
            if method == 'modify':
                assert row['validation']['verifiedStoredValues'] == 33
                assert row['validation']['originalsRestored'] is True
                assert row['validation']['warmupOutsideMeasuredSeries'] is True
            if method == 'hll_observe':
                increases = row['registerIncreases']
                assert 0 <= int(increases['min']) <= int(increases['max']) <= row['count']
                if not row['newItems']:
                    assert int(increases['total']) == 0
        if method in ['hll_observe', 'hll_estimate']:
            accuracy = row['accuracy']
            p = row['precision']
            cardinality = POP + (32 * row['count'] if method == 'hll_observe' and row['newItems'] else 0)
            assert accuracy['trueCardinality'] == cardinality
            assert accuracy['precision'] == p
            assert abs(accuracy['trueRelativeError']) <= 0.1
            assert abs(accuracy['nominalRelativeError'] - 1.04 / (2 ** p) ** 0.5) < 1e-12
            assert accuracy['saturated'] is False
    assert method_counts == {'noop': 1, 'lookup': 87 if has_set else 79, 'bloom_lookup': 24, 'hll_observe': 24, 'scan': 15, 'hll_estimate': 3, 'modify': 5}, method_counts
    assert len(server_generations) == 1 and len(seen_executions) == expected_rows * 32
    for p in [12, 14, 16]:
        for count in [1, 1000]:
            pair = [row for row in result['rows'] if row['method'] == 'hll_observe' and row['newItems'] and row['precision'] == p and row['count'] == count]
            assert len(pair) == 2 and pair[0]['accuracy'] == pair[1]['accuracy']

    lifecycle = result['lifecycle']
    assert len(lifecycle) == 5 and all(stage['status'] == 'PASS' for stage in lifecycle)
    assert set(stage['name'] for stage in lifecycle) == {
        'same-wasm-keep', 'incompatible-contract-upgrade-rollback', 'trapped-replacement-rollback',
        'committed-replacement-keep-and-original-value-restore', 'new-hll-batch-idempotency-and-keep'}
    first = lifecycle[0]
    assert [int(x) for x in first['reused']] == [POP, 1, POP, 2, 0, 456]
    assert [int(x) for x in first['reusedAfterKeep']] == [POP, 3, POP, 4, 0, 456]
    assert first['samples'] == load(PACKET / 'population-samples.json')
    for entry in first['samples']['entries']:
        i = int(entry['index'])
        assert [int(x) for x in entry['snapshot']] == [POP, value(i), value(i), value(i)]
        assert len(entry['kinds']) == (len(KINDS) if has_set else len(KINDS) - 1)
        for item in entry['kinds']:
            wanted = model({'method': 'lookup', 'kind': item['kind'], 'count': 1, 'pattern': 0}, i)
            assert (int(item['checksum']), int(item['found'])) == wanted[:2]
        wanted = model({'method': 'bloom_lookup', 'count': 100, 'missPercent': 50}, i)
        assert (int(entry['bloom']['checksum']), int(entry['bloom']['found'])) == wanted[:2]

    report = {'status': 'PASS', 'recordedUtc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
              'packet': str(PACKET), 'packetSha256': digest((PACKET / 'results.json').read_bytes()),
              'artifactSha256': module, 'series': len(result['rows']), 'freshExecutions': len(result['rows']) * 32,
              'methodCounts': method_counts, 'totalSeriesInstructions': total_instructions,
              'sourceReceiptChecks': source_checks, 'lifecycleStages': [x['name'] for x in lifecycle],
              'qualification': 'Independent receipt/stat/oracle arithmetic and bounded trace audit. Source-reviewed host checks per-call replies; the full reply series is not separately retained in summary rows. Lifecycle status is from that actual checked runner, not a second independent installation.'}
    (OUT / ('ic-audit-' + PACKET.name + '.json')).write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))


if __name__ == '__main__':
    main()
