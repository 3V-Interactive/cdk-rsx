#!/usr/bin/env python3
"""Verify the final receipts without invoking Cargo or changing SDK sources."""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess

lane = Path(__file__).resolve().parent
repo = lane.parents[3]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_text())


global_path = lane / 'probe-sdk-source-frozen.json'
frozen = read(global_path)
integration_path = lane.parent / 'source-frozen.json'
integration = read(integration_path)
candidate = read(lane / 'candidate-full-class/global-source-frozen.json')
object_path = 'ver1/crates/cdk-rsx-store/src/object.rs'
harness_paths = {
    'ver1/tests/apps/src/main.rs',
    'ver1/tests/apps/src/bin/standalone.rs',
    'ver1/tests/fixtures/standalone-app/Cargo.lock',
}
assert frozen['sdk_source_id'] == '9733065657ddbec82da983f4428b923c26a28f5d5040963866960739fbc8b48f'
assert candidate['sdk_source_id'] == 'c543fe4022076d9a1391dbbe81af0dd9ab0196445d824eb1c6f248ff74a1ba9c'
for rel, expected in frozen['files'].items():
    if rel not in harness_paths:
        assert digest(repo / rel) == expected, rel
for rel, expected in integration['files'].items():
    assert digest(repo / rel) == expected, rel
integration_deltas = {p for p, h in integration['files'].items() if frozen['files'].get(p) != h}
assert integration_deltas <= harness_paths, integration_deltas
assert [p for p, h in frozen['files'].items() if candidate['files'].get(p) != h] == [object_path]

snapshot_manifest = read(lane / 'sdk-source-freeze.json')
snapshot = Path(snapshot_manifest['snapshot'])
differences = []
for record in snapshot_manifest['current_source_files']:
    rel = record['path']
    if (snapshot / rel).read_bytes() != (repo / rel).read_bytes():
        differences.append(rel)
assert object_path in differences
assert set(differences) - {object_path} <= harness_paths, differences
assert digest(snapshot / object_path) == snapshot_manifest['old_object_sha256']
assert (snapshot / object_path).read_bytes() == (lane / 'old-object.rs').read_bytes()
for path in (lane / 'probe/src').rglob('*.rs'):
    rel = path.relative_to(lane / 'probe')
    assert path.read_bytes() == (lane / 'control-probe' / rel).read_bytes(), rel
assert (lane / 'probe/Cargo.lock').read_bytes() == (lane / 'control-probe/Cargo.lock').read_bytes()

old = read(lane / 'results.json')
final = read(lane / 'final-current-results.json')
assert old['status'] == final['status'] == 'passed'
assert old['sample_count'] == 732 and final['sample_count'] == 366
assert len(final['correctness']) == 21
for receipt in [old, final]:
    assert receipt['server_reaped']
    assert not Path('/proc', str(receipt['server_pid'])).exists()
assert old['server_sha256'] == final['server_sha256']

artifacts = {}
for mode in ['control', 'current']:
    directory = lane / 'artifacts' / mode
    sums = directory / 'trial-fixes-ic-runtime-probe.SHA256SUMS'
    for line in sums.read_text().splitlines():
        expected, filename = line.split(maxsplit=1)
        assert digest(directory / filename.lstrip('*')) == expected, filename
    build = read(directory / 'trial-fixes-ic-runtime-probe.build.json')
    wasm = directory / 'trial-fixes-ic-runtime-probe.wasm'
    receipt = next(v for v in (old if mode == 'control' else final)['artifacts'] if v['mode'] == mode)
    assert receipt['sha256'] == digest(wasm)
    assert receipt['bytes'] == wasm.stat().st_size
    artifacts[mode] = {'prepared_sha256': digest(wasm), 'bytes': wasm.stat().st_size, 'build': build}
assert artifacts['control']['prepared_sha256'] == '04f94021c219fa2ecd72e41683da5c4eeb3c2efce49cfd4072ce9b6b19e0b879'
for field in ['package', 'library', 'target', 'toolchain', 'features', 'feature_options', 'profile', 'cargo_profile', 'rustflags', 'wasm_tool_sha256']:
    assert artifacts['control']['build'][field] == artifacts['current']['build'][field], field
assert (lane / 'artifacts/control/trial-fixes-ic-runtime-probe.did').read_bytes() == (lane / 'artifacts/current/trial-fixes-ic-runtime-probe.did').read_bytes()

