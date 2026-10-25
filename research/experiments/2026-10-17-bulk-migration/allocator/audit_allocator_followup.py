#!/usr/bin/env python3
"""Independent checks for the ordinary-caller and zero-budget IC receipts."""
import argparse
import hashlib
import json
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('--ic-dir', type=Path, default=Path(__file__).resolve().parent.parent / 'ic')
args = parser.parse_args()
ic = args.ic_dir
inputs = {}


def read(name):
    raw = (ic / name).read_bytes()
    inputs[name] = hashlib.sha256(raw).hexdigest()
    return json.loads(raw)


def verify(label, baseline_file, candidate_file, expected_cases, comparison_file):
    before, after = read(baseline_file), read(candidate_file)
    compared = read(comparison_file)
    for field in ('client', 'server_binary_sha256', 'runner_binary_sha256',
                  'runner_source_sha256', 'instruction_page_limits',
                  'canister_execution_rate_limiting', 'stats_order'):
        assert before[field] == after[field], field
    key = lambda r: (r['placement'], r['trial'], r['case'])
    b, c = {key(r): r for r in before['rows']}, {key(r): r for r in after['rows']}
    expected = {(tier, trial, case) for tier in ('retained', 'stable')
                for trial in range(3) for case in expected_cases}
    assert set(b) == set(c) == expected
    assert len(b) == len(before['rows']) == len(after['rows'])
    rows = []
    for k in sorted(expected):
        for field in ('result', 'source_state', 'final_state', 'stats_before', 'stats_after'):
            assert b[k][field] == c[k][field], (k, field)
        assert len(b[k]['stats_before']) == len(b[k]['stats_after']) == 13
        rows.append({'placement': k[0], 'trial': k[1], 'case': k[2],
                     'baseline': b[k]['instructions'], 'candidate': c[k]['instructions'],
                     'delta': c[k]['instructions'] - b[k]['instructions']})
    for tier in ('retained', 'stable'):
        for case in expected_cases:
            for variant in (b, c):
                for trial in (1, 2):
                    for field in ('instructions', 'result', 'source_state', 'final_state',
                                  'stats_before', 'stats_after'):
                        assert variant[(tier, trial, case)][field] == variant[(tier, 0, case)][field]
    # Recount raw comparisons rather than trusting the published totals.
    public = {(r['placement'], r['trial'], r.get('case', 0)): r for r in compared['rows']}
    assert set(public) == expected
    for row in rows:
        r = public[(row['placement'], row['trial'], row['case'])]
        for field in ('baseline', 'candidate', 'delta'):
            assert row[field] == r[field]
    for variant in (before, after):
        for artifact in variant['artifacts']:
            relative = Path('artifacts') / variant['mode'] / Path(artifact['path']).name
            p = ic / relative
            if not p.exists():
                p = Path(artifact['path'])
            assert p.exists(), f'Rebuild the pinned IC artifact before this strict audit: {relative}'
            assert hashlib.sha256(p.read_bytes()).hexdigest() == artifact['sha256']
            inputs[str(relative)] = artifact['sha256']
    return {'label': label, 'matched': len(rows), 'lower': sum(r['delta'] < 0 for r in rows),
            'higher': sum(r['delta'] > 0 for r in rows), 'equal': sum(r['delta'] == 0 for r in rows),
            'all_results_state_13_stats_exact': True, 'all_three_repetitions_exact': True, 'rows': rows}


controls = verify('ordinary automatic callers',
    'allocator-controls-baseline-allocator-controls-results.json',
    'allocator-controls-candidate-allocator-controls-results.json', (0, 1),
    'comparison-allocator-controls.json')
zero = verify('zero budget; same frozen primary Wasms',
    'allocator-baseline-allocator-zero-results.json',
    'allocator-candidate-allocator-zero-results.json', (0,),
    'comparison-allocator-zero.json')
assert controls['lower'] == 12 and controls['higher'] == 0
assert zero['higher'] == 6 and all(r['delta'] == 30 for r in zero['rows'])
builds = {}
for variant in ('baseline', 'candidate'):
    build = read(f'allocator-controls-{variant}-build.json')
    builds[variant] = build
    assert build['sdk_source_inventory_sha256'] == {
        'baseline': '19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34',
        'candidate': '51241a0db5d58e43f9e7e6685b9dffe530ab376c99e07c872322784664213696',
    }[variant]
    manifest = ic / build['sdk_source_inventory_path']
    assert hashlib.sha256(manifest.read_bytes()).hexdigest() == build['sdk_source_inventory_sha256']
    inputs[build['sdk_source_inventory_path']] = build['sdk_source_inventory_sha256']
assert builds['baseline']['expected_source_endpoints'] == builds['candidate']['expected_source_endpoints']
assert builds['baseline']['fresh_artifact_checks'] == builds['candidate']['fresh_artifact_checks']
assert {k:v for k,v in builds['baseline']['fixture_inputs'].items() if k!='Cargo.toml'} == {
        k:v for k,v in builds['candidate']['fixture_inputs'].items() if k!='Cargo.toml'}
out = {'primary_previously_audited': 66, 'additional_cases': [controls, zero],
       'total_matched_scopes': 84, 'lower': 78, 'higher': 6, 'equal': 0,
       'accepted_residual': 'zero-budget complete scopes cost +30 instructions each; no extra runtime guard',
       'inputs_sha256': inputs}
print(json.dumps(out, indent=2))
