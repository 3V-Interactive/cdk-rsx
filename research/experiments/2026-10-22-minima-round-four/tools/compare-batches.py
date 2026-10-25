#!/usr/bin/env python3
"""Compare the new direct batch-query lane; no builds or IC executions."""
import argparse,csv,hashlib,json,gzip
from fractions import Fraction
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--before',type=Path,required=True);p.add_argument('--after',type=Path,required=True);p.add_argument('--out',type=Path,required=True);a=p.parse_args()
sha=lambda b:hashlib.sha256(b).hexdigest();load=lambda p:json.loads(p.read_bytes())
PIN='2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'
inputs=[]
def pin(path,expected=None):
 b=path.read_bytes();digest=sha(b)
 assert expected is None or digest==expected
 inputs.append({'path':str(path.resolve()),'bytes':len(b),'sha256':digest})
 return digest
before,after=[load(p/'results.json') for p in [a.before,a.after]]
assert before['status']==after['status']=='PASS'
assert len(before['rows'])==len(after['rows'])==48
assert before['population']==after['population']=='100000'
assert before['artifact']['features']==after['artifact']['features']==[]
assert before['artifact']['interfaceSha256']==after['artifact']['interfaceSha256']
assert before['samples']==after['samples']==32 and before['starts']==after['starts']
def provenance(result):
 manifest=load(Path(result['artifact']['manifestPath']))
 root=Path(manifest['canonicalBuild']['manifest_path']).parent.parent.parent
 return {str(Path(r['path']).relative_to(root)):(r['bytes'],r['sha256']) for r in result['provenance']}
assert provenance(before)==provenance(after)
for directory in [a.before,a.after]:
 result=load(directory/'results.json');pin(directory/'results.json')
 artifact=result['artifact']
 for field,expected in [('manifestPath','manifestSha256'),('wasmPath','wasmSha256'),('interfacePath','interfaceSha256')]:pin(Path(artifact[field]),artifact[expected])
 runtime=load(directory/'session/receipt.json');assert runtime['binarySha256']==PIN
 pin(directory/'session/receipt.json');pin(directory/'session/shutdown.json')
 s=load(directory/'session/shutdown.json');assert s['exitCode']==0 and s.get('signal') is None and s.get('teardownError') is None
 assert all(x['observerInstructionDelta']=='0' for x in load(directory/'results.json')['profiles'])
rows=[]
for x,y in zip(before['rows'],after['rows']):
 for key in ['label','method','kind','pattern','count','grouped','samples','starts','oracles']:assert x[key]==y[key],(x['label'],key)
 clean=lambda rs:[{k:v for k,v in r.items() if k!='body_instructions'} for r in rs]
 assert clean(x['replies'])==clean(y['replies'])
 # Raw execution statistics are independently re-summed from each capture.
 for r in [x,y]:
  path=Path(r['tracePath']);path=path/'trace.json.gz' if path.is_dir() else path
  if path.name=='receipt.json':path=path.with_name('trace.json.gz')
  compressed=path.read_bytes();receipt=load(path.with_name('receipt.json'));raw=gzip.decompress(compressed)
  assert sha(compressed)==receipt['gzipSha256'] and sha(raw)==receipt['rawSha256']
  trace=json.loads(raw);ex=trace['executions']
  assert not trace['truncated'] and int(trace['dropped_executions'])==0
  assert int(trace['dropped_instructions'])==0 and not trace['dropped_instructions_incomplete']
  assert not trace['runtime_costs_truncated'] and not trace['runtime_cost_totals_incomplete']
  assert len(ex)==32
  counts=lambda spans:sum(int(end)-int(start) for start,end in spans)
  fields={'instructions':[int(e['instructions']) for e in ex],
          'heapPageFees':[int(e['page_access_instructions']) for e in ex],
          'accessedHeapRegions':[counts(e['accessed_pages']) for e in ex],
          'dirtyHeapRegions':[counts(e['dirty_pages']) for e in ex],
          'bodyCounter0':[int(reply['body_instructions']) for reply in r['replies']]}
  for e in ex:
   assert e['disposition']['state']=='committed' and e['attempt']['status']=='completed'
   assert e['api_type']=='update' and e['function']=='canister_update lookup' and e['outcome']=='reply'
   assert not e['detail_truncated']
   assert int(e['page_access_instructions'])==80000*(counts(e['accessed_pages'])+counts(e['dirty_pages']))
  for key,values in fields.items():
   assert Fraction(r[key]['mean'])==Fraction(sum(values),len(values))
   assert int(r[key]['total'])==sum(values) and int(r[key]['min'])==min(values) and int(r[key]['max'])==max(values)
 m={}
 for key in ['instructions','bodyCounter0','heapPageFees','accessedHeapRegions','dirtyHeapRegions']:
  l,r=Fraction(x[key]['mean']),Fraction(y[key]['mean']);m[key]={'before':str(l),'after':str(r),'delta':str(r-l),'percent':float(100*(r-l)/l) if l else None}
 rows.append({'label':x['label'],'kind':x['kind'],'pattern':x['pattern'],'count':x['count'],'grouped':x['grouped'],'metrics':m,'businessRepliesEqual':True,'apiChange':bool(x['grouped'])})
a.out.mkdir(exist_ok=False)
summary={k:{'lower':sum(Fraction(r['metrics'][k]['delta'])<0 for r in rows),'equal':sum(Fraction(r['metrics'][k]['delta'])==0 for r in rows),'higher':sum(Fraction(r['metrics'][k]['delta'])>0 for r in rows)} for k in ['instructions','heapPageFees']}
report={'status':'PASS','scope':'48 new query cases over100k keys,32 fresh calls. Grouped before is the old scalar fallback; all preparation is in endpoints. No no-op subtraction. Profiles are separate.','sourceResults':{'before':str(a.before.resolve()),'after':str(a.after.resolve())},'rows':rows,'summary':summary,'inputPins':inputs,'profileScope':'Runner validates all three bounded profile ledgers; independent reviewer receipt is separate. This comparator replays complete primary ledgers only.'}
(a.out/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
with (a.out/'functions.csv').open('w') as f:
 w=csv.writer(f);w.writerow(['label','grouped','before_instructions','after_instructions','instruction_delta','percent','heap_fee_delta'])
 for r in rows:
  m=r['metrics'];w.writerow([r['label'],r['grouped'],m['instructions']['before'],m['instructions']['after'],m['instructions']['delta'],m['instructions']['percent'],m['heapPageFees']['delta']])
print(json.dumps({'status':'PASS','summary':summary}))
