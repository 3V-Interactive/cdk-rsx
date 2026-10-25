#!/usr/bin/env python3
"""Prove selected08c's old 11-family scope, never inheriting changed Hash Wasms."""
from collections import Counter
import csv
import gzip
import hashlib
import json
from pathlib import Path
import sys
import tarfile

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/icrustmem')
SDK = '08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215'
EXCLUDE = {'hash-map', 'hash-set'}
inputs = {}


def read(path):
    if path.exists():
        data = path.read_bytes()
    else:
        archive = ROOT / 'research/experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642'
        receipt = json.loads((archive / 'shard-archive.json').read_bytes())
        name = str(path.relative_to(ROOT / receipt['run']))
        row, = (r for r in receipt['files'] if r['raw_output'] == name)
        packed_path = archive / row['archive_path']
        packed = packed_path.read_bytes()
        assert hashlib.sha256(packed).hexdigest() == row['compressed_sha256']
        inputs[str(packed_path.relative_to(ROOT))] = row['compressed_sha256']
        data = gzip.decompress(packed)
        assert len(data) == row['raw_bytes'] and hashlib.sha256(data).hexdigest() == row['raw_sha256']
    inputs[str(path.relative_to(ROOT))] = hashlib.sha256(data).hexdigest()
    return data


def sha(path):
    return hashlib.sha256(read(path)).hexdigest()


def load(path):
    data = read(path)
    return json.loads(gzip.decompress(data) if str(path).endswith('.gz') else data)


folder = ROOT / 'research/artifacts/2026-10-18-bulk-migration/selected-expanded-build'
before, after = load(folder / 'source-before.json'), load(folder / 'source-manifest.json')
assert before == after
archive = folder / 'source-inputs.tar.gz'
sha(archive)
with tarfile.open(archive) as tar:
    expected = {'inputs/' + k.replace('../', '_parent/'): v for k, v in after.items()}
    assert set(tar.getnames()) == set(expected)
    for name, want in expected.items():
        assert hashlib.sha256(tar.extractfile(name).read()).hexdigest() == want
pin = ROOT / 'research/artifacts/2026-10-18-bulk-migration/selected-sdk.sha256'
assert sha(pin) == SDK
sdk_files = dict(line.split('  ', 1)[::-1] for line in read(pin).decode().splitlines())
assert len(sdk_files) == 361
subset = {k.removeprefix('../ver1/'): v for k, v in after.items() if k.startswith('../ver1/')}
assert all(sdk_files[k] == v for k, v in subset.items() if k in sdk_files)
assert set(subset) - set(sdk_files) == {'crates/cdk-rsx/UPSTREAM.json'}
compiler = load(folder / 'compiler-input-audit.json')
assert not compiler['missing'] and len(compiler['dependencies']) == 26
for name, info in compiler['dependencies'].items():
    assert sha(folder / 'dep-info' / (name + '.d')) == info['dep_info_sha256']
    assert set(info['inputs']) <= after.keys()
prior = ROOT / 'research/experiments/2026-10-17-bulk-migration/map/evidence/canonical-003642'
receipt = load(prior / 'artifact-archive.json')
wasms = []
for item in receipt['files']:
    path = prior / item['archive_path']
    if path.suffix != '.wasm':
        continue
    name = path.stem
    if any(name.startswith(k + '-') for k in EXCLUDE):
        continue
    selected = folder / 'artifacts' / path.name
    assert sha(path) == sha(selected) == item['sha256']
    assert read(path) == read(selected)
    wasms.append({'name': name, 'sha256': item['sha256'], 'exact_bytes': True})
assert len(wasms) == 22

sys.path.insert(0, str(ROOT / 'research/experiments/2026-10-17-round8/reporting'))
from matched import request_contract
baseline = load(ROOT / 'bench/results/2026-10-17-225442/merged/api.json.gz')
run = ROOT / 'bench/results/2026-10-18-003642'
key = lambda r: tuple(r[k] for k in ('kind', 'placement', 'size', 'operation', 'trial'))
old = {key(r): r for r in baseline['samples'] if r['kind'] not in EXCLUDE}
new = {}
execution = load(run / 'execution.json')
assert execution['status'] == 'complete' and not execution['errors']
workers = 0
for worker in execution['workers']:
    if any(worker['id'].startswith(k + '-') for k in EXCLUDE):
        continue
    path = run / worker['output']
    assert sha(path) == worker['sha256']
    raw = load(path)
    assert raw['status'] == 'complete'
    assert all(r['kind'] not in EXCLUDE for r in raw['samples'])
    assert worker['exit_code'] == 0 and worker['driver_cleanup']['reaped'] and worker['temporary_removed']
    assert all(s['stopped'] for s in worker['server_cleanup'])
    workers += 1
    for row in raw['samples']:
        k = key(row)
        assert k not in new and row['verified'] and all(s['verified'] for s in row['steps'])
        new[k] = row
