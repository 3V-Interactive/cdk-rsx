#!/usr/bin/env python3
"""Compare completed current RSX points with two immutable upstream controls."""
import csv
import hashlib
import importlib.util
import json
import os
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OLD = ROOT / 'research/artifacts/2026-10-16-upstream-map-points'
HELPER = ROOT / 'research/experiments/compact-access-bench/report-comparison.py'
spec = importlib.util.spec_from_file_location('frozen_point_comparison', HELPER)
M = importlib.util.module_from_spec(spec)
spec.loader.exec_module(M)
require, digest = M.require, M.digest
NAMES = ('upstream-direct', 'upstream-managed', 'rsx-retained', 'rsx-stable')
CONTROL_HASHES = {
    'upstream-direct': 'f9cd6a90acde15548a6e769175fbca8abb7b0b87a98bc2768bb07d116a20e590',
    'upstream-managed': 'ca70b003f7b49983e975fb6f06197cdecc5dd8a77395349a49ac7e936b791c9a',
}
TRACE = 'b5fa5ae861c0552b31204964d18271a3919b4e488e3fea17156a2a6eb7cf4297'
COMMIT = 'cf3cede10a7d253714afdfe66b6c6769ceaaffb4'
METRICS = {'body': 'instructions', 'inner': 'loop_instructions'}
CASES = [
    ('lookup-hit', 'Lookup hit: median of 8 positions'),
    ('lookup-miss', 'Lookup miss: median of 4 positions'),
    ('insert-new', 'Single new insert: median of 8 positions'),
    ('insert-new-split-candidate-rank-325', 'Historical split-candidate insert'),
    ('insert-new-batch32-neighbor', 'Insert 32 neighboring keys'),
    ('insert-new-batch32-scatter', 'Insert 32 scattered keys'),
    ('insert-new-batch32-append', 'Append 32 keys'),
    ('seek-entries-32-between-halves', 'Seek middle: 32 entries'),
    ('seek-entries-128-between-halves', 'Seek middle: 128 entries'),
    ('seek-keys-32-between-halves', 'Seek middle: 32 keys'),
    ('seek-keys-128-between-halves', 'Seek middle: 128 keys'),
    ('predicate-find-middle', 'Find predicate: middle'),
    ('predicate-find-last', 'Find predicate: last'),
    ('predicate-find-miss', 'Find predicate: miss'),
]


def read(path):
    return json.loads(Path(path).read_text())


def receipt(path):
    path = Path(path).resolve()
    return {'path': str(path.relative_to(ROOT)), 'sha256': digest(path), 'bytes': path.stat().st_size}


def build_path(value):
    return Path(bytes(value['Unix']).decode()) if isinstance(value, dict) else Path(value)


def verify_execution(path, names, paths, raw):
    execution = read(path)
    require(execution['status'] == 'complete' and not execution['errors'], 'execution incomplete')
    require(execution['before'] == execution['after'] and execution['before']['status'] == 'verified', 'execution input guard differs')
    for source, expected in execution['before']['sha256'].items():
        # Historical live source paths may evolve; its archived execution and
        # immutable runner/Wasm copies remain the control evidence.
        if path.is_relative_to(HERE) or Path(source).is_relative_to(OLD / 'measurements/inputs'):
            require(digest(source) == expected, f'execution input changed: {source}')
    workers = execution['workers']
    require(len(workers) == len(names) and {w['id'] for w in workers} == set(names), 'worker union differs')
    for w in workers:
        name = w['id']
        require(w['status'] == 'complete' and w['samples'] == 156 and w['sha256'] == digest(paths[name]), 'worker result differs')
        require(Path(w['command'][-1]).resolve() == paths[name].resolve(), 'worker output path differs')
        require(w['driver_cleanup']['reaped'] and w['driver_cleanup']['exit_code'] == 0
                and w['temporary_removed'] and w['owned_servers_remaining'] == 0
                and w['server_cleanup'] and all(s['stopped'] for s in w['server_cleanup']), 'worker cleanup incomplete')
        require(digest(w['command'][0]) == raw[name]['provenance']['runner_sha256'], 'runner artifact differs')
    return receipt(path)


