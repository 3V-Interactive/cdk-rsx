from pathlib import Path
from collections import defaultdict
import csv,json,statistics,hashlib
p=Path(__file__).resolve().parent
base=json.loads((p/'results.json').read_text())
assert base['status']=='passed' and base['server_reaped']
final_path=p/'final-current-results.json'
if final_path.exists():
    final=json.loads(final_path.read_text());assert final['status']=='passed' and final['server_reaped']
    assert {v['mode'] for v in final['samples']}=={'current'}
    controls=[v for v in base['samples'] if v['mode']=='control']
    j={**final,'samples':controls+final['samples']}
    provenance={'final_current_samples':len(final['samples']),'unchanged_control_samples_reused':len(controls),'current_receipt':'final-current-results.json','control_receipt':'results.json (control rows only)','candidate_receipt':'candidate-full-class/results.json'}
else:
    j=base
    provenance={'current_receipt':'results.json','control_receipt':'results.json'}
groups=defaultdict(list)
for s in j['samples']:
    c=s['counters'];assert c[0]==sum(c[1:4]);
    key=(s['mode'],s['case'],s['stable'],s.get('scalar'),s.get('kind'),s.get('object_len'))
    groups[key].append(s)
rows=[]
for key,samples in groups.items():
    assert len(samples)==3 and {s['trial'] for s in samples}=={0,1,2}
    assert len({tuple(s['counters']) for s in samples})==1
    c=samples[0]['counters'];mode,case,stable,scalar,kind,n=key
    rows.append(dict(mode=mode,case=case,placement='stable' if stable else 'retained',scalar=scalar,kind=kind,object_len=n,samples=3,total=c[0],entry=c[1],body=c[2],exit=c[3],initialized=samples[0].get('allocation',[None,None])[1],reused=samples[0].get('reused')))
with (p/'summary.csv').open('w') as f:
    w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
lookup={tuple(r[k] for k in ('mode','case','placement','scalar','kind','object_len')):r for r in rows}
comparisons=[]
for r in rows:
    if r['mode']!='current':continue
    key=tuple(r[k] for k in ('case','placement','scalar','kind','object_len'))
    old=lookup[('control',*key)]
    comparisons.append({**{k:r[k] for k in ('case','placement','scalar','kind','object_len')},'control_total':old['total'],'current_total':r['total'],'delta':r['total']-old['total'],'percent':100*(r['total']-old['total'])/old['total'],'control_initialized':old['initialized'],'current_initialized':r['initialized'],'control_reused':old['reused'],'current_reused':r['reused']})
with (p/'comparison.csv').open('w') as f:
    w=csv.DictWriter(f,fieldnames=list(comparisons[0]));w.writeheader();w.writerows(comparisons)
sequences=[]
for place in ['retained','stable']:
    for kind in [1,2,3]:
        old=[r for r in rows if r['mode']=='control' and r['case']=='growth_sequence' and r['placement']==place and r['kind']==kind]
        new=[r for r in rows if r['mode']=='current' and r['case']=='growth_sequence' and r['placement']==place and r['kind']==kind]
        assert len(old)==len(new)
        a=sum(r['total'] for r in old);b=sum(r['total'] for r in new)
        sequences.append(dict(placement=place,kind=kind,messages=len(old),control_scope_instructions=a,current_scope_instructions=b,percent=100*(b-a)/a,control_allocations=sum(not r['reused'] for r in old),current_allocations=sum(not r['reused'] for r in new)))
checks={'status':'passed','provenance':provenance,'samples':len(j['samples']),'groups':len(groups),'exact_three_trial_repeats':True,'ledgers_reconcile':True,'semantic_checks':len(j['correctness']),'server_reaped':True,'sequence_comparisons':sequences}
(p/'analysis.json').write_text(json.dumps(checks,indent=2)+'\n')
print(json.dumps(checks,indent=2))