assert len(old) == len(new) == 7254 and old.keys() == new.keys() and workers == 66
counts, steps, memory, step_memory = Counter(), Counter(), Counter(), Counter()
positive, positive_steps = {}, {}


def compare_memory(b, c, counter):
    assert b == c
    flat = {k: b[k] for k in ('wasm_capacity_bytes', 'stable_capacity_bytes', 'total_capacity_bytes')}
    flat.update({'counter.' + k: v for k, v in b['state']['counters']})
    flat['entries'] = b['state']['entries']
    counter.update('unavailable' if v is None else 'equal' for v in flat.values())


for k, c in new.items():
    b = old[k]
    assert request_contract(b) == request_contract(c)
    for side in (old, new):
        for metric in ('instructions', 'loop_instructions', 'memory_before', 'memory_after', 'steps'):
            assert side[k][metric] == side[(*k[:-1], 1)][metric]
    if k[-1] != 1:
        continue
    row = {}
    for metric in ('instructions', 'loop_instructions'):
        bv, cv = b[metric], c[metric]
        delta = cv - bv
        counts[metric + ':' + ('higher' if delta > 0 else 'lower' if delta < 0 else 'equal')] += 1
        row[metric] = (bv, cv, delta, 100 * delta / bv)
    if any(v[2] > 0 for v in row.values()):
        positive[k[:-1]] = row
    for phase in ('memory_before', 'memory_after'):
        compare_memory(b[phase], c[phase], memory)
    assert len(b['steps']) == len(c['steps'])
    for i, (bs, cs) in enumerate(zip(b['steps'], c['steps'])):
        row = {}
        for metric in ('instructions', 'loop_instructions'):
            bv, cv = bs[metric], cs[metric]
            delta = cv - bv
            steps[metric + ':' + ('higher' if delta > 0 else 'lower' if delta < 0 else 'equal')] += 1
            row[metric] = (bv, cv, delta, 100 * delta / bv)
        if any(v[2] > 0 for v in row.values()):
            positive_steps[(*k[:-1], i)] = row
        for phase in ('memory_before', 'memory_after'):
            compare_memory(bs[phase], cs[phase], step_memory)
comparison = prior / 'comparison'
for name, expected in (('increases.csv', positive), ('step-increases.csv', positive_steps)):
    rows = [r for r in csv.DictReader(read(comparison / name).decode().splitlines()) if r['kind'] not in EXCLUDE]
    assert len(rows) == len(expected)
    for row in rows:
        k = (row['kind'], row['placement'], int(row['size']), row['operation'])
        if 'step' in row:
            k += (int(row['step']),)
        for metric, want in expected[k].items():
            assert tuple(int(row[prefix + metric]) for prefix in ('old_', 'new_', 'delta_')) == want[:3]
            assert abs(float(row['percent_' + metric]) - want[3]) < 1e-12
maxima = lambda rows: {m: {'absolute': max(v[m][2] for v in rows.values()), 'percent': max(v[m][3] for v in rows.values())} for m in ('instructions', 'loop_instructions')}
print(json.dumps({'status': 'pass', 'selected_sdk': SDK, 'scope': 'old 11-family ordinary-operation preservation only; HashMap/HashSet excluded', 'direct_original_archive_byte_identity': wasms, 'source_archive_inputs': len(after), 'compiler_dep_info_cases': 26, 'families': 11, 'placements': 2, 'sizes': [100, 10000, 100000], 'cohorts': 66, 'cases': 2418, 'samples': 7254, 'trials': 3, 'exact_repetition': True, 'counts': dict(counts), 'step_counts': dict(steps), 'memory': dict(memory), 'step_memory': dict(step_memory), 'positive_cases_verified': len(positive), 'positive_steps_verified': len(positive_steps), 'aggregate_increase_maxima': maxima(positive), 'step_increase_maxima': maxima(positive_steps), 'input_sha256': inputs}, indent=2))