def load():
    paths = {n: (OLD if n.startswith('upstream') else HERE) / 'measurements' / n / 'results.json' for n in NAMES}
    raw = {n: read(p) for n, p in paths.items()}
    groups = {n: M.verify_points(d) for n, d in raw.items()}
    reference = raw['upstream-direct']
    inputs = {n: receipt(p) for n, p in paths.items()}
    for name, d in raw.items():
        if name in CONTROL_HASHES:
            require(digest(paths[name]) == CONTROL_HASHES[name], 'immutable upstream raw changed')
        require(d['implementation'] == name, 'implementation differs')
        require(set(groups[name]) == set(groups['upstream-direct']), '52-case catalog differs')
        require(M.oracle(d) == M.oracle(reference), 'logical requests/outputs/neighbor checks/length differ')
        require(d['expected_calls_per_trial'] == {'point_and_batch': 24, 'search': 28, 'population': 98}, 'call schedule differs')
        for field in ('fill_message_rows', 'keys', 'points', 'searches', 'snapshot', 'trace_sha256', 'values', 'verification'):
            require(d['workload'][field] == reference['workload'][field], f'workload differs: {field}')
        require(d['workload']['trace_sha256'] == TRACE, 'population trace differs')
        p = d['provenance']
        for field in ('pocketic_sha256', 'pocketic_version'):
            require(p[field] == reference['provenance'][field], f'runtime differs: {field}')
        for field in ('runner/src/bin/map-points.rs', 'protocol/src/search.rs'):
            require(p['runner_sources'][field] == reference['provenance']['runner_sources'][field], f'point/search source differs: {field}')
        artifact = p['artifact']
        require(digest(artifact['path']) == artifact['sha256'] and Path(artifact['path']).stat().st_size == artifact['bytes'], 'actual Wasm differs')
        require(artifact['target'] == ('wasm32' if name.startswith('upstream') else 'wasm64'), 'target differs')
        build_file = build_path(p['artifact_build']['path'])
        require(digest(build_file) == p['artifact_build']['sha256'], 'build receipt changed')
        build = read(build_file)
        require(build == p['artifact_build']['content'] and build['wasm_sha256'] == artifact['sha256'], 'build/Wasm binding differs')
        require(build['toolchain'] == reference['provenance']['artifact_build']['content']['toolchain'], 'compiler differs')
        if name.startswith('upstream'):
            require(build['ic-cdk'] == '0.20.3' and build['ic-stable-structures'] == '0.7.2', 'upstream versions differ')
        else:
            require(build['commit'] == COMMIT and build['source_manifest_sha256'] == digest(HERE / 'source-before.json'), 'current RSX identity differs')
        inputs[name]['artifact'] = receipt(artifact['path'])
        inputs[name]['build'] = receipt(build_file)
        require(sorted(p['trial'] for p in d['populations']) == [1, 2, 3], 'population trials differ')
        for pop in d['populations']:
            require(pop['trace_sha256'] == TRACE and len(pop['fill_samples']) == 98
                    and sum(s['operations'] for s in pop['fill_samples']) == 100000, 'population schedule differs')
            require(pop['memory'] == d['populations'][0]['memory'] and pop['empty_memory'] == d['populations'][0]['empty_memory'], 'population memory does not repeat')
        for case, samples in groups[name].items():
            require(all(s['memory_before'] == d['populations'][0]['memory'] for s in samples), f'population snapshot differs: {case}')
    inputs['new_execution'] = verify_execution(HERE / 'measurements/execution.json', NAMES[2:], paths, raw)
    inputs['upstream_execution'] = verify_execution(OLD / 'measurements/execution.json', NAMES[:2], paths, raw)
    inputs['build_execution'] = receipt(HERE / 'build-execution.json')
    inputs['source_manifest'] = receipt(HERE / 'source-before.json')
    inputs['matching_helper'] = receipt(HELPER)
    inputs['comparison_script'] = receipt(__file__)
    return raw, groups, inputs


