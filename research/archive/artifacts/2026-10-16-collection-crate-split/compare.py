#!/usr/bin/env python3
"""Compare all unchanged benchmark cases, retaining exact counter and memory deltas."""
from pathlib import Path
import csv,hashlib,json,statistics
out=Path(__file__).resolve().parent
repo=next(p for p in out.parents if (p/'ver1/Cargo.toml').exists())
previous=repo/'research/artifacts/2026-10-16-store-sessions-pools'
cohorts=[('collections',previous/'accepted-affinity/collections.json',out/'collections.json'),('map100k',previous/'map-search/results.json',out/'map-search/results.json'),('mixed',previous/'mixed-record/final.json',out/'mixed-record/results.json')]
rows=[];evidence={}
hashfile=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()

def key(cohort,s):
    if cohort=='collections':return (s['implementation'],s['size'],s['operation'],s['operations'])
    if cohort=='map100k':return (s['implementation'],100000,s['case'],s.get('operations',1))
    return (s['placement'],8192,s['work'],s['operations'])

def groups(cohort,r):
    d={}
    for s in r['samples']:
        assert s['verified'],s
        d.setdefault(key(cohort,s),[]).append(s)
    for k,g in d.items():
        assert sorted(s['trial'] for s in g)==[1,2,3],k
        assert len({s['instructions'] for s in g})==1,('non-deterministic body',k)
        assert len({s['loop_instructions'] for s in g})==1,('non-deterministic inner',k)
    return d

for cohort,bp,ap in cohorts:
    b,a=(json.loads(p.read_text()) for p in (bp,ap))
    assert b['status']==a['status']=='complete'
    assert b['trials']==a['trials']==3
    for field in ['workload','metric']:
        assert b[field]==a[field],(cohort,field)
    for field in ['pocketic_sha256','pocketic_version']:
        assert b['provenance'][field]==a['provenance'][field],(cohort,field)
    bg,ag=groups(cohort,b),groups(cohort,a)
    assert bg.keys()==ag.keys(),cohort
    evidence[cohort]={'before':str(bp.relative_to(repo)),'before_sha256':hashfile(bp),'after':str(ap.relative_to(repo)),'after_sha256':hashfile(ap),'groups':len(bg),'observations_per_side':len(b['samples'])}
    for k in sorted(bg):
        bv,av=bg[k][0],ag[k][0]
        row={'cohort':cohort,'implementation':k[0],'size':k[1],'case':k[2],'operations':k[3],'before':bv['instructions'],'after':av['instructions'],'delta':av['instructions']-bv['instructions'],'percent':100*(av['instructions']/bv['instructions']-1),'before_inner':bv['loop_instructions'],'after_inner':av['loop_instructions'],'inner_percent':100*(av['loop_instructions']/bv['loop_instructions']-1)}
        if cohort=='collections':
            row['memory_identical']=bv['memory']==av['memory']
            row['before_memory']=bv['memory'];row['after_memory']=av['memory']
        elif cohort=='map100k':
            # Search rows time one complete invocation; their runner records no
            # per-call memory snapshot. Do not invent memory evidence for them.
            row['before_memory']=bv.get('memory_after');row['after_memory']=av.get('memory_after')
            row['examined_rows']=bv['examined_rows'];row['returned_rows']=bv['returned_rows']
        else:
            row['memory_identical']=bv['before']==av['before'] and bv['after']==av['after'] and bv['before_capacity']==av['before_capacity'] and bv['after_capacity']==av['after_capacity']
            row['before_memory']=bv['after'];row['after_memory']=av['after']
            assert bv['checksum']==av['checksum'],k
        memory_fields={'collections':['empty_memory','memory'],'map100k':['memory_before','memory_after','memory_delta'],'mixed':['before','after','before_capacity','after_capacity']}[cohort]
        memory_differences=[]
        for bs,as_ in zip(sorted(bg[k],key=lambda s:s['trial']),sorted(ag[k],key=lambda s:s['trial'])):
            assert bs.keys()==as_.keys(),(k,'sample fields differ')
            for field in bs:
                if field in {'instructions','loop_instructions'}:continue
                if field in memory_fields:
                    if bs[field]!=as_[field]:memory_differences.append({'trial':bs['trial'],'field':field,'before':bs[field],'after':as_[field]})
                else:assert bs[field]==as_[field],(k,bs['trial'],field)
        row['memory_measured']=any(field in bv for field in memory_fields)
        row['memory_identical']=(not memory_differences) if row['memory_measured'] else None
        row['memory_differences']=memory_differences
        rows.append(row)
rsx=[r for r in rows if r['cohort']!='map100k' or r['implementation'].startswith('rsx-')]
record={'status':'complete','metric':'source-level measured body instructions per timed call (build is cumulative across its messages); each number is the identical median of three trials','evidence':evidence,'groups':len(rows),'rsx_groups':len(rsx),'all_measured_memory_identical':all(r['memory_identical'] for r in rows if r['memory_measured']),'groups_with_memory':sum(r['memory_measured'] for r in rows),'summary':{'median_percent':statistics.median(r['percent'] for r in rsx),'min_percent':min(r['percent'] for r in rsx),'max_percent':max(r['percent'] for r in rsx),'more_than_one_percent_regressions':sum(r['percent']>1 for r in rsx)},'rows':rows}
(out/'comparison.json').write_text(json.dumps(record,indent=2)+'\n')
fields=sorted(set().union(*(r.keys() for r in rows)) - {'before_memory','after_memory','memory_differences'})
with (out/'all-cases.csv').open('w') as f:
    writer=csv.DictWriter(f,fieldnames=fields,extrasaction='ignore');writer.writeheader();writer.writerows(rows)
print(json.dumps({k:v for k,v in record.items() if k not in {'rows','evidence'}},indent=2))
for r in sorted(rsx,key=lambda r:r['percent'],reverse=True)[:12]:print(r['cohort'],r['implementation'],r['size'],r['case'],r['before'],r['after'],round(r['percent'],3),r['memory_identical'])
