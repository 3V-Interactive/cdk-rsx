#!/usr/bin/env python3
"""Compare frozen matched endpoint campaigns, preserving every measured call."""
import collections,gzip,json,pathlib,statistics,sys
baseline,candidate,output=map(pathlib.Path,sys.argv[1:])
def load(root):
 p=root/'results.json'
 return json.loads(p.read_bytes() if p.exists() else gzip.decompress((root/'results.json.gz').read_bytes()))
a,b=load(baseline),load(candidate)
assert a['status']==b['status']=='passed'
assert a['sizes']==b['sizes'] and a['trials']==b['trials']
def cohorts(data):return {(c['control'],c['size']):c for c in data['cohorts']}
aa,bb=cohorts(a),cohorts(b);assert aa.keys()==bb.keys()
rows=[];memory=[]
for key in sorted(aa):
 old,new=aa[key],bb[key]
 assert old['target']==new['target'] and old['population_counts']==new['population_counts']
 os={(s['case'],s['trial']):s for s in old['samples']};ns={(s['case'],s['trial']):s for s in new['samples']};assert os.keys()==ns.keys()
 grouped=collections.defaultdict(list)
 for pair in sorted(os):
  x,y=os[pair],ns[pair]
  for field in ['case','trial','operations','actions','outcomes','inspection_before','inspection_after']:
   assert x[field]==y[field],(key,pair,field)
  grouped[pair[0]].append((x,y))
 for case,pairs in sorted(grouped.items()):
  calls=sum(x['operations'] for x,y in pairs)
  av=sum(x['whole_instructions'] for x,y in pairs)/calls
  bv=sum(y['whole_instructions'] for x,y in pairs)/calls
  rows.append(dict(control=key[0],size=key[1],case=case,trials=len(pairs),calls=calls,baseline_whole_mean=av,candidate_whole_mean=bv,change_percent=(bv/av-1)*100,baseline_cycles_mean=sum(int(x['total_cycles']) for x,y in pairs)/calls,candidate_cycles_mean=sum(int(y['total_cycles']) for x,y in pairs)/calls,baseline_whole_totals=[x['whole_instructions'] for x,y in pairs],candidate_whole_totals=[y['whole_instructions'] for x,y in pairs]))
 memory.append(dict(control=key[0],size=key[1],population_counts=old['population_counts'],baseline=old['memory'],candidate=new['memory'],baseline_population=old['population'],candidate_population=new['population']))
result=dict(status='passed',baseline=str(baseline),candidate=str(candidate),same_actions_outcomes_and_state=True,rows=rows,memory_and_population=memory)
output.mkdir(parents=True,exist_ok=True)
(output/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
lines=['# Matched current wasm64 application comparison','', 'Whole generated synchronous endpoint instructions are primary. Means include every call; cycles and capacities remain separate. Trials share the same inputs and population history; the recorded trial and actual-call counts define each denominator. All baseline/candidate actions, outcomes and inspected state match. Upstream remains the independent wasm32 control.','', '| Control | Population size | Trace | Calls | Baseline instructions/call | Candidate instructions/call | Change |','|---|---:|---|---:|---:|---:|---:|']
for r in rows:
 if 'distributed' in r['case']:
  lines.append(f"| {r['control']} | {r['size']:,} | {r['case']} | {r['calls']} | {r['baseline_whole_mean']:,.2f} | {r['candidate_whole_mean']:,.2f} | {r['change_percent']:+.2f}% |")
lines+=['','Every ordinary scenario, separate cycle debit and post-population capacity is retained in [comparison.json](comparison.json). Improvements and regressions must be assessed across the complete rows; no no-op subtraction or body-only inference is used.']
(output/'comparison.md').write_text('\n'.join(lines)+'\n')
print(json.dumps({'status':'passed','rows':len(rows),'matched_calls':sum(r['calls'] for r in rows),'output':str(output)}))
