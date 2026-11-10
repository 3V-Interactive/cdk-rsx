#!/usr/bin/env python3
"""Rank flat prepaid charges using original indices from LLVM's symbol reader."""
import argparse
from collections import defaultdict
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('trace', type=Path)
parser.add_argument('--wasm', required=True, type=Path)
parser.add_argument('--output', required=True, type=Path)
parser.add_argument('--min-sequence', type=int, default=0)
args = parser.parse_args()
raw = gzip.decompress(args.trace.read_bytes()) if args.trace.suffix == '.gz' else args.trace.read_bytes()
trace = json.loads(raw)
wasm_hash = hashlib.sha256(args.wasm.read_bytes()).hexdigest()
symbols = subprocess.check_output(['llvm-readobj', '--symbols', str(args.wasm)], text=True)
indexed = []
for record in re.findall(r'  Symbol \{\n(.*?)\n  \}', symbols, re.S):
    name = re.search(r'^    Name: (.*)$', record, re.M)
    index = re.search(r'^    ElementIndex: (0x[0-9A-Fa-f]+)$', record, re.M)
    if name and index and 'Type: FUNCTION ' in record:
        indexed.append((int(index.group(1), 16), name.group(1)))
demangled = subprocess.check_output(['c++filt', '--format=rust'],
    input='\n'.join(name for _, name in indexed) + '\n', text=True).splitlines()
assert len(indexed) == len(demangled)
names = {index: name for (index, _), name in zip(indexed, demangled)}
results = []
for execution in trace['executions']:
    profile = execution.get('instruction_profile')
    if profile is None or int(execution['sequence_number']) < args.min_sequence:
        continue
    assert execution['module_hash_kind'] == 'installed_uncompressed_sha256'
    assert execution['module_hash'] == wasm_hash
    functions = defaultdict(lambda: defaultdict(int))
    for block in profile['blocks']:
        functions[block['function_index']]['static_instructions'] += int(block['instructions'])
        functions[block['function_index']]['block_hits'] += int(block['hits'])
    categories = defaultdict(int)
    for charge in profile['dynamic_charges']:
        categories[charge['category']] += int(charge['instructions'])
        functions[charge['function_index']][charge['category']] += int(charge['instructions'])
    ranked = []
    for index, counts in functions.items():
        cost = sum(value for category, value in counts.items() if category != 'block_hits')
        ranked.append({'function_index': index, 'name': names.get(index, '<unmapped>'),
                       'allocated_instructions': str(cost),
                       'categories': {key: str(value) for key, value in counts.items()}})
    ranked.sort(key=lambda row: int(row['allocated_instructions']), reverse=True)
    result = {key: execution[key] for key in ('sequence_number', 'api_type', 'function',
        'instructions', 'page_access_instructions', 'outcome', 'attempt', 'disposition')}
    ledger = profile['ledger']
    result.update(ledger=ledger, profile_truncated=profile['truncated'],
        stack_details_truncated=profile['stack_details_truncated'],
        page_details_truncated=profile['page_details_truncated'],
        limitations=profile['limitations'], block_count=len(profile['blocks']),
        allocated_static_instructions=str(sum(int(block['instructions']) for block in profile['blocks'])),
        dynamic_categories={key: str(value) for key, value in categories.items()},
        top_functions=ranked[:30], api_calls=profile['api_calls'], rules=profile['rules'])
    result['static_detail_complete'] = result['allocated_static_instructions'] == ledger['static_instructions']
    results.append(result)
output = {'server_generation': trace['server_generation'], 'server_binary_hash': trace['server_binary_hash'],
    'wasm_sha256': wasm_hash, 'raw_trace_sha256': hashlib.sha256(raw).hexdigest(),
    'trace_truncated': trace['truncated'], 'recorded_bytes': trace['recorded_bytes'],
    'dropped_executions': trace['dropped_executions'], 'dropped_instructions': trace['dropped_instructions'],
    'dropped_instructions_incomplete': trace['dropped_instructions_incomplete'],
    'module_dictionary_available': bool(trace['modules']),
    'symbol_reader': 'llvm-readobj --symbols; ElementIndex; c++filt --format=rust',
    'scope': 'Flat original-function allocation of prepaid blocks and dynamic charges with known original indices. API/page costs without exact function origins stay unmapped. Caller-inclusive costs are not added.',
    'executions': results}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(output, indent=2) + '\n')
for result in results:
    print(result['sequence_number'], result['function'], result['ledger'])
    for row in result['top_functions'][:12]:
        print(row['allocated_instructions'], row['function_index'], row['name'])
