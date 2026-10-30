#!/usr/bin/env python3
"""Read-only receipt/source verification; does not execute IC fixtures."""
import hashlib
import json
import os
import re
from pathlib import Path

BASE = Path('/srv/shared/code/newstack/research/experiments/2026-10-30-tripwire-round3')
REVIEW = BASE / 'review'
QUAL = BASE / 'final-qualification'
SOURCE = Path('/srv/shared/code/newstack/playground/tripwire-r3-20261030/combined')

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def read(p):
    return json.loads(p.read_text())

q = read(QUAL / 'qualification.json')
before = read(QUAL / 'inputs-before.json')
after = read(QUAL / 'inputs-after.json')
snapshot = read(BASE / 'combined/source-before.json')
assert q['factory'] == before['factory'] == after['factory'] == snapshot['factory']
assert q['sdk'] == before['sdk'] == after['sdk'] == snapshot['sdk']
assert q['source_sha256'] == before['source_sha256'] == after['source_sha256'] == snapshot['source_sha256']
assert q['source_unchanged'] and q['generated_host_runtime_unchanged'] and q['fixture_files_unchanged']
assert before['generated_host_runtime'] == after['generated_host_runtime']
assert before['fixtures'] == after['fixtures']
records = []
for row in snapshot['files']:
    root = SOURCE if row['repository'] == 'factory' else SOURCE / 'cdk-rsx'
    path = root / row['path']
    content = os.readlink(path).encode() if path.is_symlink() else path.read_bytes()
    actual = hashlib.sha256(content).hexdigest()
    assert actual == row['sha256'], str(path)
    records.append({**row, 'sha256': actual})
