#!/usr/bin/env python3
"""Compare 500M, 1.5B and no Reactor cutoff on the same merged Heavy16 Wasm."""
import json
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
load = runpy.run_path(str(HERE.parents[1] / '2026-10-19-shared-pages/heavy500m/summarize.py'))['load']
folders = {'1500m': HERE.parent / 'heavy1500m/candidate', '500m': HERE / '500m', 'unlimited': HERE / 'unlimited'}
rows = {name: load(folder, ROOT) for name, folder in folders.items()}
a = rows['1500m']
for name, row in rows.items():
    assert a['wasm_sha256'] == row['wasm_sha256']
    assert a['server_sha256'] == row['server_sha256']
    assert a['work'] == row['work']
    assert row['configuration']['budget'] == {'500m': '500000000', '1500m': '1500000000', 'unlimited': str(2**64-1)}[name]
    assert {k: v for k, v in a['configuration'].items() if k != 'budget'} == {
        k: v for k, v in row['configuration'].items() if k != 'budget'}
assert rows['unlimited']['instruction_yields'] == 0
for folder in folders.values():
    location = json.loads((folder / 'raw-location.json').read_text())
    result = json.loads((ROOT / location['result']).read_text())['runs'][0]
    assert result['maintenanceTail']['storeReclamationAfter'] == [False] * 16
def compare(before, after):
    changes = {}
    for key in ['instructions', 'pageAccessInstructions', 'residualInstructions']:
        x, y = before['complete'][key], after['complete'][key]
        changes[key] = {'absolute': y-x, 'percent': 100*(y/x-1)}
    for key in ['complete_rounds', 'complete_cycles', 'physical_calls']:
        x, y = before[key], after[key]
        changes[key] = {'absolute': y-x, 'percent': 100*(y/x-1)}
    return changes

changes = {f'changes_{after}_vs_{before}': compare(rows[before], rows[after])
           for before, after in [('1500m', '500m'), ('1500m', 'unlimited'), ('500m', 'unlimited')]}
output = {'scope': 'One full run per budget on the same merged artifact; includes ordinary maintenance and explicit empty Store debt on all sixteen canisters.', **rows, **changes}
(HERE / 'summary.json').write_text(json.dumps(output, indent=2)+'\n')
print(json.dumps(changes, indent=2))
