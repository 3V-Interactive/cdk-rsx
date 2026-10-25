#!/usr/bin/env python3
"""Audit frozen byte attribution and aggregate the emitted IC measurements."""
import hashlib
import json
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = HERE / 'evidence'
BASE = '1eadee26811bbee62521ae24abee52154adda695'
FINAL = '1c4f90aae6c602d7cf6060ce4b9767a3b799ab2b'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_text())


def save(name, value):
    (OUT / name).write_text(json.dumps(value, indent=2) + '\n')


def runtime(inventory):
    return {k: v for k, v in inventory.items() if k.startswith('ver1/crates/') and ('/src/' in k or k.endswith('Cargo.toml'))}


artifacts = {}
for folder in sorted((OUT / 'artifacts').iterdir()):
    if folder.is_symlink() or not (folder / 'hash.SHA256SUMS').exists():
        continue
    sources = load(folder / 'sources.json')
    build = load(folder / 'hash.build.json')
    log = (folder / 'build.log').read_text()
    package = build['package']
    artifacts[folder.name] = {
        'wasm_sha256': digest(folder / 'hash.wasm'),
        'wasm_bytes': (folder / 'hash.wasm').stat().st_size,
        'did_sha256': digest(folder / 'hash.did'),
        'build_log_sha256': digest(folder / 'build.log'),
        'sources_sha256': digest(folder / 'sources.json'),
        'runtime_inventory': runtime(sources),
        'build_features': build['features'],
        'root_native_wasm_compilation_events': log.count('Compiling ' + package + ' '),
        'memory_profile': load(folder / 'hash.memory.json'),
        'candid_matches_exported_public_methods': 'PASS: typed Candid metadata matches' in log,
    }
for label in ['v1', 'baseline']:
    for path, sha in artifacts[label]['runtime_inventory'].items():
        data = subprocess.check_output(['git', 'show', BASE + ':' + path], cwd=ROOT)
        assert hashlib.sha256(data).hexdigest() == sha, (label, path)
assert artifacts['v1']['runtime_inventory'] == artifacts['baseline']['runtime_inventory']
final_runtime = load(OUT / 'freeze-1c4f90a.json')['runtime_inventory']
for label in ['candidate-ordinary', 'candidate-fail-ordinary', 'wide-control-ordinary', 'wide-grouped-ordinary']:
    assert artifacts[label]['runtime_inventory'] == final_runtime, label
    assert artifacts[label]['root_native_wasm_compilation_events'] == 2, label
    assert artifacts[label]['candid_matches_exported_public_methods'], label
for label in ['v1', 'baseline', 'candidate-ordinary']:
    assert artifacts[label]['did_sha256'] == artifacts['v1']['did_sha256']
fixture_prefix = str(HERE.relative_to(ROOT) / 'canister') + '/'
fixtures = [{k: v for k, v in load(OUT / 'artifacts' / label / 'sources.json').items() if k.startswith(fixture_prefix)} for label in ['v1', 'baseline', 'candidate-ordinary']]
assert fixtures[0] == fixtures[1] == fixtures[2]
base_runtime = artifacts['baseline']['runtime_inventory']
changed = {k: {'baseline': base_runtime.get(k), 'candidate': final_runtime.get(k)} for k in sorted(base_runtime.keys() | final_runtime.keys()) if base_runtime.get(k) != final_runtime.get(k)}
public_methods = []
for line in (OUT / 'artifacts/candidate-ordinary/hash.did').read_text().splitlines():
    match = re.match(r'  (\w+) : \(.*?( query)?;', line)
    if match:
        public_methods.append({'name': match[1], 'mode': 'query' if match[2] else 'update'})
assert len(public_methods) == 9
save('final-attribution.json', {
    'status': 'pass', 'baseline_sdk': BASE, 'candidate_sdk': FINAL,
    'baseline_runtime_exact_git_source': True,
    'same_fixture_source_bytes_v1_baseline_candidate': True,
    'same_generated_did_v1_baseline_candidate': True,
    'public_method_exports_validated_by_cdk_rsx_wasm_check_candid': public_methods,
    'changed_runtime_files': changed,
    'artifacts': artifacts,
    'source_chain': {p.name: digest(p) for p in sorted((OUT / 'source-chain').glob('*.patch'))},
})

full = load(OUT / 'full-ordinary/ic.json')
assert full['status'] == 'complete' and len(full['cases']) == 480
pairs = {}
for row in full['cases']:
    key = tuple(row[k] for k in ['path', 'placement', 'kind', 'population', 'trial'])
    group = pairs.setdefault(key, {})
    assert row['variant'] not in group
    group[row['variant']] = row
prefixes = []
charges = []
for key, group in pairs.items():
    assert set(group) == {'baseline', 'candidate'}
    if key[0] != 'migration':
        continue
    item = dict(zip(['path', 'placement', 'kind', 'population', 'trial'], key))
    b, c = (group[v]['upgrade'] for v in ['baseline', 'candidate'])
    for metric, output in [('bind_instruction_prefix', prefixes), ('charged_cycles', charges)]:
        bv, cv = int(b[metric]), int(c[metric])
        output.append(item | {'baseline': bv, 'candidate': cv, 'delta': cv - bv, 'percent': (cv / bv - 1) * 100})
assert len(prefixes) == 120 and all(row['delta'] < 0 for row in prefixes)
by_profile = []
for kind in range(6):
    selected = [row for row in prefixes if row['kind'] == kind]
    largest = 1000 if kind == 4 else 100000
    largest_rows = [row for row in selected if row['population'] == largest and row['trial'] == 0]
    by_profile.append({'kind': kind, 'sample_count': len(selected), 'prefix_delta_percent_range': [min(x['percent'] for x in selected), max(x['percent'] for x in selected)], 'largest_population': largest, 'largest_population_samples': largest_rows})
comparison = load(OUT / 'full-ordinary/comparison/summary.json')
assert comparison['memory_changes'] == []
assert comparison['memory_samples'] == 4080
save('qualification.json', {
    'sdk': FINAL, 'full_report_sha256': digest(OUT / 'full-ordinary/ic.json'),
    'rows': 480, 'source_cohorts': 120, 'paired_paths': len(pairs),
    'measurements': comparison['total_measurements'], 'memory_equal_comparisons': 4080,
    'profile_prefixes': by_profile, 'prefix_samples': prefixes,
    'charged_cycle_samples': charges,
    'charged_cycle_higher': sum(row['delta'] > 0 for row in charges),
    'charged_cycle_lower': sum(row['delta'] < 0 for row in charges),
    'charged_cycle_equal': sum(row['delta'] == 0 for row in charges),
    'cycles_interpretation': 'Exact raw install interval retained. Cold/checkpoint compilation charging is a source-backed possible contributor to cycle outliers, not attributed per sample. Cache/checkpoint state was not observed. No normalization or cycle-to-instruction calibration.',
    'groups': comparison['groups'],
    'native_profile_baseline_sha256': digest(OUT / 'profile-baseline.json'),
    'native_profile_candidate_sha256': digest(OUT / 'profile-ordinary-target.json'),
    'auxiliary_receipts': {name: {'sha256': digest(OUT / name / 'ic.json'), 'status': load(OUT / name / 'ic.json')['status']} for name in ['smoke-ordinary', 'default-ordinary', 'wide-ordinary', 'rollback-ordinary']},
})
print(json.dumps({'status': 'pass', 'changed_runtime_files': len(changed), 'prefixes_lower': len(prefixes), 'cycle_higher': sum(row['delta'] > 0 for row in charges), 'cycle_lower': sum(row['delta'] < 0 for row in charges)}))
