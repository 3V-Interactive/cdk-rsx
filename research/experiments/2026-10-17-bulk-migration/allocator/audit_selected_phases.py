#!/usr/bin/env python3
"""Read-only source, process, artifact and interface checks for selected08c."""
import hashlib
import json
from pathlib import Path
import re

ROOT = Path('/srv/shared/code/icrustmem')
OUT = ROOT / 'research/artifacts/2026-10-18-bulk-migration'
SDK = '08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215'
inputs = {}


def read(path):
    data = path.read_bytes()
    inputs[str(path.relative_to(ROOT))] = hashlib.sha256(data).hexdigest()
    return data


def digest(path):
    return hashlib.sha256(read(path)).hexdigest()


def load(path):
    return json.loads(read(path))


pin = OUT / 'selected-sdk.sha256'
assert digest(pin) == SDK
sdk_files = dict(line.split('  ', 1)[::-1] for line in read(pin).decode().splitlines())
assert len(sdk_files) == 361
for name, want in sdk_files.items():
    assert digest(ROOT / 'ver1' / name) == want, name
folder = OUT / 'selected-qualification'
phases = {}
for phase in ('native', 'memory', 'raw', 'collections', 'apps'):
    receipt = load(folder / (phase + '.json'))
    assert receipt['phase'] == phase and receipt['exit_code'] == 0
    assert receipt['source_unchanged'] and receipt['source_files'] == 361
    assert receipt['source_inventory_sha256'] == SDK
    assert digest(folder / (phase + '-source-before.sha256')) == digest(folder / (phase + '-source-after.sha256')) == SDK
    assert digest(folder / (phase + '.sh')) == receipt['script_sha256']
    assert digest(folder / (phase + '.log')) == receipt['log_sha256']
    process = load(folder / (phase + '-processes.json'))
    assert process['returncode'] == 0 and not process['remaining_owned_descendants']
    phases[phase] = {'exit_code': 0, 'source_guard': SDK, 'remaining_owned_descendants': 0}
    if phase == 'native':
        rows = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', read(folder / 'native.log').decode())
        assert len(rows) == receipt['rust_suites'] == 262
        assert sum(int(r[0]) for r in rows) == receipt['rust_test_executions'] == 1388
        assert sum(int(r[1]) for r in rows) == 0 and sum(int(r[2]) for r in rows) == receipt['ignored'] == 3
        phases[phase].update(rust_executions=1388, suites=262, ignored=3)

canonical = folder / 'canonical'
inventory = load(canonical / 'inventory.json')
for name, want in inventory.items():
    path = canonical / name
    assert path.stat().st_size == want['bytes'] and digest(path) == want['sha256']
assert digest(canonical / 'source-before-build.sha256') == digest(canonical / 'source-after-build.sha256') == SDK
apps = load(folder / 'apps-report.json')
assert apps['source_manifest_sha256'] == SDK and apps['provenance_checked_before_execution_and_report']
assert apps['server'] == 'pocket-ic-server 16.0.0'
assert len(apps['artifact_inspection']) == 10
for app in apps['apps']:
    assert app['installed'] and app['all_updates_guard_before_decode']
    assert app['upgrade'].startswith('wasm_memory_persistence=keep; build_revision 1 -> 2;')
    for revision in ('v1', 'v2'):
        name = app['app'] + '-' + revision
        assert digest(canonical / (name + '.wasm')) == app['artifacts'][revision]['sha256']
        assert digest(canonical / (name + '.did')) == app['artifacts']['did_' + revision + '_sha256']

standalone = folder / 'standalone'
report = load(standalone / 'report.json')
assert report['provenance_checked_before_execution_and_report'] and report['server'] == 'pocket-ic-server 16.0.0'
assert len(report['artifacts']) == 4
assert digest(standalone / 'source-before-build.sha256') == digest(standalone / 'source-after-build.sha256') == report['source_manifest_sha256']
standalone_sources = dict(line.split('  ', 1)[::-1] for line in read(standalone / 'source-before-build.sha256').decode().splitlines())
assert {('ver1/' + k, v) for k, v in sdk_files.items()} <= standalone_sources.items()
for name, want in standalone_sources.items():
    assert digest(ROOT / name) == want
for artifact in report['artifacts']:
    name = artifact['name']
    assert artifact['exact_did_and_public_exports']
    assert digest(standalone / (name + '.wasm')) == artifact['sha256']
    assert digest(standalone / (name + '.did')) == artifact['did_sha256']
    assert digest(standalone / (name + '.SHA256SUMS')) == artifact['artifact_manifest_sha256']

previous = ROOT / 'research/experiments/2026-10-17-trial-fixes/cleanup/final-format10/artifacts'
interfaces = []
for kind, here in (('canonical', canonical), ('standalone', standalone)):
    for path in sorted(here.glob('*.did')):
        old = previous / kind / path.name
        assert read(path) == read(old), path.name
        interfaces.append({'kind': kind, 'name': path.name, 'sha256': digest(path), 'previous_sha256': digest(old), 'exact': True})
assert len(interfaces) == 14

collections = folder / 'new-collections'
execution = load(collections / 'execution.json')
assert execution['status'] == 'complete' and len(execution['workers']) == 10
for worker in execution['workers']:
    assert worker['status'] == 'complete' and worker['exit_code'] == 0
    assert worker['driver_cleanup']['reaped'] and worker['temporary_removed']
    assert worker['remaining_owned_servers'] == 0 and all(s['stopped'] for s in worker['server_cleanup'])
    assert digest(collections / (worker['label'] + '.json')) == worker['report_sha256']
assert load(folder / 'raw-lifetimes-report.json')['both_placements_restored']
assert load(folder / 'memory-demo-report.json')['provenance_checked_before_execution_and_report']
packet = load(OUT / 'qualification.json')
assert packet['status'] == 'passed' and packet['selected_sdk_inventory_sha256'] == SDK
assert packet['selected_sdk_inputs'] == 361 and packet['rust_test_executions'] == 1388
assert packet['rust_suites'] == 262 and packet['ignored_examples'] == 3
assert {p['phase'] for p in packet['phases']} == set(phases)
for phase in packet['phases']:
    for field in ('receipt', 'processes'):
        reference = phase[field]
        path = ROOT / reference['path']
        assert path.stat().st_size == reference['bytes'] and digest(path) == reference['sha256']
assert len(packet['fresh_correctness_wasms']) == 30
assert len({w['path'] for w in packet['fresh_correctness_wasms']}) == 30
for wasm in packet['fresh_correctness_wasms']:
    path = ROOT / wasm['path']
    assert path.stat().st_size == wasm['bytes'] and digest(path) == wasm['sha256']
print(json.dumps({'status': 'pass', 'sdk_inventory': SDK, 'sdk_files': 361, 'phases': phases, 'canonical_artifact_inventory_exact': len(inventory), 'actual_application_wasms_verified': 14, 'final_packet_actual_correctness_wasms_verified': 30, 'previous_frozen_interfaces_exact': interfaces, 'standalone_extended_guard_contains_selected_sdk': True, 'new_collection_workers_complete_and_cleaned': 10, 'scope': 'selected source and behavior/interface qualification; not a performance comparison', 'input_sha256': inputs}, indent=2))
