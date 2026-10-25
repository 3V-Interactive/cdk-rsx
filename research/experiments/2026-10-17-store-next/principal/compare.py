#!/usr/bin/env python3
"""Keep every repetition and compare the same workload and metering interval."""
import csv
import hashlib
import json
from pathlib import Path
import statistics
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
DATA = HERE / 'evidence'
candidate, = sys.argv[1:] or ['candidate']
assert candidate in ['candidate', 'geometry32', 'geometry-tier32', 'object-only', 'sequence-object-only']
sequence = candidate == 'sequence-object-only'
baseline_label = 'sequence-baseline' if sequence else 'baseline'
name = 'principal-sequence' if sequence else 'principal'
runner = DATA / ('sequence-runner.bin' if sequence else 'runner.bin')
PREFIX = str(HERE.relative_to(ROOT)) + ('/sequence-canister/' if sequence else '/canister/')
labels = [baseline_label, candidate]

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

sources = {label: json.loads((DATA / label / 'sources.json').read_text()) for label in labels}
assert {k: v for k, v in sources[baseline_label].items() if k.startswith(PREFIX)} == {
    k: v for k, v in sources[candidate].items() if k.startswith(PREFIX)}
production = lambda path: path.startswith('ver1/crates/') and '/src/' in path and not path.endswith('/tests.rs') and '/tests/' not in path
changed_production = [path for path in sorted(set(sources[baseline_label]) | set(sources[candidate]))
                      if production(path) and sources[baseline_label].get(path) != sources[candidate].get(path)]
expected = ['ver1/crates/cdk-rsx-store/src/codec/principal.rs']
if candidate in ['geometry32', 'geometry-tier32']: expected.insert(0, 'ver1/crates/cdk-rsx-collections/src/map.rs')
if candidate == 'object-only': expected.insert(0, 'ver1/crates/cdk-rsx-collections/src/hash_map.rs')  # const profile tests only
assert changed_production == expected
if candidate == 'object-only':
    # The private hash profile assertions are inside the existing unit-test module.
    path = 'ver1/crates/cdk-rsx-collections/src/hash_map.rs'
    original = subprocess.check_output(['git', 'show', '28a1d8dcd7bceddf49a771ad3f322eb59994a35c:' + path], cwd=ROOT)
    current = (ROOT / path).read_bytes()
    assert hashlib.sha256(original).hexdigest() == sources['baseline'][path]
    assert hashlib.sha256(current).hexdigest() == sources[candidate][path]
    assert original.split(b'#[cfg(test)]\nmod tests {')[0] == current.split(b'#[cfg(test)]\nmod tests {')[0]

reports = {label: json.loads((DATA / label / 'ic.json').read_text()) for label in labels}
samples = {}
memories = {}
for label, report in reports.items():
    assert report['status'] == 'complete'
    assert report['wasm_sha256'] == digest(DATA / label / f'wasm/{name}.wasm')
    execution = json.loads((DATA / label / 'execution.json').read_text())
    assert execution['status'] == 'complete' and execution['remaining_owned_servers'] == 0
    assert execution['runner_sha256'] == digest(runner)
    for case in report['cases']:
        assert case['values_and_population_verified' if sequence else 'fixed_field_and_map_trap_rollback']
        group = (case['placement'], case['population'])
        for phase in ['before', 'after']:
            value = dict(case[phase])
            value['wasm_capacity_bytes'] = int(value['wasm_capacity_bytes'])
            value['stable_capacity_bytes'] = int(value['stable_capacity_bytes'])
            memories.setdefault((*group, phase, label), []).append(value)
        for sample in case['samples']:
            key = (*group, sample['mode'], sample['operation'], sample['count'])
            samples.setdefault((*key, label), []).append(sample['body_instructions'])
assert reports[baseline_label]['pocket_ic_sha256'] == reports[candidate]['pocket_ic_sha256']
assert reports[baseline_label]['measure'] == reports[candidate]['measure']

rows = []
for key in sorted({key[:-1] for key in samples}):
    baseline = samples[(*key, baseline_label)]
    candidate_samples = samples[(*key, candidate)]
    assert len(baseline) == len(candidate_samples) == 3
    before = statistics.median(baseline)
    after = statistics.median(candidate_samples)
    rows.append(dict(zip(['placement', 'population', 'mode', 'operation', 'count'], key)) |
                {'baseline_samples': baseline, 'candidate_samples': candidate_samples,
                 'baseline_median': before, 'candidate_median': after,
                 'delta': after - before, 'delta_percent': (after / before - 1) * 100})
stem = '' if candidate == 'candidate' else '-' + candidate
with (DATA / f'instructions{stem}.csv').open('w') as stream:
    writer = csv.DictWriter(stream, fieldnames=list(rows[0]))
    writer.writeheader()
    writer.writerows(rows)

memory = []
for key in sorted({key[:-1] for key in memories}):
    baseline = memories[(*key, baseline_label)]
    candidate_memory = memories[(*key, candidate)]
    assert len(baseline) == len(candidate_memory) == 3
    assert all(value == baseline[0] for value in baseline)
    assert all(value == candidate_memory[0] for value in candidate_memory)
    before, after = baseline[0], candidate_memory[0]
    memory.append(dict(zip(['placement', 'population', 'phase'], key)) |
                  {'baseline': before, 'candidate': after,
                   'capacity_deltas': {name: after[name] - before[name]
                    for name in ['wasm_capacity_bytes', 'stable_capacity_bytes']},
                   'store_stat_deltas': [new - old for old, new in zip(before['store_stats'], after['store_stats'])]})
controls = [row for row in rows if row['operation'].startswith(('u64_', 'scalar_', 'summary_'))]
principal = [row for row in rows if row not in controls]
summary = {
    'status': 'complete', 'candidate_label': candidate, 'changed_production': changed_production,
    'same_canister_source': True, 'same_runner_binary': True,
    'pocket_ic_version': reports[baseline_label]['pocket_ic_version'],
    'pocket_ic_sha256': reports[baseline_label]['pocket_ic_sha256'],
    'wasm_sha256': {label: report['wasm_sha256'] for label, report in reports.items()},
    'runner_sha256': digest(runner),
    'source_manifest_sha256': {label: digest(DATA / label / 'sources.json') for label in reports},
    'cases_per_artifact': len(reports[baseline_label]['cases']),
    'samples_per_artifact': sum(len(case['samples']) for case in reports[baseline_label]['cases']),
    'compared_rows': len(rows), 'measure': reports[baseline_label]['measure'],
    'native_counts_are_not_instruction_measurements': True,
    'control_worst_delta_percent': max(row['delta_percent'] for row in controls),
    'principal_worst_delta_percent': max(row['delta_percent'] for row in principal),
    'all_regressions': [row for row in rows if row['delta'] > 0],
    'instructions': rows, 'memory': memory,
}
(DATA / f'comparison{stem}.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps({key: value for key, value in summary.items() if key not in ['instructions', 'memory', 'all_regressions']}, indent=2))
print('Increases:', json.dumps(summary['all_regressions'], indent=2))