source_sha = hashlib.sha256(json.dumps(records, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
assert source_sha == snapshot['source_sha256']
for row in before['generated_host_runtime'] + before['fixtures']:
    assert digest(SOURCE / row['path']) == row['sha256'], row['path']

life = read(QUAL / 'fourcans-lifecycle/result.json')
callback = read(QUAL / 'callback-safety/actual-ic.json')
traps = read(QUAL / 'callback-safety/callback-trap-logs.json')
commands = {}
for name in ['fourcans_lifecycle', 'callback_safety']:
    command = read(QUAL / q[name]['command_receipt'])
    assert command['exit'] == q[name]['exit'] == 0
    assert command['artifact_sha256'] == q[name]['artifact_sha256']
    commands[name] = {'path': q[name]['command_receipt'], 'sha256': digest(QUAL / q[name]['command_receipt']), 'exit': command['exit'], 'artifact_sha256': command['artifact_sha256']}
assert digest(QUAL / 'fourcans-lifecycle/result.json') == q['fourcans_lifecycle']['result_sha256']
assert digest(QUAL / 'callback-safety/actual-ic.json') == q['callback_safety']['result_sha256']
assert digest(QUAL / 'callback-safety/callback-trap-logs.json') == q['callback_safety']['trap_log_sha256']
assert len(life['checks']) == 5 and all(v is True for v in life['checks'].values())
assert life['checks'] == q['fourcans_lifecycle']['checks']
assert life['wasm_sha256'] == q['fourcans_lifecycle']['artifact_sha256']
assert len(callback['checks']) == q['callback_safety']['checks'] == 15
assert callback['source_commit'] == q['factory']
assert callback['wasm_sha256'] == q['callback_safety']['artifact_sha256']
assert callback['wasm_sha256'] != life['wasm_sha256']
assert traps['counts'] == q['callback_safety']['trap_counts']
assert sorted(traps['counts'].values()) == [1, 1, 2]
for text, count in traps['counts'].items():
    assert sum(text in row['text'] for row in traps['logs']) == count
assert digest(SOURCE / 'rrt/tools/fourcans-lifecycle.mjs') == life['script_sha256']
assert digest(SOURCE / 'rrt/tools/callback-safety.mjs') == callback['runner_sha256']
assert digest(SOURCE / 'rrt/tools/callback-safety-logs.mjs') == traps['collector_sha256']
cb_manifest = read(QUAL / 'callback-build/manifest.json')
assert cb_manifest['wasmSha256'] == callback['wasm_sha256']
assert cb_manifest['commit'] == q['factory']
assert cb_manifest['sourceUnchangedDuringBuild'] is True
for row in cb_manifest['outputs']:
    p = Path(row['path'])
    assert p.stat().st_size == row['bytes'] and digest(p) == row['sha256'], str(p)
assert callback['server']['sha256'] == before['server_sha256']
assert digest(Path(callback['server']['path'])) == before['server_sha256']
native = read(BASE / 'combined/native-receipt.json')
assert native['factory'] == q['factory'] and native['sdk'] == q['sdk']
assert native['source_sha256'] == source_sha and native['source_unchanged']
for suite in native['tests']:
    log = BASE / 'combined' / (suite['name'] + '.log')
    assert digest(log) == suite['log_sha256']
    assert suite['exit'] == suite['failed'] == 0
    summaries = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', log.read_text())
    assert summaries
    assert sum(int(v[0]) for v in summaries) == suite['passed']
    assert sum(int(v[1]) for v in summaries) == 0
    assert sum(int(v[2]) for v in summaries) == suite['ignored']
assert sum(s['passed'] for s in native['tests']) == native['tests_passed'] == 186

out = {
    'status': 'PASS',
    'scope': 'Independent read-only hash/source/receipt review of already executed actual IC qualification; no fixture or server executed by this reviewer.',
    'factory': q['factory'], 'sdk': q['sdk'],
    'source_sha256': source_sha, 'checked_materialized_source_files': len(records),
    'source_counts': snapshot['counts'], 'checked_generated_host_runtime_files': len(before['generated_host_runtime']),
    'checked_fixture_files': len(before['fixtures']),
    'qualification_sha256': digest(QUAL / 'qualification.json'),
    'commands': commands,
    'fourcans_lifecycle': {'checks': life['checks'], 'result_sha256': digest(QUAL / 'fourcans-lifecycle/result.json'), 'artifact_sha256': life['wasm_sha256'], 'scope': 'Actual lifecycle on selected Heavy image, including same-image drained KEEP and pending-work rejection/resumption. Does not qualify old compiler-class cross-KEEP.'},
    'callback_safety': {'checks': callback['checks'], 'trap_counts': traps['counts'], 'result_sha256': digest(QUAL / 'callback-safety/actual-ic.json'), 'trap_logs_sha256': digest(QUAL / 'callback-safety/callback-trap-logs.json'), 'artifact_sha256': callback['wasm_sha256'], 'checked_outputs': len(cb_manifest['outputs']), 'scope': callback['scope'], 'separate_image_from_heavy': True},
    'server_sha256': before['server_sha256'],
    'combined_native': {'receipt_sha256': digest(BASE / 'combined/native-receipt.json'), 'checked_logs': len(native['tests']), 'passed': native['tests_passed'], 'ignored': native['tests_ignored'], 'scope': native['scope']},
    'no_fixture_performance_transfer': True,
    'compiler_class_scope': 'Receive and combined share a38fcd69…; control and state-only share 5f69e9fc…. SCALAR_OFFSETS changes the tooling fingerprint. Saved old class rejection is preserved; no alias or waiver. This prototype uses fresh installs.'
}
(REVIEW / 'final-qualification-review.json').write_text(json.dumps(out, indent=2) + '\n')
print(json.dumps({'status': out['status'], 'source_files': len(records), 'generated_files': len(before['generated_host_runtime']), 'fixture_files': len(before['fixtures']), 'callback_outputs': len(cb_manifest['outputs']), 'lifecycle_checks': len(life['checks']), 'callback_checks': len(callback['checks']), 'trap_counts': traps['counts']}, indent=2))
