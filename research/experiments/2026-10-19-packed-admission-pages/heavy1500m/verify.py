#!/usr/bin/env python3
"""Recompute the matched merged-candidate Heavy16 result from archived traces."""
import json
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
load = runpy.run_path(str(HERE.parents[1] / '2026-10-19-shared-pages/heavy500m/summarize.py'))['load']
control, candidate = (load(HERE / name, ROOT) for name in ['control', 'candidate'])
assert control['configuration'] == candidate['configuration']
assert candidate['configuration']['budget'] == '1500000000'
assert control['work'] == candidate['work']
assert control['server_sha256'] == candidate['server_sha256']
location = json.loads((HERE / 'candidate/raw-location.json').read_text())
result = json.loads((ROOT / location['result']).read_text())['runs'][0]
tail = result['maintenanceTail']
assert tail['storeReclamationAfter'] == [False] * 16
assert all(row['reclaimPending'] is False for row in tail['perCanister'])
changes = {}
for key in ['instructions', 'pageAccessInstructions', 'residualInstructions']:
    a, b = control['complete'][key], candidate['complete'][key]
    changes[key] = {'absolute': b-a, 'percent': 100*(b/a-1)}
for key in ['instructions', 'heap_page_instructions', 'accessed_regions', 'dirty_regions']:
    a, b = control['ingress'][key]['mean'], candidate['ingress'][key]['mean']
    changes['ingress_'+key] = {'absolute': b-a, 'percent': 100*(b/a-1)}
output = {'scope': 'One matched run per artifact at 1.5B. Combined PageLog and deferred reclamation, not an isolated collection measurement. Candidate explicitly drains Store debt; control did not expose that observation.',
          'control': control, 'candidate': candidate, 'changes': changes,
          'candidate_store_reclamation_after': tail['storeReclamationAfter']}
(HERE / 'summary.json').write_text(json.dumps(output, indent=2)+'\n')
print(json.dumps(changes, indent=2))
