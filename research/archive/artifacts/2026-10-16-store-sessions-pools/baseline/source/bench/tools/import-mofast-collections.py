#!/usr/bin/env python3
"""Import the existing read-only mo:fast Set/Queue/Ring evidence; never rerun it."""
import hashlib
import json
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT.parent.parent / 'motoko_experiments/plugins/benchmarks'
TARGET = ROOT / 'reference/mo-fast-collections'
TARGET.mkdir(parents=True, exist_ok=True)
files = {}


def copy(source, destination):
    data = source.read_bytes()
    target = TARGET / destination
    if target.exists():
        assert target.read_bytes() == data, f'refusing to replace changed archive: {target}'
    else:
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
    files[destination] = hashlib.sha256(data).hexdigest()


selected = []
queue = SOURCE / 'queue/results/round2-final'
ring = SOURCE / 'history-ring/round2/results/final'
sets = SOURCE / 'results/comparator-dispatch/candidate'
for directory, prefix, names in (
    (queue, 'queue', ('results.json', 'build.json', 'sources/main.mo', 'sources/run.mjs')),
    (ring, 'history-ring', ('results.json', 'build.json', 'harness/main.mo', 'harness/run.mjs')),
    (sets, 'set', ('results.json', 'provenance.json', 'harness/Test.mo')),
):
    for name in names:
        copy(directory / name, f'{prefix}/{name}')

for row in json.loads((queue / 'results.json').read_text())['cases']:
    if row['operation'] == 'push_back' and row['size'] in (10000, 100000):
        selected.append(dict(kind='deque', size=row['size'], operation='build',
            instructions=row['fast']['instructions'], operations=row['fast']['operations'],
            source='queue/results.json', source_operation='push_back', counter=0))
for row in json.loads((ring / 'results.json').read_text())['cases']:
    if row['capacity'] == 100000 and row['operation'] in ('append', 'overwrite') and not row['wrapped']:
        selected.append(dict(kind='history-ring', size=row['capacity'],
            operation={'append': 'build', 'overwrite': 'overwrite'}[row['operation']],
            instructions=row['plugin']['instructions'], operations=row['plugin']['operations'],
            source='history-ring/results.json', source_operation=row['operation'], counter=0))
mapping = {'build': 'build', 'lookup-hit': 'read', 'insert-new': 'append', 'delete-present': 'remove'}
for row in json.loads((sets / 'results.json').read_text()):
    if row['family'] == 'mutable-set' and row['variant'] == 'direct' and row['size'] in (10000, 100000) and row['operation'] in mapping:
        selected.append(dict(kind='set', size=row['size'], operation=mapping[row['operation']],
            instructions=row['instructions'], operations=row['size'] if row['operation'] == 'build' else row['operations_per_sample'],
            source='set/results.json', source_operation=row['operation'], counter=1))
        config = Path(row['config']).parent.as_posix()
        name = f'sources/generated/{config}/main.mo'
        copy(sets / name, f'set/{name}')
        for trial in range(1, 4):
            for name in ('test-metrics.json', 'wasm.json'):
                relative = f'raw/trial-{trial}/{config}/{name}'
                copy(sets / relative, f'set/{relative}')

assert len(selected) == 12, 'unexpected historical cohort'
output = json.dumps(selected, indent=2) + '\n'
target = TARGET / 'selected.json'
if target.exists():
    assert target.read_text() == output, 'refusing to change selected historical observations'
else:
    target.write_text(output)
files['selected.json'] = hashlib.sha256(target.read_bytes()).hexdigest()
manifest = dict(measured_here=False, source_root=str(SOURCE), verified_files=files,
    notes=[
        'PocketIC 10 historical references; current RSX uses PocketIC 16.',
        'Set uses counter 1 and different key/probe distributions; Queue/Ring use counter 0.',
        'Construction runs in one historical message versus RSX batches.',
        'Ring overwrite performs 100000 historical operations versus 32 RSX operations.',
        'Allocation and heap counters are not equivalent to RSX capacity or live allocated blocks.',
    ])
(TARGET / 'import.json').write_text(json.dumps(manifest, indent=2) + '\n')
print(f'Imported {len(selected)} historical observations with {len(files)} verified files into {TARGET}.')
