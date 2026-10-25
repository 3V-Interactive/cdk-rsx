#!/usr/bin/env python3
"""Verify the requested 500M heartbeat run against both matched controls."""
import json
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
EXPERIMENTS = HERE.parent.parent
load = runpy.run_path(str(EXPERIMENTS / '2026-10-19-shared-pages/heavy500m/summarize.py'))['load']
folders = {
    'timer500m': EXPERIMENTS / '2026-10-19-packed-admission-pages/turn-budget/500m',
    'heartbeat500m': HERE / 'candidate',
    'heartbeat1500m': HERE.parent / 'candidate',
}
rows = {name: load(folder, ROOT) for name, folder in folders.items()}
new = rows['heartbeat500m']
assert new['configuration'] == rows['timer500m']['configuration']
assert new['configuration']['budget'] == '500000000'
assert rows['heartbeat1500m']['configuration'] == {**new['configuration'], 'budget': '1500000000'}
assert new['wasm_sha256'] == rows['heartbeat1500m']['wasm_sha256']
assert 'canister_update reactor_turn' not in new['functions']
assert new['functions']['canister_heartbeat']['executions'] > 0
for name, row in rows.items():
    assert row['server_sha256'] == new['server_sha256']
    assert row['work'] == new['work']
    where = json.loads((folders[name] / 'raw-location.json').read_text())
    result = json.loads((ROOT / where['result']).read_text())['runs'][0]
    assert result['maintenanceTail']['storeReclamationAfter'] == [False] * 16
    assert all(int(cell['scheduler'][field]) == 0 for cell in result['perCanister']
               for field in ['callbackUnits', 'permits', 'ready', 'immediateArmed'])
summary = {'scope': 'One full run per setting/artifact, ordinary IC limits, complete cleanup. Same heartbeat Wasm at both budgets; compare timer at the matched 500M budget.', **rows}
(HERE / 'summary.json').write_text(json.dumps(summary, indent=2)+'\n')
for name, row in rows.items():
    print(name, json.dumps({'instructions': row['complete']['instructions'],
                           'rounds': row['complete_rounds'], 'milliseconds': row['complete_millis'],
                           'messages_per_second': 180000000 / row['complete_millis'],
                           'blocks_per_second': 27600000 / row['complete_millis']}))
