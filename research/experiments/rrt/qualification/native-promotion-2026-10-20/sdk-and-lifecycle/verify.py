#!/usr/bin/env python3
"""Check this sealed evidence packet; never execute omitted artifacts."""
from pathlib import Path
import base64
import gzip
import hashlib
import json

ROOT = Path(__file__).resolve().parent
sha = lambda data: hashlib.sha256(data).hexdigest()

def read(name):
    path = (ROOT / name).resolve()
    assert path.is_relative_to(ROOT)
    return path.read_bytes()

def json_read(name):
    data = read(name)
    return json.loads(gzip.decompress(data) if name.endswith('.gz') else data)

def records(value):
    if isinstance(value, dict):
        if {'path', 'sha256', 'bytes'} <= value.keys():
            data = read(value['path'])
            assert sha(data) == value['sha256'], value['path']
            assert len(data) == value['bytes'], value['path']
        for child in value.values():
            records(child)
    elif isinstance(value, list):
        for child in value:
            records(child)

for line in read('SHA256SUMS').decode().splitlines():
    digest, name = line.split('  ', 1)
    assert sha(read(name)) == digest, name

index = json_read('index.json')
records(index)
archives = {}
for name, artifact in index['artifacts'].items():
    manifest = json_read(artifact['manifest']['path'])
    assert manifest['sourceUnchangedDuringBuild'] is True
    assert manifest['canonicalBuild']['runtime'] == 'typed-root'
    assert manifest['commit'] == artifact['source_commit']
    assert manifest['wasmSha256'] == artifact['wasm_sha256']
    assert manifest['features'] == artifact['features']
    source_path = artifact['source_archive']['path']
    source = archives.setdefault(source_path, json_read(source_path))
    pins = {}
    for row in source['files']:
        data = base64.b64decode(row['contents_base64'], validate=True)
        assert len(data) == row['bytes'] and sha(data) == row['sha256']
        pins[str(Path(source['recorded_build_root']) / row['path'])] = row
    assert len(pins) == artifact['source_pins'] == len(manifest['sources'])
    for expected in manifest['sources']:
        row = pins[expected['path']]
        assert (row['bytes'], row['sha256']) == (expected['bytes'], expected['sha256'])
assert len(archives) == 2
assert len(index['artifacts']) == 8

native = json_read(index['native']['receipt']['path'])
sdk_archive = json_read(index['artifacts']['quickstart']['source_archive']['path'])
sdk_rows = {row['path']: row for row in sdk_archive['files']}
for name, digest in native['source_pins_after_native'].items():
    assert name.startswith('ver1/') and sdk_rows[name[5:]]['sha256'] == digest
assert len(native['source_pins_after_native']) == 56
assert (native['unit_tests'], native['doc_tests']) == (21, 10)

sdk = json_read('results/sdk/result.json')
arena = json_read('results/arena/result.json')
callback = json_read('results/callback/actual-ic.json')
timer = json_read('results/timer/actual-ic.json')
assert sdk['status'] == 'PASS' and arena['status'] == 'passed'
assert all(arena['checks'].values())
assert [len(run['checks']) for run in [sdk, arena, callback, timer]] == [3, 13, 11, 5]
assert sum(len(run['checks']) for run in [sdk, arena, callback, timer]) == 32
traps = json_read('results/callback/callback-trap-logs.json')
assert sorted(traps['counts'].values()) == [1, 1, 2]
timer_traps = json_read('results/timer/timer-trap-logs.json')
assert timer_traps['trap_count'] == timer_traps['terminal_rejection_count'] == 1
assert sha(read('harness/rrt/tools/sdk-lifecycle.mjs')) == sdk['runner_sha256']
assert sha(read('harness/rrt/tools/arena-lifecycle.mjs')) == arena['runner']['sha256']
assert sha(read('harness/rrt/tools/callback-safety.mjs')) == callback['runner_sha256']
assert sha(read('harness/rrt/tools/timer-cancellation.mjs')) == timer['runner_sha256']
assert sha(read('harness/rrt/tools/callback-safety-logs.mjs')) == traps['collector_sha256']
assert sha(read('harness/rrt/tools/timer-trap-logs.mjs')) == timer_traps['collector_sha256']
print('PASS: 8 artifacts, 2 source archives, native21+docs10, IC3+13+11+5 and trap evidence.')
