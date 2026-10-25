#!/usr/bin/env python3
"""Independently recount the selected isolated Hash gate without editing it."""
import collections
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path('/srv/shared/code/icrustmem')
LANE = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT
HERE = LANE / 'research/experiments/2026-10-17-bulk-migration/hash'
OUT = HERE / 'evidence'
BASE = '1eadee26811bbee62521ae24abee52154adda695'
FINAL = '1c4f90aae6c602d7cf6060ce4b9767a3b799ab2b'
FULL_RUNNER_COMMIT = '46ed1c1dd97950928582508598aa6860640834b4'
inputs = {}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    data = path.read_bytes()
    inputs[str(path.relative_to(LANE))] = sha(data)
    return data


def original(path):
    return read(path) if path.exists() else gzip.decompress(read(Path(str(path) + '.gz')))


def load(path):
    return json.loads(original(path))


def runtime(inventory):
    return {k: v for k, v in inventory.items() if k.startswith('ver1/crates/') and ('/src/' in k or k.endswith('Cargo.toml'))}


archive = load(OUT / 'archive-manifest.json')
for row in archive:
    data = read(OUT / row['compressed'])
    decoded = gzip.decompress(data)
    assert len(data) == row['compressed_bytes'] and sha(data) == row['compressed_sha256']
    assert len(decoded) == row['original_bytes'] and sha(decoded) == row['original_sha256']
frozen = load(OUT / 'freeze-1c4f90a.json')
assert frozen['sdk_runtime_commit'] == FINAL and len(frozen['runtime_inventory']) == 123
for path, digest in frozen['runtime_inventory'].items():
    assert sha(subprocess.check_output(['git', 'show', FINAL + ':' + path], cwd=ROOT)) == digest
attribution = load(OUT / 'final-attribution.json')
assert attribution['candidate_sdk'] == FINAL and attribution['baseline_sdk'] == BASE
assert len(attribution['changed_runtime_files']) == 6
wasms = []
for label in ('v1', 'baseline', 'candidate-ordinary', 'candidate-fail-ordinary', 'wide-control-ordinary', 'wide-grouped-ordinary'):
    folder = OUT / 'artifacts' / label
    expected = attribution['artifacts'][label]
    sources = load(folder / 'sources.json')
    assert sha(read(folder / 'sources.json')) == expected['sources_sha256']
    build = load(folder / 'hash.build.json')
    log = original(folder / 'build.log')
    assert sha(log) == expected['build_log_sha256']
    assert sha(read(folder / 'hash.did')) == expected['did_sha256']
    assert sources and runtime(sources) == expected['runtime_inventory']
    assert log.count(('Compiling ' + build['package'] + ' ').encode()) == 2
    assert b'PASS: typed Candid metadata matches' in log
    memory_profile = load(folder / 'hash.memory.json')
    assert memory_profile == expected['memory_profile']
    assert memory_profile['memory64'] and memory_profile['pointer_width'] == 64
    assert memory_profile['stack_bytes'] == 1048576
    if label in ('v1', 'baseline'):
        for path, digest in runtime(sources).items():
            assert sha(subprocess.check_output(['git', 'show', BASE + ':' + path], cwd=ROOT)) == digest
    else:
        assert runtime(sources) == frozen['runtime_inventory']
    wasm = folder / 'hash.wasm'
    if wasm.exists():
        assert sha(read(wasm)) == expected['wasm_sha256']
        wasms.append(label)
fixture = str(HERE.relative_to(LANE) / 'canister') + '/'
fixtures = [{k: v for k, v in load(OUT / 'artifacts' / label / 'sources.json').items() if k.startswith(fixture)} for label in ('v1', 'baseline', 'candidate-ordinary')]
assert fixtures[0] and fixtures[0] == fixtures[1] == fixtures[2]

raw_bytes = original(OUT / 'full-ordinary/ic.json')
raw = json.loads(raw_bytes)
qualification = load(OUT / 'qualification.json')
assert sha(raw_bytes) == qualification['full_report_sha256']
assert raw['status'] == 'complete' and len(raw['cases']) == 480
assert raw['pocket_ic_version'] == 'pocket-ic-server 16.0.0'
assert raw['pocket_ic_sha256'] == '69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792'
runner_path = str(HERE.relative_to(LANE) / 'runner/src/main.rs')
runner_archive = Path(__file__).resolve().parent / 'evidence/hash-full-runner.rs.gz'
runner = gzip.decompress(runner_archive.read_bytes())
assert sha(runner) == raw['runner_source_sha256']
inputs['frozen-runner:' + FULL_RUNNER_COMMIT + ':' + runner_path] = sha(runner)
pairs = {}
for row in raw['cases']:
    assert row['verification_all_entries']
    key = tuple(row[k] for k in ('path', 'placement', 'kind', 'population', 'trial'))
    pair = pairs.setdefault(key, {})
    assert row['variant'] not in pair
    pair[row['variant']] = row
