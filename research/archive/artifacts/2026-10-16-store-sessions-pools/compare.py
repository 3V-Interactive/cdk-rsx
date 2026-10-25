#!/usr/bin/env python3
"""Compare exact matched instruction intervals; preserve regressions and units."""
from pathlib import Path
import argparse, collections, hashlib, json, statistics

root=Path(__file__).resolve().parent
parser=argparse.ArgumentParser()
parser.add_argument('--collections',type=Path,required=True)
parser.add_argument('--map',type=Path,required=True)
parser.add_argument('--matched',type=Path,required=True)
parser.add_argument('--mixed',type=Path)
parser.add_argument('--out',type=Path,default=root/'comparison.json')
args=parser.parse_args()

def load(path):
    value=json.loads(path.read_text())
    assert value['status']=='complete',path
    return value

def matched_rows(name,before_path,after_path,fields,body='instructions',inner='loop_instructions'):
    before,after=load(before_path),load(after_path)
    def grouped(report):
        groups=collections.defaultdict(list)
        for sample in report['samples']:
            groups[tuple(sample.get(k) for k in fields)].append(sample)
        return groups
    old,new=grouped(before),grouped(after)
    assert old.keys()==new.keys(),(name,old.keys()-new.keys(),new.keys()-old.keys())
    rows=[]
    for key in sorted(old,key=str):
        a,b=old[key],new[key]
        assert len(a)==len(b)==3,(name,key,len(a),len(b))
        row=dict(zip(fields,key))
        row['body_before']=statistics.median(x[body] for x in a)
        row['body_after']=statistics.median(x[body] for x in b)
        row['body_change_percent']=(row['body_after']/row['body_before']-1)*100
        row['inner_before']=statistics.median(x[inner] for x in a)
        row['inner_after']=statistics.median(x[inner] for x in b)
        row['inner_change_percent']=(row['inner_after']/row['inner_before']-1)*100
        row['body_before_range']=[min(x[body] for x in a),max(x[body] for x in a)]
        row['body_after_range']=[min(x[body] for x in b),max(x[body] for x in b)]
        for side,samples in [('before',a),('after',b)]:
            s=samples[0]
            for attribute in ['operations','unit','examined_rows','returned_rows']:
                if attribute in s:row[attribute]=s[attribute]
            memory=s.get('memory',s.get('memory_after'))
            if memory:
                row['memory_'+side]=memory
        rows.append(row)
    return {'before':str(before_path),'after':str(after_path),'before_sha256':hashlib.sha256(before_path.read_bytes()).hexdigest(),'after_sha256':hashlib.sha256(after_path.read_bytes()).hexdigest(),'observations_per_side':len(before['samples']),'groups':len(rows),'rows':rows}

result={
 'metric':'Median of three identical-workload trials; negative percent means fewer instructions. Body/inner are source-level intervals, not whole-message charges. Pool reservation counters overlap physical allocated bytes; missing baseline counters are N/A.',
 'collections':matched_rows('collections',root/'baseline/collections.json',args.collections,['implementation','size','operation']),
 'map':matched_rows('map',root/'baseline/map-search/results.json',args.map,['implementation','case']),
 'matched':matched_rows('matched',root/'baseline/matched-mofast/results.json',args.matched,['kind','implementation','size','operation']),
}
if args.mixed:
    result['mixed']=matched_rows('mixed',root/'mixed-record/baseline.json',args.mixed,['placement','work','operations'])
args.out.write_text(json.dumps(result,indent=2)+'\n')
for name,cohort in result.items():
    if not isinstance(cohort,dict):continue
    rows=[r for r in cohort['rows'] if 'rsx' in str(r.get('implementation','rsx')) or name=='collections']
    print(name,cohort['observations_per_side'],'observations;',cohort['groups'],'groups')
    for row in sorted(rows,key=lambda r:r['body_change_percent'])[:5]:
        print('best', {k:v for k,v in row.items() if k not in ['memory_before','memory_after']})
    for row in sorted(rows,key=lambda r:r['body_change_percent'],reverse=True)[:5]:
        print('worst',{k:v for k,v in row.items() if k not in ['memory_before','memory_after']})