fd = read(lane / 'final-current-inherited-fds.json')
compiler_events = []
compiler_observations = []
prepare_events = []
for event in fd['events']:
    argv = event['argv']
    if event['executable'].endswith('/rustc') and '--crate-name' in argv and argv[argv.index('--crate-name') + 1] == 'trial_fixes_ic_runtime_probe':
        observation = {'pid': event['pid'], 'target': argv[argv.index('--target') + 1], 'gates': event['gates']}
        compiler_observations.append(observation)
        if len(event['gates']) >= 2:
            compiler_events.append(observation)
    if event['executable'].endswith('/cdk-rsx-wasm') and 'prepare' in argv:
        assert len(event['gates']) >= 2
        prepare_events.append(event)
assert {v['target'] for v in compiler_events} >= {'x86_64-unknown-linux-gnu', 'wasm64-unknown-unknown'}
assert prepare_events

shutil.copy2(integration_path, lane / 'final-global-source-frozen.json')
shutil.copy2(repo / object_path, lane / 'final-object.rs')
(lane / 'final-object-only.patch').write_bytes(subprocess.check_output(['git', 'diff', '976a31e317b35953af70900d293b7ef6d938d47f', '--', object_path], cwd=repo))
sources = {}
for directory in ['probe', 'control-probe', 'runner']:
    for path in (lane / directory).rglob('*'):
        if path.is_file() and (path.suffix == '.rs' or path.name in ['Cargo.toml', 'Cargo.lock']):
            sources[str(path.relative_to(lane))] = digest(path)
report = {
    'status': 'passed',
    'final_sdk_source_id': frozen['sdk_source_id'],
    'candidate_sdk_source_id': candidate['sdk_source_id'],
    'integration_source_id': integration['sdk_source_id'],
    'global_source_files_verified': len(integration['files']),
    'probe_freeze_files_verified_unchanged': len(frozen['files']) - len(harness_paths),
    'later_uncompiled_harness_deltas': sorted(integration_deltas),
    'snapshot_source_files_verified': len(snapshot_manifest['current_source_files']),
    'only_sdk_source_difference_control_to_current': [object_path],
    'snapshot_other_differences_not_compiler_inputs': sorted(set(differences) - {object_path}),
    'old_object_sha256': digest(snapshot / object_path),
    'candidate_object_sha256': snapshot_manifest['current_object_sha256'],
    'final_object_sha256': digest(repo / object_path),
    'probe_control_rust_identical': True,
    'probe_control_lockfiles_identical': True,
    'candid_identical': True,
    'artifacts': artifacts,
    'server_sha256': final['server_sha256'],
    'server_reaped': True,
    'instruction_configuration': {
        'subnet': 'application', 'setting': 'Production (client default; not Benchmarking)',
        'pinned_packaging_source_revision': 'fc21803c3c3a8dd452b3b58b959751c41fecb89c',
        'binary_build_revision_independently_verified': False,
        'update_message': 40_000_000_000, 'query_message': 5_000_000_000,
        'update_slice': 2_000_000_000, 'install_message': 300_000_000_000, 'install_slice': 2_000_000_000,
        'source': '../../2026-10-17-trial-investigation/ic-runtime/source/rs/config/src/subnet_config.rs',
    },
    'measurement_provenance': {
        'final_current': {'receipt': 'final-current-results.json', 'fresh_samples': 366, 'semantic_checks': 21},
        'unchanged_control': {'receipt': 'results.json', 'reused_samples': 366},
        'candidate_full_class': {'receipt': 'candidate-full-class/results.json', 'samples': 732},
        'counter_boundaries': ['before root scope', 'first instruction inside closure', 'after service work inside closure', 'after scope finalization and Store return'],
    },
    'build_environment': {'locked': True, 'offline': True, 'jobs': 3, 'incremental': False, 'shared_outer_lock': 'ver1/tmp/trial-fixes-build.lock'},
    'actual_compiler_fd_events': compiler_events,
    'all_actual_compiler_fd_observations': compiler_observations,
    'fd_observation_limit': 'Non-atomic /proc snapshots prove observed inheritance, not continuous descriptor lifetime. One later native compiler snapshot lists only destination FD; relation to writer completion was not observed.',
    'actual_prepare_fd_events': prepare_events,
    'fixture_source_sha256': sources,
    'receipt_sha256': {name: digest(lane / name) for name in ['results.json', 'final-current-results.json', 'analysis.json', 'summary.csv', 'comparison.csv', 'final-current-inherited-fds.json']},
    'harness_corrections': ['Decode maintenance return as Candid argument tuple; preserve failed first log.', 'Observe Cargo worker-thread children as well as main-thread children; preserve earlier traces.'],
}
(lane / 'qualification.json').write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps({k: v for k, v in report.items() if k in ['status', 'final_sdk_source_id', 'global_source_files_verified', 'only_sdk_source_difference_control_to_current', 'server_reaped']}, indent=2))