def calculate(raw, groups, inputs):
    rows, detailed = [], []
    for case in sorted(groups[NAMES[0]]):
        sample = groups[NAMES[0]][case][0]
        row = {k: sample[k] for k in ('case', 'operation', 'operations', 'returned_rows', 'examined_rows')}
        detail = {'case': case, 'oracle': {k: v for k, v in M.oracle(raw[NAMES[0]])[(case, 1)].items() if k != 'trial'}, 'implementations': {}}
        for name in NAMES:
            samples = sorted(groups[name][case], key=lambda s: s['trial'])
            stats = {}
            for label, field in METRICS.items():
                values = [s[field] for s in samples]
                stats[label] = {'median': median(values), 'trials': values, 'spread': max(values) - min(values), 'exact_repetition': len(set(values)) == 1}
                row[f'{name}_{label}'] = stats[label]['median']
                row[f'{name}_{label}_trial_spread'] = stats[label]['spread']
                row[f'{name}_{label}_vs_direct'] = stats[label]['median'] / row[f'upstream-direct_{label}']
            memory = [{k: s[k] for k in ('memory_before', 'memory_after', 'memory_delta')} for s in samples]
            stats['memory_exact_repetition'] = all(m == memory[0] for m in memory)
            stats['memory_trials'] = memory
            row[f'{name}_memory_exact_repetition'] = stats['memory_exact_repetition']
            detail['implementations'][name] = stats
        rows.append(row)
        detailed.append(detail)
    overview = []
    for case, label in CASES:
        row = {'case': case, 'label': label}
        for name in NAMES:
            row[name] = {m: M.point_case_value(groups[name], case, field) for m, field in METRICS.items()}
            row[name]['body_vs_direct'] = row[name]['body'] / row[NAMES[0]]['body']
            row[name]['inner_vs_direct'] = row[name]['inner'] / row[NAMES[0]]['inner']
        overview.append(row)
    data = {'status': 'verified', 'rsx_commit': COMMIT, 'cases': 52, 'trials_per_case': 3,
            'samples_per_implementation': 156, 'trace_sha256': TRACE, 'inputs': inputs,
            'metric': {n: raw[n]['metric'] for n in NAMES},
            'ratio_definition': 'implementation median / upstream-direct median; smaller means fewer instructions',
            'position_distribution': 'Median of the per-position three-trial medians; finite 8-hit/4-miss/8-insert positions, not random percentiles.',
            'population_memory': {n: {k: raw[n]['populations'][0][k] for k in ('empty_memory', 'memory')} for n in NAMES},
            'overview': overview, 'comparisons': rows, 'cases_detail': detailed}
    return data, rows


