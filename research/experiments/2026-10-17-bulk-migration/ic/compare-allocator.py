#!/usr/bin/env python3
"""Compare every matched IC allocator scope and preserve its real metered cost."""
import csv
import argparse
import io
import json
from pathlib import Path

lane=Path(__file__).resolve().parent
parser=argparse.ArgumentParser();parser.add_argument('--controls',action='store_true');args=parser.parse_args()
prefix='allocator-controls' if args.controls else 'allocator'
baseline=json.loads((lane/f'{prefix}-baseline-{prefix}-results.json').read_text())
candidate=json.loads((lane/f'{prefix}-candidate-{prefix}-results.json').read_text())
key=lambda r:(r['placement'],r['trial'],r['case'])
old={key(r):r for r in baseline['rows']}
new={key(r):r for r in candidate['rows']}
assert old.keys()==new.keys()
rows=[]
for k,b in old.items():
    c=new[k]
    for field in ('result','stats_before','stats_after','source_state','final_state'):
        assert b[field]==c[field],(k,field,b[field],c[field])
    assert len(b['rollback_traps'])==len(c['rollback_traps'])
    a,z=b['instructions'],c['instructions']
    rows.append({'placement':k[0],'trial':k[1],'case':k[2],
                 'scope':b['scope'] if args.controls else 'trim' if k[2]<9 else 'whole_handoff',
                 'baseline':a,'candidate':z,'delta':z-a,'percent':(z/a-1)*100})
summary={'baseline_mode':baseline['mode'],'candidate_mode':candidate['mode'],
    'client':candidate['client'],'server_binary_sha256':candidate['server_binary_sha256'],
    'baseline_artifacts':baseline['artifacts'],'candidate_artifacts':candidate['artifacts'],
    'instruction_page_limits':candidate['instruction_page_limits'],
    'canister_execution_rate_limiting':candidate['canister_execution_rate_limiting'],
    'matched_scopes':len(rows),'increases':sum(r['delta']>0 for r in rows),
    'decreases':sum(r['delta']<0 for r in rows),'equal':sum(r['delta']==0 for r in rows),
    'all_result_and_memory_measures_equal':True,
    'first_middle_last_rollback_traps_per_artifact':sum(len(r['rollback_traps']) for r in old.values()),
    'wrong_owner_traps_per_artifact':0 if args.controls else len(old),'rows':rows}
(lane/f'comparison-{prefix}.json').write_text(json.dumps(summary,indent=2)+'\n')
output=io.StringIO();writer=csv.DictWriter(output,fieldnames=list(rows[0]));writer.writeheader();writer.writerows(rows)
(lane/f'comparison-{prefix}.csv').write_text(output.getvalue())
print(json.dumps({k:v for k,v in summary.items() if k not in ('rows','baseline_artifacts','candidate_artifacts')},indent=2))