assert len(pairs) == 240
cohorts = {key[1:] for key in pairs}
assert len(cohorts) == 120
assert all({key[0] for key in pairs if key[1:] == cohort} == {'migration', 'fresh'} for cohort in cohorts)
measurements = []
memory = []
for key, pair in pairs.items():
    assert set(pair) == {'baseline', 'candidate'}
    b, c = pair['baseline'], pair['candidate']
    def emit(mode, operation, bv, cv):
        measurements.append(dict(zip(('path', 'placement', 'kind', 'population', 'trial'), key)) | {'mode': mode, 'operation': operation, 'baseline': int(bv), 'candidate': int(cv), 'delta': int(cv) - int(bv)})
    if key[0] == 'migration':
        emit('prefix', 'bind_prefix', b['upgrade']['bind_instruction_prefix'], c['upgrade']['bind_instruction_prefix'])
        emit('cycles', 'charged_cycles', b['upgrade']['charged_cycles'], c['upgrade']['charged_cycles'])
        memory.append(b['upgrade']['memory_after'] == c['upgrade']['memory_after'])
    else:
        emit('build', 'total', b['build']['body_instruction_sum'], c['build']['body_instruction_sum'])
        memory.append(b['memory_after_build'] == c['memory_after_build'])
    assert len(b['operations']) == len(c['operations'])
    for rb, rc in zip(b['operations'], c['operations']):
        assert rb['repeat'] == rc['repeat']
        for group in ('reads', 'mutations', 'batches'):
            def keyed(values):
                out = {(v.get('mode'), v['operation'], v.get('count', 0)): v for v in values}
                assert len(out) == len(values)
                return out
            bs, cs = keyed(rb[group]), keyed(rc[group])
            assert bs.keys() == cs.keys()
            for op, ob in bs.items():
                oc = cs[op]
                emit(group, str(op), ob['body_instructions'], oc['body_instructions'])
                if group == 'reads':
                    assert ob['answer'] == oc['answer']
                else:
                    memory.append(ob['memory'] == oc['memory'])
shard_cases = []
for shard in raw['shards']:
    folder = OUT / ('full-ordinary-shard-' + str(shard['index']))
    data = original(folder / 'ic.json')
    execution_bytes = read(folder / 'execution.json')
    execution = json.loads(execution_bytes)
    assert sha(data) == shard['report_sha256'] and sha(execution_bytes) == shard['execution_sha256']
    assert execution['status'] == 'complete' and execution['exit_code'] == 0
    assert execution['driver_cleanup']['reaped'] and execution['temporary_removed']
    assert execution['remaining_owned_servers'] == 0 and all(s['stopped'] for s in execution['server_cleanup'])
    assert execution['runner_sha256'] == raw['runner_binary_sha256']
    selected = json.loads(data)
    assert selected['status'] == 'complete' and selected['artifacts'] == raw['artifacts']
    assert selected['runner_source_sha256'] == raw['runner_source_sha256']
    shard_cases.extend(selected['cases'])
assert sorted(json.dumps(r, sort_keys=True) for r in shard_cases) == sorted(json.dumps(r, sort_keys=True) for r in raw['cases'])
assert len(measurements) == 6552 and len(memory) == 4080 and all(memory)
groups = {}
for mode in ('prefix', 'cycles', 'build', 'reads', 'mutations', 'batches'):
    rows = [r for r in measurements if r['mode'] == mode]
    positive = [r for r in rows if r['delta'] > 0]
    groups[mode] = {'samples': len(rows), 'lower': sum(r['delta'] < 0 for r in rows), 'equal': sum(r['delta'] == 0 for r in rows), 'higher': len(positive), 'maximum_increase': max((r['delta'] for r in positive), default=0), 'maximum_increase_percent': max((r['delta'] / r['baseline'] * 100 for r in positive), default=0)}
assert groups['prefix']['lower'] == 120 and groups['cycles']['higher'] == 10
assert groups['reads']['equal'] == 2352
assert groups['mutations']['higher'] == 240 and groups['mutations']['maximum_increase'] == 6
assert groups['batches']['higher'] == 144 and groups['build']['higher'] == 18
print(json.dumps({'status': 'pass', 'sdk': FINAL, 'scope': 'isolated Hash component; not integrated SDK or complete-install instruction measurement', 'rows': 480, 'source_cohorts': 120, 'paired_paths': 240, 'measurements': 6552, 'memory_equal': 4080, 'archive_records_exact': len(archive), 'actual_wasms_available_and_hashed': wasms, 'source_fixture_and_build_attribution': 'pass', 'shard_execution_cleanup': '8 complete, drivers reaped, servers stopped, no owned server/temp remainder', 'groups': groups, 'limits': ['No per-install cache/checkpoint telemetry; charged-cycle outliers retained without normalization', 'Set conversion is adoption, not a rebuilt HashSet optimization', 'Full collision cursor resume can rescan prefixes; no linear-time tiny-turn claim', 'No actual-IC early/mid-converter trap in this lane', 'Variable IC oracle uses length/checksum; native variable oracle and fixed maximum IC control compare full bytes'], 'input_sha256': inputs}, indent=2))
