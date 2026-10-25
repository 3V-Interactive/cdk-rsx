#!/usr/bin/env python3
"""Compare exact same growth work, complete instructions, fees and latency."""
import argparse,hashlib,json,pathlib
from fractions import Fraction
p=argparse.ArgumentParser();p.add_argument('baseline');p.add_argument('candidate');p.add_argument('--out',required=True);a=p.parse_args()
bp=pathlib.Path(a.baseline);cp=pathlib.Path(a.candidate);before=json.loads(bp.read_text());after=json.loads(cp.read_text());out=pathlib.Path(a.out);out.mkdir()
assert before['status']==after['status']=='PASS'
for key in ['fixture','samples','config','host']:assert before[key]==after[key],key
assert before['artifact']['interfaceSha256']==after['artifact']['interfaceSha256'],'Public Wire changed'
assert before['session']['binarySha256']==after['session']['binarySha256'],'Server changed'
for key in ['populationVerification','accuracy','discoveryAccuracy','usefulAccuracy','growthAccuracy','finalAccuracy','finalGrowthAccuracy','longResolution']:
 assert before[key]==after[key],key+' exact business/oracle results'
for key in ['readingSessions','reports','observedCategories','identicalCohortsExactRegisterEquality','accuracy']:
 assert before['growthSetup'][key]==after['growthSetup'][key],key+' setup'
assert [(x['label'],x['calls'])for x in before['growthSetup']['chunks']]==[(x['label'],x['calls'])for x in after['growthSetup']['chunks']]
assert before['population']['batches']==after['population']['batches'];assert before['population']['config']==after['population']['config'];assert before['population']['stats']==after['population']['stats']
for key in ['status','fixture','exactly64ObservedCategoriesAdmitted','category65RejectsBeforeMutation','originalLatestRetryStillSucceeds','rejectedSequenceAvailableForExistingCategory','accuracy']:
 assert before['engagementCapacity'][key]==after['engagementCapacity'][key],key+' actual64/65 capacity fixture'
assert [(x['name'],x['status'])for x in before['lifecycle']]==[(x['name'],x['status'])for x in after['lifecycle']]
assert len(before['rows'])==len(after['rows'])
def delta(b,c):
 b=Fraction(b);c=Fraction(c);return {'before':str(b),'after':str(c),'difference':str(c-b),'percent':float((c/b-1)*100)if b else None}
rows=[]
for x,y in zip(before['rows'],after['rows']):
 for key in ['label','samples','calls','callsPerSample','replies']:assert x[key]==y[key],(x['label'],key)
 functions={}
 assert x['functions'].keys()==y['functions'].keys()
 for name,f in x['functions'].items():
  g=y['functions'][name];assert f['calls']==g['calls'];functions[name]={'calls':f['calls'],'instructions':delta(f['instructions']['mean'],g['instructions']['mean']),'pageFees':delta(f['pageFees']['mean'],g['pageFees']['mean'])}
 rows.append({'label':x['label'],'samples':x['samples'],'calls':x['calls'],'profile':bool(x.get('profiles')),'instructions':delta(x['instructions']['mean'],y['instructions']['mean']),'heapPageFees':delta(x['heapPageFees']['mean'],y['heapPageFees']['mean']),'functions':functions,'latencyMillisBefore':x['latencyMillis'],'latencyMillisAfter':y['latencyMillis']})
setup={phase:{key:delta(before[phase][key],after[phase][key])for key in ['instructions','pageFees']}for phase in ['population','growthSetup']}
result={'status':'PASS','scope':'Exact same forum growth contracts, seed calls, host source, samples, physical calls, business replies and independent oracle results. Negative cost deltas are cheaper; complete costs include page charges. Profiles are separate diagnostics.','baseline':{'path':str(bp),'sha256':hashlib.sha256(bp.read_bytes()).hexdigest(),'artifact':before['artifact']},'candidate':{'path':str(cp),'sha256':hashlib.sha256(cp.read_bytes()).hexdigest(),'artifact':after['artifact']},'setup':setup,'rows':rows,'capacity':{'before':before['beforeLifecycle']['status']['memory_metrics'],'after':after['beforeLifecycle']['status']['memory_metrics']}}
(out/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
lines=['# Same-feature forum growth comparison','','Complete instructions include protocol, replies, cleanup and page charges. Negative cost deltas are cheaper.','','| Scenario | Samples | Calls | Before instructions/sample | After instructions/sample | Cost delta |','| --- | ---: | ---: | ---: | ---: | ---: |']
for row in rows:
 if row['profile']:continue
 m=row['instructions'];lines.append(f"| {row['label']} | {row['samples']} | {row['calls']} | {float(Fraction(m['before'])):,.4f} | {float(Fraction(m['after'])):,.4f} | {m['percent']:+.3f}% |")
for phase in ['population','growthSetup']:
 d=setup[phase]['instructions'];lines+=['',f"{phase}: {d['before']} → {d['after']} instructions ({d['percent']:+.3f}%)."]
lines+=['',result['scope'],''];(out/'comparison.md').write_text('\n'.join(lines))
print(json.dumps({'status':'PASS','rows':len(rows),'setup':setup},indent=2))
