#!/usr/bin/env python3
"""Offline exact-artifact attribution; no builders, servers, or canister calls."""
import base64
import argparse
from collections import defaultdict
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil
import sys

sys.dont_write_bytecode = True
ROOT = Path('/srv/shared/code/icrustmem')
OUT = ROOT / 'playground/minima-next-20261022/results/ic-review'
args = argparse.ArgumentParser()
args.add_argument('--artifact', type=Path, default=ROOT / 'playground/minima-papers-20261021/results/artifacts/good-v1')
args.add_argument('--traces', type=Path, default=ROOT / 'playground/minima-papers-20261021/results/ic-v3/traces')
args.add_argument('--name', default='baseline')
args.add_argument('--stem', default='minima-papers')
args.add_argument('--labels', nargs='+', required=True, choices=['profile-phobic', 'profile-set-sketch', 'profile-exaloglog'])
options = args.parse_args()
ART = options.artifact

def read(path):
    data = path.read_bytes()
    return json.loads(gzip.decompress(data) if data[:2] == b'\x1f\x8b' else data)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

spec = importlib.util.spec_from_file_location('symbolize', ROOT / 'ver1/tools/wasm-symbolize.py')
symbolize = importlib.util.module_from_spec(spec)
spec.loader.exec_module(symbolize)
manifest = read(ART / (options.stem + '.manifest.json'))
origin = read(ART / (options.stem + '.origin.json'))
raw = ART / (options.stem + '.raw.wasm')
installed = ART / (options.stem + '.wasm')
assert origin['installed_sha256'] == manifest['wasmSha256'] == sha(installed)
assert origin['raw_sha256'] == sha(raw)
archive = read(ART / (options.stem + '.debug-sources.json.gz'))
assert archive['installed_sha256'] == origin['installed_sha256']
sources = {}
for row in archive['files']:
    assert Path(row['path']).name != 'game_of_compute_and_memory.md'
    content = base64.b64decode(row['contents_base64'], validate=True)
    assert hashlib.sha256(content).hexdigest() == row['sha256']
    sources[row['path']] = dict(row, contents=content)
rows, points = [], []
for path in sorted(options.traces.glob('profile-*/trace.json.gz')):
    if path.parent.name not in options.labels:
        continue
    trace = read(path)
    assert trace['server_binary_hash'] == '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'
    module = trace['modules'][origin['installed_sha256']]
    assert not module['origin_map_truncated']
    operations = {op['origin_id']: op for op in module['operators']}
    for e in trace['executions']:
        profile = e.get('instruction_profile')
        if not profile:
            continue
        assert e['module_hash'] == origin['installed_sha256']
        assert profile['ledger']['reconciled'] and profile['ledger']['unexplained_instructions'] == '0'
        assert not profile['page_details_truncated']
        result = {'label': path.parent.name, 'trace_path': str(path), 'trace_sha256': sha(path),
                  'sequence': e['sequence_number'], 'ledger': profile['ledger'],
                  'profile_truncated': profile['truncated'], 'stack_details_truncated': profile['stack_details_truncated'],
                  'limitations': profile['limitations'], 'pages': []}
        for charge in profile['page_charges']:
            row = dict(charge)
            op = operations.get(charge.get('origin_id'))
            row['original_operator'] = op
            if op:
                pc = symbolize.raw_pc(origin, op['function_index'], op['body_offset'])
                row['raw_dwarf_pc'] = pc
                if pc is not None:
                    points.append(pc)
            result['pages'].append(row)
        rows.append(result)
sym = shutil.which('llvm-symbolizer')
assert sym
frames = symbolize.symbolize_points(raw, points, sym, sources, manifest['compiler'])
names, tools = symbolize.physical_function_names(raw)
for result in rows:
    for row in result['pages']:
        op = row['original_operator']
        row['physical_function'] = names.get(op['function_index']) if op else None
        row['frames'] = frames.get(row.get('raw_dwarf_pc'), [])
report = {'format': 'minima-opt-page-origins-v1', 'installed_sha256': origin['installed_sha256'],
          'raw_sha256': origin['raw_sha256'], 'artifact_manifest_sha256': sha(ART / (options.stem + '.manifest.json')),
          'symbolizer': {'path': str(Path(sym).resolve()), 'sha256': sha(Path(sym))},
          'name_tools': tools, 'profiles': rows, 'selected_labels': options.labels,
          'scope': 'Original operator origins only; inline frames are compiler context, not dynamic callers. Instrumented module_offset is not used as a raw DWARF PC. Exact archived sources supply lines. No server/guest/IC builds or calls.'}
(OUT / (options.name + '-page-origins.json')).write_text(json.dumps(report, indent=2) + '\n')
for result in rows:
    print(result['label'], result['ledger']['raw_instructions'], result['ledger']['heap_page_instructions'],
          'stable', result['ledger']['stable_page_instructions'])
    for row in result['pages']:
        if row['memory'] != 'heap':
            continue
        own = [f for f in row['frames'] if f.get('file') and '/cdk-rsx-' in f['file']]
        f = own[0] if own else (row['frames'][0] if row['frames'] else {})
        print(' ',row['region_index'], row['kind'], f.get('function'), (f.get('file') or '').split('/')[-1],f.get('line'),f.get('source'))
