import collections,gzip,hashlib,json,pathlib,statistics
root=pathlib.Path.cwd();run=pathlib.Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round2/native-map-sdk-app');base=pathlib.Path('/srv/shared/code/icrustmem/rrt/research/performance/sdk-combined-content-app-screen');old=json.loads(gzip.decompress((base/'results.json.gz').read_bytes()));new=json.loads((run/'results.json').read_text());assert old['sizes']==new['sizes']==[100,100000] and old['trials']==new['trials']==3 and old['status']==new['status']=='passed'
cohorts=lambda d:{(c['control'],c['size']):c for c in d['cohorts']}
a,b=cohorts(old),cohorts(new);assert a.keys()==b.keys();rows=[];mem=[];counter=collections.Counter();memory_differences=[]
for key,c in b.items():
 prior=a[key]
 for f in ['target','memory64','persistent','population_counts','distributed_trace_seed']:assert c[f]==prior[f],(key,f)
 assert c['population']['all_populated_records_verified'] and c['population']['calls']==prior['population']['calls']
 for f in ['memory','empty_memory']:
  mem.append({'control':key[0],'size':key[1],'stage':f,'control_bytes':prior[f],'candidate_bytes':c[f]})
  if c[f]!=prior[f]:memory_differences.append(mem[-1])
 samples=lambda x:{(s['case'],s['trial']):s for s in x['samples']}
 x,y=samples(prior),samples(c);assert x.keys()==y.keys()
 for sk,s in y.items():
  p=x[sk]
  for f in ['actions','outcomes','inspection_before','inspection_after','setup_actions','operations']:assert s[f]==p[f],(key,sk,f)
  for f in ['memory_before','memory_after']:
   if s[f]!=p[f]:memory_differences.append({'control':key[0],'size':key[1],'case':sk[0],'trial':sk[1],'stage':f,'control_bytes':p[f],'candidate_bytes':s[f]})
  counter['measured_calls']+=s['operations'];counter['intervals']+=1
 for case in sorted(set(s[0] for s in x)):
  m=lambda d,k:statistics.mean(int(s[k]) for (n,t),s in d.items() if n==case)
  before=m(x,'whole_instructions');after=m(y,'whole_instructions');rows.append({'control':key[0],'size':key[1],'case':case,'control_instructions':before,'candidate_instructions':after,'delta_instructions':after-before,'change_percent':100*(after/before-1),'control_cycles':m(x,'total_cycles'),'candidate_cycles':m(y,'total_cycles')})
summary={}
for name in sorted(set(r['control'] for r in rows)):
 r=[x for x in rows if x['control']==name];whole_a=sum(x['control_instructions'] for x in r);whole_b=sum(x['candidate_instructions'] for x in r);summary[name]={'sum_control_instructions':whole_a,'sum_candidate_instructions':whole_b,'sum_change_percent':100*(whole_b/whole_a-1),'case_min_percent':min(x['change_percent'] for x in r),'case_max_percent':max(x['change_percent'] for x in r),'regressions':[x for x in r if x['delta_instructions']>0]}
receipt={'status':'passed_behavior','runtime_source':'e757e4888d525c2a10c6cbcee656bab5cf6ca0c4','source_commit':(run/'source-commit.txt').read_text().strip(),'control_source':'3a2c1606ce0dbcf23fadbaeb92777dd63c060ead','sizes':new['sizes'],'trials':3,'rows':len(rows),'counts':dict(counter),'exact_actions_outcomes_inspections':True,'reported_memory_identical':not memory_differences,'memory_differences':memory_differences,'controls':summary,'rows_data':rows,'memory':mem,'all_sources_unchanged':json.loads((run/'source-before.json').read_text())==json.loads((run/'source-after-build.json').read_text())==json.loads((run/'source-after-run.json').read_text()),'input_sha256':{'control_results':hashlib.sha256((base/'results.json.gz').read_bytes()).hexdigest(),'candidate_results':hashlib.sha256((run/'results.json').read_bytes()).hexdigest()}}
assert receipt['all_sources_unchanged'];(run/'comparison.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps({k:v for k,v in receipt.items() if k not in ['rows_data','memory','memory_differences']},indent=2))