def render(data):
    def num(n):
        return f'{n:,.0f}' if float(n).is_integer() else f'{n:,.1f}'
    def pair(r):
        return f"{num(r['body'])} / {num(r['inner'])}"
    def ratio(r):
        return f"{r['body_vs_direct']:.3f}× / {r['inner_vs_direct']:.3f}×"
    lines = ['# Current RSX Map versus frozen upstream stable BTreeMap', '',
        f"Current RSX `{COMMIT[:8]}` and upstream `ic-cdk 0.20.3` / `ic-stable-structures 0.7.2`: the same 100,000-entry shuffled population, all 52 logical requests/results and three trials per implementation. Current RSX measurements are fresh; upstream controls are reused unchanged. [Full 52-case CSV](comparison.csv) and [JSON with trial counters, exact oracles and memory snapshots](comparison.json).", '',
        '**Cells are body / inner instructions.** Ratio columns divide RSX by upstream direct, so below 1× means fewer instructions. Hit, miss and single-insert rows are medians across the stated finite positions, after taking each position’s three-trial median. Other rows are one call; insert-32 rows time the entire batch.', '',
        '| Workload at 100k entries | Upstream direct | Upstream managed | RSX retained | Ratio to direct | RSX stable | Ratio to direct |',
        '|---|---:|---:|---:|---:|---:|---:|']
    for row in data['overview']:
        lines.append(f"| {row['label']} | {pair(row[NAMES[0]])} | {pair(row[NAMES[1]])} | {pair(row[NAMES[2]])} | {ratio(row[NAMES[2]])} | {pair(row[NAMES[3]])} | {ratio(row[NAMES[3]])} |")
    nonrepeat = sum(not stats[m]['exact_repetition'] for d in data['cases_detail'] for stats in d['implementations'].values() for m in METRICS)
    memory_nonrepeat = sum(not stats['memory_exact_repetition'] for d in data['cases_detail'] for stats in d['implementations'].values())
    lines += ['', f'All 208 case/implementation combinations have three trials: {nonrepeat} body/inner series and {memory_nonrepeat} committed-memory series vary across trials. Population snapshots also repeat exactly. Each call restores the same verified population; this does not establish cold host-cache behavior.', '',
        'The middle seek uses the existing `between-halves` bound (`lower = 99,999`), returning 32 or 128 rows from the high-key half. Predicate middle/last/miss examines 50,001 / 100,000 / 100,000 rows. The historical split-candidate key 651 remains separate from the eight-position insertion median; it does not imply equivalent tree shapes. Every other bound, tail insert and first predicate is in the complete tables.', '',
        'Committed capacities in bytes after population (with empty-canister total for context):', '',
        '| Implementation | Wasm capacity | Stable capacity | Total | Empty total | Population capacity growth |',
        '|---|---:|---:|---:|---:|---:|']
    for name in NAMES:
        pop = data['population_memory'][name]
        m, empty = pop['memory'], pop['empty_memory']
        values = [m['wasm_capacity_bytes'], m['stable_capacity_bytes'], m['total_capacity_bytes'], empty['total_capacity_bytes'], m['total_capacity_bytes'] - empty['total_capacity_bytes']]
        lines.append('| ' + name + ' | ' + ' | '.join(num(v) for v in values) + ' |')
    lines += ['', 'Capacity is reserved linear/stable memory, not live payload bytes or peak allocator traffic. RSX’s Wasm reservation includes its larger configured initial memory. Internal Store allocation counters and upstream map-region counters are preserved in JSON; their meanings differ, so they are not added or treated as equivalent live-memory measures.', '',
        'Body includes RSX root-scope entry/exit and ownership machinery, or upstream thread-local map access. Inner measures the respective scoped collection/public BTreeMap operation. Both exclude Candid decode/reply and host snapshot/verification work; neither is the whole billed IC-call cost. Read workloads execute inside updates, not query benchmarks. Both builds use the same Rust compiler and PocketIC 16 binary, but upstream is wasm32 and RSX wasm64. Direct upstream puts BTreeMap directly in stable memory; managed upstream adds its MemoryManager. These are deployed-stack comparisons, not isolated algorithm or pointer-width effects.', '',
        'Predicate-find is logically matched but materializes values differently: upstream LazyEntry reads a value only for the matching row, whereas the RSX pair cursor decodes every visited value. An upstream miss reads no value payloads. This fixture measures point lookup, fresh insertion and search/iteration; it contains no overwrite, removal or clear workloads and supports no universal speed claim.', '',
        'Exact inputs and provenance:', '', '| Input | SHA-256 |', '|---|---|']
    for name, entry in data['inputs'].items():
        path = ROOT / entry['path']
        lines.append(f"| [{name}]({os.path.relpath(path, HERE)}) | `{entry['sha256']}` |")
    lines += ['', '[Frozen upstream methodology](../../2026-10-16-upstream-map-comparison.md). Actual Wasm/build receipt hashes are retained beside each input in comparison.json; independent numeric and source audit is separate from this calculation.', '']
    return '\n'.join(lines)


def main():
    outputs = [HERE / f for f in ('comparison.json', 'comparison.csv', 'report.md')]
    require(not any(p.exists() for p in outputs), 'outputs must be new; do not overwrite frozen evidence')
    raw, groups, inputs = load()
    data, rows = calculate(raw, groups, inputs)
    content = render(data)
    with outputs[0].open('x') as f:
        json.dump(data, f, indent=2, sort_keys=True)
        f.write('\n')
    with outputs[1].open('x', newline='') as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    with outputs[2].open('x') as f:
        f.write(content)
    for path in outputs:
        print(f'{path.relative_to(ROOT)} {digest(path)}')


if __name__ == '__main__':
    main()
