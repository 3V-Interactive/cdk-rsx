#!/usr/bin/env python3
"""Package only explicitly provisional SCREEN artifacts; never publish canonical markers."""
from pathlib import Path
import datetime
import hashlib
import json
import shutil
import subprocess

BASE = Path('/srv/shared/code/icrustmem')
SCREEN = BASE / 'rrt/tmp/perf-round2/phase7-fourcans-native-terminal'
OBSERVER = BASE / 'rrt/tmp/perf-round2/phase7-fourcans-native-terminal-outer'
NAME = 'rrt-fourcans-canister'
INSTRUMENTER = BASE / 'rrt/tmp/instruction-profile/instrument-target/x86_64-unknown-linux-gnu/release/rrt-message-instrument'
WASM_TOOL = BASE / 'rrt/tmp/instruction-profile/app-target/x86_64-unknown-linux-gnu/release/cdk-rsx-wasm'
SERVER = BASE / 'ver1/tmp/pocketic16/pocket-ic'


def record(path):
    path = Path(path).resolve()
    data = path.read_bytes()
    return dict(path=str(path), bytes=len(data), sha256=hashlib.sha256(data).hexdigest())


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


marker = SCREEN / f'{NAME}.SCREEN_SHA256SUMS'
assert marker.is_file() and not (SCREEN / f'{NAME}.SHA256SUMS').exists()
artifacts = []
for line in marker.read_text().splitlines():
    digest, name = line.split('  ')
    assert Path(name).name == name
    artifact = record(SCREEN / name)
    assert artifact['sha256'] == digest
    artifacts.append(artifact)
assert len(artifacts) == 6
build = json.loads((SCREEN / f'{NAME}.build.json').read_text())
assert build['candid_source'] == 'frozen control interface for provisional performance screen'
assert 'provisional' in build['qualification']
frozen = json.loads((SCREEN / 'frozen-interface.json').read_text())
assert record(SCREEN / f'{NAME}.did')['sha256'] == frozen['control']['hashes']['did']
guard = json.loads((SCREEN / 'build-wall-receipt.json').read_text())
assert guard['returncode'] == 0 and guard['source_unchanged']
for suffix in ['wasm', 'did']:
    shutil.copy2(SCREEN / f'{NAME}.{suffix}', SCREEN / f'reactor_cell.{suffix}')
(SCREEN / 'reactor_cell.idl.mjs').write_bytes(subprocess.check_output(['didc', 'bind', SCREEN / 'reactor_cell.did', '--target', 'js']))
manifest = {
    'format': 'rrt-fourcans-provisional-screen-v1', 'implementation': 'cdk-rsx provisional pooled Takt private heads with terminal-only empty-map retirement',
    'qualification': 'Unqualified screen; fresh canonical native DID equality and behavior/KEEP gates remain required.',
    'provenance': 'All six provisional outputs verified against SCREEN_SHA256SUMS; no canonical marker was manufactured.',
    'packagedAt': datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'screenBuild': build, 'provisionalArtifacts': artifacts + [record(marker)],
    'frozenInterface': record(SCREEN / 'frozen-interface.json'),
    'interfaceReview': record(SCREEN / 'interface-review.json'),
    'reviewedSourceDiff': record(SCREEN / 'reviewed-source-diff.patch'),
    'sourceBuildGuard': record(SCREEN / 'build-wall-receipt.json'),
    'server': record(SERVER),
    'outputs': [record(SCREEN / f'reactor_cell.{s}') for s in ['wasm', 'did', 'idl.mjs']],
    'wasmSha256': record(SCREEN / 'reactor_cell.wasm')['sha256'],
}
write_json(SCREEN / 'manifest.json', manifest)

OBSERVER.mkdir(parents=True, exist_ok=True)
with (OBSERVER / 'instrument.log').open('wb') as log:
    subprocess.run([INSTRUMENTER, SCREEN / 'reactor_cell.wasm', OBSERVER / 'reactor_cell.wasm', OBSERVER / 'observer-receipt.json'], stdout=log, stderr=subprocess.STDOUT, check=True)
receipt = json.loads((OBSERVER / 'observer-receipt.json').read_text())
assert receipt['original_function_bodies_unchanged'] is True
assert receipt['data_memory_table_definitions_imports_unchanged'] is True
assert receipt['input_sha256'] == manifest['wasmSha256']
assert receipt['output_sha256'] == record(OBSERVER / 'reactor_cell.wasm')['sha256']
assert receipt['original_candid_sha256'] == frozen['control']['hashes']['did']
(OBSERVER / 'reactor_cell.idl.mjs').write_bytes(subprocess.check_output(['didc', 'bind', OBSERVER / 'reactor_cell.did', '--target', 'js']))
with (OBSERVER / 'check-candid.txt').open('wb') as log:
    subprocess.run([WASM_TOOL, 'check-candid', OBSERVER / 'reactor_cell.wasm', OBSERVER / 'reactor_cell.did'], stdout=log, stderr=subprocess.STDOUT, check=True)
(OBSERVER / 'inspect.json').write_bytes(subprocess.check_output([WASM_TOOL, 'inspect', OBSERVER / 'reactor_cell.wasm']))
observed = {
    'format': 'rrt-fourcans-provisional-observer-screen-v1',
    'implementation': 'cdk-rsx provisional pooled Takt private heads with terminal-only empty-map retirement, complete-entry observer',
    'qualification': manifest['qualification'],
    'provenance': 'Explicit provisional screen plus returning-entry observer; not a canonical build or lifecycle qualification.',
    'sourceScreenManifest': record(SCREEN / 'manifest.json'),
    'sourceScreenArtifacts': artifacts + [record(marker)],
    'observerReceipt': record(OBSERVER / 'observer-receipt.json'), 'observer': receipt,
    'instrumenter': record(INSTRUMENTER), 'wasmTool': record(WASM_TOOL), 'server': record(SERVER),
    'outputs': [record(OBSERVER / f'reactor_cell.{s}') for s in ['wasm', 'did', 'idl.mjs']],
    'wasmSha256': record(OBSERVER / 'reactor_cell.wasm')['sha256'],
}
write_json(OBSERVER / 'manifest.json', observed)
print(json.dumps({'ordinary': str(SCREEN), 'observer': str(OBSERVER), 'ordinary_sha256': manifest['wasmSha256'], 'observer_sha256': observed['wasmSha256'], 'qualification': 'Explicit provisional screen only'}, indent=2))
