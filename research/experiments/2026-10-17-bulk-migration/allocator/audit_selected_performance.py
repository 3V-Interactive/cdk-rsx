#!/usr/bin/env python3
"""Validate the disjoint selected-source performance packet, without republishing."""
import csv
import hashlib
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/icrustmem')
OUT = ROOT / 'research/artifacts/2026-10-18-bulk-migration'
SDK = '08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215'
sys.path.insert(0, str(ROOT / 'research/experiments/2026-10-17-round8/reporting'))
import suite_adapter as adapter
adapter.FROZEN.__file__ = __file__
KINDS = ('map', 'set', 'deque', 'history-ring', 'append-log', 'node-store', 'rtree', 'cell', 'blob', 'radix-map', 'hash-map', 'hash-set', 'bloom-filter')
HASH = {'hash-map', 'hash-set'}
inputs = {}


def read(path):
    data = path.read_bytes()
    inputs[str(path.relative_to(ROOT))] = hashlib.sha256(data).hexdigest()
    return data


def sha(path):
    return hashlib.sha256(read(path)).hexdigest()


def reference(item):
    path = ROOT / item['path']
    assert sha(path) == item['sha256']
    return path


packet = json.loads(read(OUT / 'performance.json'))
assert packet['status'] == 'passed disjoint selected-source API coverage'
assert packet['selected_sdk_inventory_sha256'] == SDK and not packet['canonical_republication']
assert (packet['cases'], packet['samples'], packet['cohorts']) == (3072, 9216, 78)
for scope in ('inherited', 'fresh'):
    reference(packet[scope]['source'])
reference(packet['inherited']['exact_selected_wasm_lineage'])
reference(packet['matched_preservation'])
reference(packet['hash_matched_gate'])
summary = reference(packet['summary'])
full_profile = [(k, p, n) for k in KINDS for p in ('retained', 'stable') for n in (100, 10000, 100000)]
hash_profile = [p for p in full_profile if p[0] in HASH]
old_path = ROOT / 'bench/results/2026-10-18-005542/merged/api.json.gz'
new_path = ROOT / 'bench/results/2026-10-18-011218/merged/api.json.gz'
old, old_groups, old_inventory, old_inputs = adapter.load_selected(old_path, full_profile, 3)
new, new_groups, new_inventory, new_inputs = adapter.load_selected(new_path, hash_profile, 3)
assert (len(new_groups), len(new['samples'])) == (654, 1962)
assert old_inventory['source_declarations'] == new_inventory['source_declarations']
assert old_inventory['methods'] == new_inventory['methods']
assert len(new_inventory['source_declarations']) == 269 and len(new_inventory['methods']) == 283
for path in set(old_inputs + new_inputs):
    sha(path)
metrics = ('instructions', 'loop_instructions', 'memory_before', 'memory_after', 'steps')
for values in new_groups.values():
    assert len(values) == 3 and all(all(s[m] == values[0][m] for s in values) for m in metrics)
for method in ('HashMap::extend_batch', 'HashSet::extend_batch'):
    assert method in new['coverage']['methods'] and new['coverage']['methods'][method]
old_wasms = {name: value['sha256'] for name, value in old['artifacts'].items() if not any(name.startswith(k + '-') for k in HASH)}
new_wasms = {name: value['sha256'] for name, value in new['artifacts'].items()}
assert len(old_wasms) == 22 and len(new_wasms) == 4
for name, want in (old_wasms | new_wasms).items():
    assert sha(OUT / 'selected-expanded-build/artifacts' / (name + '.wasm')) == want
selected_groups = {k: v for k, v in old_groups.items() if k[0] not in HASH}
assert len(selected_groups) == 2418 and not (selected_groups.keys() & new_groups.keys())
selected_groups.update(new_groups)
assert len(selected_groups) == 3072
rows = list(csv.DictReader(read(summary).decode().splitlines()))
assert len(rows) == 3072
seen = set()
for row in rows:
    key = (row['kind'], row['placement'], int(row['size']), row['operation'])
    assert key not in seen
    seen.add(key)
    values = selected_groups[key]
    first = values[0]
    assert len(values) == int(row['trials']) == 3
    assert set(filter(None, row['methods'].split(';'))) == set(first['methods'])
    assert int(row['operations']) == first['operations'] and row['unit'] == first['unit']
    assert int(row['messages']) == first['messages']
    for raw_name, column, short in (('instructions', 'body_instructions', 'body'), ('loop_instructions', 'loop_instructions', 'loop')):
        actual = [v[raw_name] for v in values]
        assert int(row[column]) == sum(actual) / 3
        assert int(row[short + '_min']) == min(actual) and int(row[short + '_max']) == max(actual)
        assert float(row[column + '_per_unit']) == float(row[column]) / first['operations']
assert seen == selected_groups.keys()
assert len({k[:3] for k in selected_groups}) == 78
old_scope = json.loads(read(reference(packet['matched_preservation'])))
assert old_scope['matched_old_cases'] == 2418 and old_scope['matched_old_samples'] == 7254
assert old_scope['counts'] == {'lower': 34, 'equal': 2220, 'higher': 164}
assert set(old_scope['excluded_families']) == HASH
for row in old_scope['wasms']:
    assert row['equal'] and row['measured_sha256'] == row['selected_sha256'] == old_wasms[row['name']]
print(json.dumps({'status': 'pass', 'selected_sdk': SDK, 'scope': 'disjoint selected-source current API evidence; not a canonical republication or a new matched 13-family comparison', 'families': 13, 'cohorts': 78, 'cases': 3072, 'samples': 9216, 'inherited_unchanged_families': 11, 'inherited_cases': 2418, 'inherited_samples': 7254, 'fresh_hash_families': 2, 'fresh_hash_cohorts': 12, 'fresh_hash_cases': 654, 'fresh_hash_samples': 1962, 'trials': 3, 'fresh_hash_repetitions_exact': True, 'source_declarations': 269, 'catalog_method_classifications': 283, 'both_new_batch_methods_covered': True, 'actual_selected_wasms_verified': 26, 'selected_summary_rows_reproduced': 3072, 'frozen_reader_source_artifact_publication_execution_cleanup_checks': 'pass', 'input_sha256': inputs}, indent=2))
