#!/usr/bin/env python3
import hashlib
import json
from pathlib import Path
here=Path(__file__).resolve().parent
old_path=here.parents[1]/'2026-10-16-store-sessions-pools/accepted-affinity/mutation-gates/results.json'
comparison=json.loads((here/'comparison.json').read_text())
result=json.loads((here/'results.json').read_text())
old=json.loads(old_path.read_text())
previous={(r['label'].replace('accepted-','before-'),r['case']):r for r in old['summary'] if r['label'].startswith('accepted-')}
baseline=[r for r in result['summary'] if r['label'].startswith('before-')]
assert len(baseline)==14
assert all(r['body']==previous[(r['label'],r['case'])]['body'] and r['inner']==previous[(r['label'],r['case'])]['inner'] for r in baseline)
assert all(r['memory']['before']['counter_deltas']==r['memory']['after']['counter_deltas'] for r in comparison['rows'])
assert all(r['memory']['before']['committed_capacity_delta_bytes']==r['memory']['after']['committed_capacity_delta_bytes'] for r in comparison['rows'])
assert all(sum(s['committed_capacity_delta_bytes'].values())==0 for s in result['samples'])
for label in ['before-retained','before-stable','after-retained','after-stable']:
    growth=[s for s in result['samples'] if s['label']==label and s['case']=='sequence-push-offset-144']
    assert len(growth)==3
    assert all(s['counter_deltas']['allocated_block_bytes']==4096 for s in growth)
    assert all(s['before']['state']['len']==400 and s['after']['state']['len']==401 for s in growth)
outcome={'status':'pass','matched_groups':comparison['matched_groups'],'observations':comparison['observations'],
    'all_memory_counter_deltas_identical':True,'all_committed_capacities_identical':True,
    'fresh_baseline_matches_previously_accepted':True,'accepted_results_sha256':hashlib.sha256(old_path.read_bytes()).hexdigest(),
    'positive_backing_growth':{'case':'sequence-push-offset-144','before_len':400,'after_len':401,'allocated_block_bytes_delta':4096,'ic_capacity_delta_bytes':0},
    'explanation':'New comparison has 7 logical gate prefixes discovered by the two accepted-layout variants, rather than the 10-prefix union induced by older pool layouts in the historical six-variant experiment.'}
(here/'outcome.json').write_text(json.dumps(outcome,indent=2)+'\n')
print('PASS: repeated before results, equal memory deltas, actual positive backing growth, zero IC capacity growth')
