#!/usr/bin/env python3
"""Alternate independent-process native kernel trials and separate byte counters."""
import argparse,csv,hashlib,json,statistics,subprocess
from pathlib import Path
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--control',required=True,type=Path)
parser.add_argument('--candidate',required=True,type=Path)
parser.add_argument('--out-dir',required=True,type=Path)
parser.add_argument('--trials',type=int,default=5)
parser.add_argument('--scopes',type=int,default=4000)
a=parser.parse_args()
a.out_dir.mkdir(parents=True,exist_ok=True)
bins={'control':a.control.resolve(),'direct':a.candidate.resolve()}
fields=['case','mode','scopes','repeats','trial','slot_bytes','elapsed_ns','read_calls','read_bytes','write_calls','write_bytes','borrow_calls','borrow_bytes','borrow_mut_calls','borrow_mut_bytes','region_calls']
rows=[]
order=[]
for name in ['8','64','304','1632','own304','own1632','65536']:
    for mode in ['read','edit']:
        for repeats in [1,16]:
            for phase,trials in [('timing',a.trials),('counts',1)]:
                for trial in range(trials):
                    variants=['control','direct'] if trial%2==0 else ['direct','control']
                    for variant in variants:
                        argv=[str(bins[variant]),name,mode,str(a.scopes),str(repeats),str(trial),phase]
                        result=subprocess.run(argv,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,check=True)
                        data=result.stdout.splitlines()
                        assert len(data)==2,(argv,result.stdout)
                        assert data[1]=='capture,'+str(phase=='counts').lower()
                        values=next(csv.reader([data[0]]))
                        assert len(values)==len(fields)
                        row=dict(zip(fields,values))
                        for f in fields[2:]: row[f]=int(row[f])
                        row.update(variant=variant,phase=phase)
                        rows.append(row)
                        order.append(argv)
with (a.out_dir/'raw.csv').open('w') as out:
    writer=csv.DictWriter(out,fieldnames=['variant','phase']+fields)
    writer.writeheader();writer.writerows(rows)
summary=[]
for key in sorted({(r['case'],r['mode'],r['repeats']) for r in rows}):
    case,mode,repeats=key
    med={v:statistics.median(r['elapsed_ns'] for r in rows if r['phase']=='timing' and r['variant']==v and (r['case'],r['mode'],r['repeats'])==key) for v in bins}
    counts={v:next(r for r in rows if r['phase']=='counts' and r['variant']==v and (r['case'],r['mode'],r['repeats'])==key) for v in bins}
    summary.append({'case':case,'mode':mode,'repeats':repeats,'control_median_ns':med['control'],'direct_median_ns':med['direct'],'ratio':med['direct']/med['control'],'control_backend_read_bytes':counts['control']['read_bytes'],'direct_backend_read_bytes':counts['direct']['read_bytes']})
(a.out_dir/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
receipt={'binary_sha256':{k:hashlib.sha256(p.read_bytes()).hexdigest() for k,p in bins.items()},'trials':a.trials,'scopes':a.scopes,'cases':len(summary),'processes':len(rows),'argv':order,'all_checks_passed':True,'timing_capture':False,'counter_capture_separate':True}
(a.out_dir/'run-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print('case,mode,repeats,control_median_ns,direct_median_ns,ratio,control_read_bytes,direct_read_bytes')
for row in summary: print(','.join(map(str,row.values())))
