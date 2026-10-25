#!/usr/bin/env python3
"""Compare matched PocketIC receipts; never infer IC costs from native reads."""
import argparse,csv,gzip,json,statistics
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('baseline',type=Path);p.add_argument('candidate',type=Path);p.add_argument('out',type=Path);p.add_argument('--baseline-metadata',type=Path);p.add_argument('--maps-only',action='store_true');a=p.parse_args()
def read_json(path):
    return json.loads(gzip.decompress(path.read_bytes()) if path.suffix=='.gz' else path.read_bytes())
b=read_json(a.baseline);c=read_json(a.candidate);a.out.mkdir(parents=True,exist_ok=True)
if a.baseline_metadata:
    m=read_json(a.baseline_metadata);assert m['sha256']==b['sha256'];b['metadata']=m['metadata'];b['constructors']=m['constructors']
if a.maps_only:
    b['metadata']=[];c['metadata']=[];b['constructors']=[];c['constructors']=[]
rows=[]
def index(result):
    out={}
    for case in result['maps']:
        key=(case['tag'],case['wide_value'],case['stable'],case['count'])
        for op in case['operations']:
            out[(*key,op['name'],op['trial'])]=op['sample']
    return out
bi,ci=index(b),index(c)
assert bi.keys()==ci.keys()
for key,old in bi.items():
    new=ci[key];assert old['value']==new['value'],key
    rows.append(dict(zip(['tag','wide_value','stable','count','operation','trial'],key),baseline=old['instructions'],candidate=new['instructions'],delta=new['instructions']-old['instructions'],percent=100*(new['instructions']/old['instructions']-1)))
if rows:
    with (a.out/'operations.csv').open('w') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
mem=[]
for old,new in zip(b['maps'],c['maps'],strict=True):
    key={k:old[k] for k in ['tag','wide_value','stable','count']};assert key=={k:new[k] for k in key}
    for phase in ['before','after_mutations','after']:
        for metric,value in old[phase].items():
            if new[phase][metric]!=value:mem.append(dict(key,phase=phase,metric=metric,baseline=value,candidate=new[phase][metric],delta=new[phase][metric]-value))
(a.out/'memory-deltas.json').write_text(json.dumps(mem,indent=2)+'\n')
meta=[]
for old,new in zip(b['metadata'],c['metadata'],strict=True):
    assert(old['boundary'],old['trial'])==(new['boundary'],new['trial'])
    for phase in ['setup','ordinary','create','next_scope']:
        x,y=old[phase],new[phase];assert x['value']==y['value'];meta.append({'boundary':old['boundary'],'trial':old['trial'],'phase':phase,'baseline':x['instructions'],'candidate':y['instructions'],'delta':y['instructions']-x['instructions'],'percent':100*(y['instructions']/x['instructions']-1),'baseline_parts':x['parts'],'candidate_parts':y['parts']})
(a.out/'metadata.json').write_text(json.dumps(meta,indent=2)+'\n')
constructors=[]
for old,new in zip(b.get('constructors',[]),c.get('constructors',[]),strict=True):
    assert old['trial']==new['trial']
    for phase in ['first_page_fill','next_page_construct']:
        x,y=old[phase],new[phase];assert x['value']==y['value'];constructors.append({'trial':old['trial'],'phase':phase,'baseline':x['instructions'],'candidate':y['instructions'],'delta':y['instructions']-x['instructions'],'percent':100*(y['instructions']/x['instructions']-1)})
(a.out/'constructors.json').write_text(json.dumps(constructors,indent=2)+'\n')
summary={'baseline_sha256':b['sha256'],'candidate_sha256':c['sha256'],'matched_samples':len(rows),'metadata_samples':len(meta),'instruction_increases':sum(r['delta']>0 for r in rows),'instruction_decreases':sum(r['delta']<0 for r in rows),'equal':sum(r['delta']==0 for r in rows),'memory_deltas':len(mem),'worst_increases':sorted(rows,key=lambda r:r['percent'],reverse=True)[:15],'best_decreases':sorted(rows,key=lambda r:r['percent'])[:15]}
(a.out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
