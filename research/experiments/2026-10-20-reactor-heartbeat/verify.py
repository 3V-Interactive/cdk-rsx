#!/usr/bin/env python3
"""Audit the matched 1.5B heartbeat experiment against the qualified timer run."""
import json
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
load = runpy.run_path(str(HERE.parent / '2026-10-19-shared-pages/heavy500m/summarize.py'))['load']
folders = {'timer': HERE.parent / '2026-10-19-packed-admission-pages/heavy1500m/candidate',
           'heartbeat': HERE / 'candidate'}
rows = {name: load(folder, ROOT) for name, folder in folders.items()}
a, b = rows['timer'], rows['heartbeat']
assert a['configuration'] == b['configuration']
assert a['configuration']['budget'] == '1500000000'
assert a['server_sha256'] == b['server_sha256']
assert a['work'] == b['work']
assert a['wasm_sha256'] != b['wasm_sha256']
assert b['functions']['canister_heartbeat']['executions'] > 0
assert 'canister_update reactor_turn' not in b['functions']
for folder in folders.values():
    where = json.loads((folder / 'raw-location.json').read_text())
    result = json.loads((ROOT / where['result']).read_text())['runs'][0]
    assert result['maintenanceTail']['storeReclamationAfter'] == [False] * 16
    assert all(int(row['scheduler'][field]) == 0 for row in result['perCanister']
               for field in ['callbackUnits', 'permits', 'ready', 'immediateArmed'])
changes = {}
for section, keys in [(None, ['complete_rounds', 'complete_cycles', 'physical_calls']),
                      ('complete', ['instructions', 'pageAccessInstructions', 'residualInstructions'])]:
    before, after = (a, b) if section is None else (a[section], b[section])
    for key in keys:
        changes[key] = {'absolute': after[key]-before[key], 'percent': 100*(after[key]/before[key]-1)}
summary = {'scope': 'One full Heavy16 run per artifact; same 1.5B cutoff, workload, ordinary IC limits and complete cleanup. The candidate replaces the Reactor timer/self-call pump with heartbeat. No claim of an isolated self-call fee or general SDK qualification.',
           **rows, 'changes': changes}
(HERE / 'summary.json').write_text(json.dumps(summary, indent=2)+'\n')
print(json.dumps(changes, indent=2))
