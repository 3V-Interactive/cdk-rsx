#!/usr/bin/env python3
"""Fresh-server controls using the existing typed client and cleanup wrapper."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
OUT = HERE / 'evidence/cold-ordinary'
OUT.mkdir(parents=True, exist_ok=True)
assert not (OUT / 'ic.json').exists()
configurations = [(name, kind, n, trial, variant) for name, kind, n in [('set10k', 5, 10000), ('fixed100k', 0, 100000)] for trial in range(3) for variant in ['baseline', 'candidate']]


def run(configuration):
    name, kind, n, trial, variant = configuration
    label = f'cold-ordinary-{name}-{trial}-{variant}'
    env = os.environ.copy()
    env.update(HASH_BULK_LABEL=label, HASH_BULK_COLD_VARIANT=variant, HASH_BULK_COLD_KIND=str(kind), HASH_BULK_COLD_POPULATION=str(n), HASH_BULK_COLD_TRIAL=str(trial), HASH_BULK_COLD_STABLE='0')
    with (OUT / (label + '.log')).open('xb') as log:
        subprocess.run([sys.executable, str(HERE / 'run.py'), 'cold'], env=env, check=True, stdout=log, stderr=subprocess.STDOUT)
    directory = HERE / 'evidence' / label
    raw = (directory / 'ic.json').read_bytes()
    d = json.loads(raw)
    e = json.loads((directory / 'execution.json').read_text())
    assert d['status'] == e['status'] == 'complete'
    assert e['exit_code'] == 0 and e['driver_cleanup']['reaped'] and e['remaining_owned_servers'] == 0 and e['temporary_removed']
    assert d['runner_binary_sha256'] == e['runner_sha256']
    assert d['cold_control'] == {'variant': variant, 'stable': False, 'kind': kind, 'population': n, 'trial': trial, 'fresh_process_server': True, 'previous_v2_installations': 0, 'snapshot_restores_before_upgrade': 0}
    assert len(d['cases']) == 1 and d['cases'][0]['verification_all_entries']
    print('completed', label, flush=True)
    return d, {'report': str(directory / 'ic.json'), 'sha256': hashlib.sha256(raw).hexdigest(), 'server_driver_pid': e['pid'], 'temporary': e['temporary']}


with ThreadPoolExecutor(max_workers=8) as pool:
    completed = list(pool.map(run, configurations))
reports = [d for d, _ in completed]
for d in reports[1:]:
    for key in ['artifacts', 'pocket_ic_version', 'pocket_ic_sha256', 'runner_source_sha256', 'runner_binary_sha256', 'canister_execution_rate_limiting', 'measurement', 'store_fields']:
        assert d[key] == reports[0][key], key
receipts = [r for _, r in completed]
assert len(set(r['server_driver_pid'] for r in receipts)) == len(set(r['temporary'] for r in receipts)) == 12
merged = dict(reports[0])
merged.pop('cold_control')
merged['cases'] = [d['cases'][0] for d in reports]
merged['cold_control'] = {'independent_process_servers': 12, 'fresh_trials_per_variant_profile': 3, 'previous_v2_installations_per_server': 0, 'snapshot_restores_before_upgrade': 0, 'original_480_row_matrix_unchanged': True}
merged['individual_reports'] = receipts
for kind, n in [(5, 10000), (0, 100000)]:
    for trial in range(3):
        b, c = [row for row in merged['cases'] if (row['kind'], row['population'], row['trial']) == (kind, n, trial)]
        assert b['variant'] == 'baseline' and c['variant'] == 'candidate'
        assert b['source_build'] == c['source_build']
        assert b['upgrade']['info_before'] == c['upgrade']['info_before']
        assert b['upgrade']['memory_before'] == c['upgrade']['memory_before']
(OUT / 'ic.json').write_text(json.dumps(merged, indent=2) + '\n')
subprocess.run([sys.executable, str(HERE / 'compare.py'), str(OUT / 'ic.json'), str(OUT / 'comparison')], check=True)
print(json.dumps({'status': 'complete', 'rows': 12, 'report_sha256': hashlib.sha256((OUT / 'ic.json').read_bytes()).hexdigest()}))
