#!/usr/bin/env python3
"""Verify complete host traces for current Motoko and selected RSX Heavy16."""
import json
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
load = runpy.run_path(str(HERE.parent / '2026-10-19-shared-pages/heavy500m/summarize.py'))['load']
folders = {'motoko': HERE / 'motoko', 'rsx': HERE / 'rsx'}
rows = {name: load(folder, ROOT) for name, folder in folders.items()}
settings = ['mode', 'workloadName', 'selectedKinds', 'canisters', 'mixSize',
            'roundMillis', 'crossSubnet', 'budget', 'concurrency', 'batchBytes',
            'callbacks', 'rates', 'arrivalRounds', 'maxRounds', 'batchSizes',
            'dts', 'benchmarkingInstructionLimits']
assert rows['motoko']['work'] == rows['rsx']['work']
assert rows['motoko']['server_sha256'] == rows['rsx']['server_sha256']
for key in settings:
    assert rows['motoko']['configuration'][key] == rows['rsx']['configuration'][key], key
assert rows['motoko']['configuration']['budget'] == '500000000'
for name, row in rows.items():
    where = json.loads((folders[name] / 'raw-location.json').read_text())
    run = json.loads((ROOT / where['result']).read_text())['runs'][0]
    for cell in run['maintenanceTail'].get('perCanister', run['perCanister']):
        assert all(int(cell['scheduler'][key]) == 0 for key in ['permits', 'callbackUnits', 'ready', 'immediateArmed'])
    latency = row['workflow_latency_millis']
    assert latency['scope'] == 'admission-to-completion'
    assert latency['retainedExecutions'] == latency['totalExecutions'] == 19200
    row['endpoint_messages_per_second'] = int(row['work']['processedEndpointMessages']) * 1000 / row['complete_millis']
    row['blocks_per_second'] = int(row['work']['dispatches']) * 1000 / row['complete_millis']
assert json.loads((ROOT / json.loads((folders['rsx'] / 'raw-location.json').read_text())['result']).read_text())['runs'][0]['maintenanceTail']['storeReclamationAfter'] == [False] * 16
previous = load(HERE.parent / '2026-10-19-packed-admission-pages/turn-budget/500m', ROOT)
assert previous['work'] == rows['rsx']['work']
assert previous['server_sha256'] == rows['rsx']['server_sha256']
for key in settings:
    assert previous['configuration'][key] == rows['rsx']['configuration'][key], key
summary = {
    'scope': 'Single run per implementation, identical logical work and listed settings; complete finished replicated host instructions through normal publication/maintenance. RSX admission-time timestamps match current Motoko. Runtime scheduling and codecs differ as documented in workload-parity.md. Not a pure-language comparison or proof of identical semantics.',
    'matched_settings': {key: rows['motoko']['configuration'][key] for key in settings},
    **rows,
    'historical_rsx_receipt_time_control': previous,
    'rsx_change_from_receipt_time_control': {
        key: {'absolute': rows['rsx']['complete'][key] - previous['complete'][key],
              'percent': 100 * (rows['rsx']['complete'][key] / previous['complete'][key] - 1)}
        for key in ['instructions', 'pageAccessInstructions', 'residualInstructions']},
    'rsx_over_motoko': {key: rows['rsx']['complete'][key] / rows['motoko']['complete'][key]
                        for key in ['instructions', 'pageAccessInstructions', 'residualInstructions']},
}
(HERE / 'summary.json').write_text(json.dumps(summary, indent=2)+'\n')
for name, row in rows.items():
    print(name, json.dumps({key: row[key] for key in ['complete', 'complete_rounds', 'complete_millis', 'endpoint_messages_per_second', 'blocks_per_second']}))
