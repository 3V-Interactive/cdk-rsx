#!/usr/bin/env python3
"""Attribute charged regions for one scoped --profile --writes update.

Run compare.mjs first for independent replay of scheduler and tracker totals.
This report attributes the opening access or write only. Subsequent writers
and per-region committed OS pages cannot be inferred from these faults.
"""

from collections import Counter, defaultdict
from hashlib import sha256
import gzip
import json
from pathlib import Path
import sys


def require(condition, label):
    if not condition:
        raise ValueError(label)


def summarize(directory):
    inputs = json.loads((directory / 'inputs.json').read_bytes())
    options = inputs['options']
    require(options.get('scoped') and options.get('writes') and options['mode'] == 'clean',
            'expected a scoped clean profile with write tracking')
    rows = [json.loads(line) for line in (directory / 'rows.jsonl').read_bytes().splitlines()]
    row, = (r for r in rows if r['profile'] and r['method'] == 'scoped_verify')
    require(row['report']['status'] == 'ok' and row['delta']['crossChecked'], 'unverified call')
    symbols = json.loads((directory / 'symbol.json').read_bytes())
    compressed = (directory / 'traces' / row['label'] / 'trace.json.gz').read_bytes()
    require(sha256(compressed).hexdigest() == symbols['trace_sha256'], 'different symbolized trace')
    trace = json.loads(gzip.decompress(compressed))
    turn, = trace['executions']
    wasm = inputs['artifact']['wasmSha256']
    require(wasm == symbols['installed_sha256'] == turn['module_hash'], 'module mismatch')
    require(not trace['truncated'] and not turn['detail_truncated']
            and turn['disposition']['state'] == 'committed'
            and turn['attempt']['status'] == 'completed', 'incomplete trace')
    module = trace['modules'][wasm]
    profile = turn['instruction_profile']
    ledger = profile['ledger']
    require(ledger['reconciled'] and int(ledger['unexplained_instructions']) == 0
            and int(ledger['reported_instructions']) == int(row['instructions'])
            and not profile['truncated'] and not profile['module_origin_map_unavailable']
            and not profile['page_details_truncated']
            and not profile['module_origin_map_truncated']
            and not module['origin_map_truncated'], 'incomplete attribution')
    copy, = (c for c in profile['api_calls'] if c['api'] == 'msg_arg_data_copy')
    require(int(copy['calls']) == 1 and int(copy['byte_instructions']) == row['requestBytes'],
            'unexpected input copy')
    copy_cost = sum(int(copy[key]) for key in
                    ('base_instructions', 'byte_instructions', 'direct_instructions'))

    functions = {f['function_index']: f['physical_name'] or '?' for f in symbols['functions']}
    origins = {op['origin_id']: op['function_index'] for op in module['operators']}
    regions = {kind: defaultdict(list) for kind in ('access', 'dirty')}
    page_cost = 0
    for charge in profile['page_charges']:
        require(charge['memory'] == 'heap', 'unexpected stable charge')
        name = functions.get(origins.get(charge.get('origin_id')), '?')
        regions[charge['kind']][name].append(int(charge['region_index']))
        page_cost += int(charge['instructions'])
    require(page_cost == int(row['pageInstructions']), 'page charge mismatch')
    for kind, field in [('access', 'accessedHeap'), ('dirty', 'dirtyHeap')]:
        pages = [page for group in regions[kind].values() for page in group]
        require(len(pages) == len(set(pages)) == int(row[field]), 'missing or repeated charge')

    manifest_path = Path(inputs['artifact']['manifestPath'])
    manifest = json.loads(manifest_path.read_bytes())
    memory_path = manifest_path.with_name('lean-vm-bench.memory.json')
    memory_bytes = memory_path.read_bytes()
    require(sha256(manifest_path.read_bytes()).hexdigest() == inputs['artifact']['manifestSha256']
            and sha256(memory_bytes).hexdigest() == next(o['sha256'] for o in manifest['outputs']
                                                        if o['path'] == str(memory_path)), 'memory receipt')
    stack = json.loads(memory_bytes)['stack_bytes']
    mask = turn['write_profile']
    lowest = min(int(r['start']) for r in mask['ranges']
                 if r['memory'] == 'heap' and int(r['start']) < stack and int(r['heap_writes']))
    # Buckets use physical function names. Inlining can move charges across
    # boundaries, including callees folded into the transpose function.
    costs = Counter()
    for function in symbols['functions']:
        name = functions[function['function_index']]
        if 'ic_wire[' in name and '::decode::' in name:
            group = 'wireDecode'
        elif any(s in name for s in ('::transient::', '::RuntimeAllocator', '::RuntimePages')):
            group = 'allocator'
        elif '::transcript::' in name or 'MerklePath' in name:
            group = 'transcript'
        elif '::evaluate_with' in name:
            group = 'opening'
        else:
            continue
        costs[group] += int(function['attributed_instructions'])
    return dict(directory=str(directory), wasm=wasm, physicalInstructions=costs,
                argumentCopyInstructions=copy_cost,
                stackWriteSpanLowerBound=stack - lowest, maskTruncated=mask['truncated'],
                maskSaturated=mask['counters_saturated'], observedWriteBytes=mask['observed_bytes'],
                stackDetailsTruncated=profile['stack_details_truncated'], regions=regions)


if __name__ == '__main__':
    if len(sys.argv) < 2:
        sys.exit('usage: regions.py RESULT_DIRECTORY ...')
    for path in sys.argv[1:]:
        print(json.dumps(summarize(Path(path))))
