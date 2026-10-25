#!/usr/bin/env python3
"""Compare exact raw IC measurements, preserving every metering step."""
import csv
import json
from pathlib import Path
import sys
src=Path(sys.argv[1]);out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
data=json.loads(src.read_text())
base={};candidate={}
for row in data['cases']:
    key=tuple(row[k] for k in ['path','placement','kind','population','trial'])
    target=base if row['variant']=='baseline' else candidate
    assert key not in target;target[key]=row
assert base.keys()==candidate.keys()
def measures(row):
    out={}
    if row['path']=='migration':
        out[('upgrade','bind_prefix',0)]=row['upgrade']['bind_instruction_prefix']
        out[('upgrade','charged_cycles',0)]=int(row['upgrade']['charged_cycles'])
    else:out[('build','total',0)]=row['build']['body_instruction_sum']
    for repeat in row['operations']:
        r=repeat['repeat']
        for op in repeat['reads']:
            out[(op['mode'],op['operation']+'_'+str(op['count']),r)]=op['body_instructions']
        for op in repeat['mutations']:
            out[('write',op['operation'],r)]=op['body_instructions']
        for op in repeat['batches']:
            out[('batch',op['operation']+'_'+str(op['count']),r)]=op['body_instructions']
    return out
rows=[];memory=[]
for key,b in base.items():
    c=candidate[key];bm=measures(b);cm=measures(c);assert bm.keys()==cm.keys()
    for mk,bv in bm.items():
        cv=cm[mk];rows.append(dict(zip(['path','placement','kind','population','trial'],key))|dict(zip(['mode','operation','repeat'],mk))|{'baseline':bv,'candidate':cv,'delta':cv-bv,'percent':None if bv==0 else (cv-bv)/bv*100})
    if b['path']=='fresh':pairs=[('after_build',b['memory_after_build'],c['memory_after_build'])]
    else:pairs=[('after_upgrade',b['upgrade']['memory_after'],c['upgrade']['memory_after'])]
    for rb,rc in zip(b['operations'],c['operations']):
        for group in ['mutations','batches']:
            for ob,oc in zip(rb[group],rc[group]):
                label=group+'_'+ob['operation']+'_'+str(ob.get('count',0))+'_'+str(rb['repeat'])
                pairs.append((label,ob['memory'],oc['memory']))
    for label,bv,cv in pairs:
        memory.append(dict(zip(['path','placement','kind','population','trial'],key))|{'operation':label,'baseline':bv,'candidate':cv,'equal':bv==cv})
fields=['path','placement','kind','population','trial','mode','operation','repeat','baseline','candidate','delta','percent']
with (out/'samples.csv').open('w') as f:
    w=csv.DictWriter(f,fieldnames=fields);w.writeheader();w.writerows(rows)
groups={}
for row in rows:groups.setdefault((row['path'],row['mode']),[]).append(row)
summary=[]
for key,group in sorted(groups.items()):
    changed=[x for x in group if x['delta']!=0];slower=[x for x in group if x['delta']>0];faster=[x for x in group if x['delta']<0]
    summary.append({'path':key[0],'mode':key[1],'samples':len(group),'equal':len(group)-len(changed),'faster':len(faster),'slower':len(slower),'worst_regressions':sorted(slower,key=lambda x:x['percent'] or 0,reverse=True)[:20],'best_improvements':sorted(faster,key=lambda x:x['percent'] or 0)[:10]})
report={'input':str(src),'status':data['status'],'paired_cohorts':len(base),'total_measurements':len(rows),'groups':summary,'memory_samples':len(memory),'memory_changes':[x for x in memory if not x['equal']]}
(out/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({k:v for k,v in report.items() if k not in ['groups','memory_changes']}))
for s in summary:print(s['path'],s['mode'],'equal',s['equal'],'faster',s['faster'],'slower',s['slower'],'worst',[(x['kind'],x['population'],x['operation'],round(x['percent'],3))for x in s['worst_regressions'][:3]])
