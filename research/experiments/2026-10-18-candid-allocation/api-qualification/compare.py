import csv,gzip,hashlib,json,sys,statistics
from pathlib import Path
from collections import defaultdict
base_path,candidate_path,out=map(Path,sys.argv[1:])
out.mkdir(parents=True,exist_ok=True)
def read(path):
    with gzip.open(path,'rt') if path.suffix=='.gz' else path.open() as f:return json.load(f)
def pct(a,b):return 100*(b/a-1) if a else None
def identity(s):return tuple(s[k] for k in ('kind','placement','size','operation','trial'))
def flat_memory(m):
    d={k:v for k,v in m.items() if k!='state'}
    d['entries']=m['state']['entries']
    d.update(m['state']['counters'])
    return d
base,candidate=read(base_path),read(candidate_path)
assert base['status']==candidate['status']=='complete'
a={identity(s):s for s in base['samples']};b={identity(s):s for s in candidate['samples']}
assert a.keys()==b.keys() and all(k[2]==100 and k[4]==1 for k in a)
rows=[];memory_diffs=[];body_diffs=[];step_memory_equal=True
for key,old in sorted(a.items()):
    new=b[key]
    assert old['verified'] and new['verified']
    assert old['original_observed_identity'] and new['original_observed_identity']
    assert old['messages']==new['messages'] and old['operations']==new['operations']
    assert len(old['steps'])==len(new['steps'])
    for s,t in zip(old['steps'],new['steps']):
        assert s['verified'] and t['verified']
        assert s['output']==t['output'],(key,s['output'],t['output'])
        step_memory_equal &= all(s[boundary]==t[boundary] for boundary in ('memory_before','memory_after'))
    row=dict(zip(('kind','placement','size','operation','trial'),key))
    row['messages']=old['messages'];row['operations']=old['operations']
    for name,get in [('whole',lambda s:s['whole']['instructions']),('body',lambda s:s['instructions']),('loop',lambda s:s['loop_instructions']),('cycles',lambda s:int(s['observed_cycle_debit']))]:
        x,y=get(old),get(new)
        row[f'{name}_baseline']=x;row[f'{name}_candidate']=y
        row[f'{name}_delta']=y-x;row[f'{name}_pct']=pct(x,y)
    row['whole_baseline_per_call']=row['whole_baseline']/old['messages'];row['whole_candidate_per_call']=row['whole_candidate']/new['messages']
    row['noop_baseline']=old['whole']['noop_instructions'];row['noop_candidate']=new['whole']['noop_instructions']
    if old['instructions']!=new['instructions']:body_diffs.append(row)
    for boundary in ('memory_before','memory_after'):
        x,y=flat_memory(old[boundary]),flat_memory(new[boundary]);assert x.keys()==y.keys()
        differences={k:{'baseline':x[k],'candidate':y[k]} for k in x if x[k]!=y[k]}
        if differences:memory_diffs.append({'case':list(key),'boundary':boundary,'differences':differences})
    rows.append(row)
with (out/'cases.csv').open('w') as f:
    writer=csv.DictWriter(f,fieldnames=rows[0].keys());writer.writeheader();writer.writerows(rows)
groups=defaultdict(list)
for r in rows:groups[(r['kind'],r['placement'])].append(r)
cohorts=[]
for (kind,placement),rs in sorted(groups.items()):
    row={'kind':kind,'placement':placement,'cases':len(rs),'messages':sum(r['messages'] for r in rs)}
    for metric in ('whole','body','loop','cycles'):
        x=sum(r[f'{metric}_baseline'] for r in rs);y=sum(r[f'{metric}_candidate'] for r in rs)
        row.update({f'{metric}_baseline':x,f'{metric}_candidate':y,f'{metric}_pct':pct(x,y)})
    row['worst_whole_regression']=max(rs,key=lambda r:r['whole_pct'])
    row['best_whole_improvement']=min(rs,key=lambda r:r['whole_pct'])
    row['population']=next(r for r in rs if r['operation']=='populate')
    row['max_whole_sample_baseline']=max(r['whole_baseline'] for r in rs)
    row['max_whole_sample_candidate']=max(r['whole_candidate'] for r in rs)
    cohorts.append(row)
whole_a=sum(r['whole_baseline'] for r in rows);whole_b=sum(r['whole_candidate'] for r in rows)
cycles_a=sum(r['cycles_baseline'] for r in rows);cycles_b=sum(r['cycles_candidate'] for r in rows)
artifacts=[]
for name,aa in sorted(base['artifacts'].items()):
    bb=candidate['artifacts'][name]
    assert aa['target']==bb['target']=='wasm64'
    artifacts.append({'name':name,'baseline_bytes':aa['bytes'],'candidate_bytes':bb['bytes'],'baseline_original_bytes':aa['observer']['input_bytes'],'candidate_original_bytes':bb['observer']['input_bytes'],'delta_bytes':bb['bytes']-aa['bytes'],'baseline_sha256':aa['sha256'],'candidate_sha256':bb['sha256'],'baseline_original_sha256':aa['original_sha256'],'candidate_original_sha256':bb['original_sha256']})
summary={'baseline_file':str(base_path),'baseline_sha256':hashlib.sha256(base_path.read_bytes()).hexdigest(),'candidate_file':str(candidate_path),'candidate_sha256':hashlib.sha256(candidate_path.read_bytes()).hexdigest(),'cases':len(rows),'cohorts':len(cohorts),'messages':sum(r['messages'] for r in rows),'all_outcomes_match':True,'all_original_observed_identity':True,'all_step_memory_equal':step_memory_equal,'unweighted_mean_case_pct':statistics.mean(r['whole_pct'] for r in rows),'median_case_pct':statistics.median(r['whole_pct'] for r in rows),'whole_baseline':whole_a,'whole_candidate':whole_b,'whole_pct':pct(whole_a,whole_b),'cycles_baseline':cycles_a,'cycles_candidate':cycles_b,'cycles_pct':pct(cycles_a,cycles_b),'regression_thresholds':{str(t):sum(r['whole_pct']>t for r in rows) for t in (0,1,2,5,10)},'regressions':sorted((r for r in rows if r['whole_delta']>0),key=lambda r:r['whole_pct'],reverse=True),'memory_differences':memory_diffs,'body_changed_cases':len(body_diffs),'cohort_summaries':cohorts,'artifacts':artifacts}
(out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({k:v for k,v in summary.items() if k not in ('regressions','memory_differences','cohort_summaries','artifacts')},indent=2))
print('largest regressions:')
for r in summary['regressions'][:15]:print(r['kind'],r['placement'],r['operation'],r['whole_baseline'],r['whole_candidate'],round(r['whole_pct'],3))
print('memory differences',len(memory_diffs))
