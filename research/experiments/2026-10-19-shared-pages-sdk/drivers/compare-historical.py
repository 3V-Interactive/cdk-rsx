from pathlib import Path
import hashlib,json,sys
r=Path(__file__).parent
baseline=Path(sys.argv[1]).resolve();candidate=Path(sys.argv[2]).resolve()
def load(arm):
 d=json.loads(((baseline if arm=='baseline' else candidate)/'results.json').read_text());assert d['status']=='passed';return d
a=load('baseline');b=load('candidate')
def index(d):return{(c['control'],c['size']):c for c in d['cohorts']}
x,y=index(a),index(b);assert y.keys() <= x.keys();rows=[];mem=[];totals={}
for k,d in sorted(y.items()):
 c=x[k];assert c['population_counts']==d['population_counts'];assert c['population']['all_populated_records_verified'] and d['population']['all_populated_records_verified'];assert len(c['samples'])==len(d['samples'])
 for f in ['source-before.json','source-after-build.json','source-after-run.json']:
  for archive in [baseline,candidate]:assert (archive/f).read_bytes()==(archive/'source-before.json').read_bytes()
 for old,new in zip(c['samples'],d['samples']):
  for f in ['case','trial','operations','setup_actions','actions','outcomes','inspection_before','inspection_after']:assert old[f]==new[f],(k,f)
  for sample in [old,new]:
   before,after=sample['observer_before'],sample['observer_after'];assert after[0]-before[0]==sample['whole_instructions'];assert after[1]-before[1]==sample['operations'];assert after[4]-before[4]==1;assert int(sample['total_cycles'])>0
  v={'control':k[0],'size':k[1],'case':old['case'],'operations':old['operations'],'baseline_instructions':old['whole_instructions'],'candidate_instructions':new['whole_instructions'],'instruction_change_percent':100*(new['whole_instructions']/old['whole_instructions']-1),'baseline_per_call':old['whole_instructions']/old['operations'],'candidate_per_call':new['whole_instructions']/new['operations'],'baseline_cycles':int(old['total_cycles']),'candidate_cycles':int(new['total_cycles'])};rows.append(v)
  t=totals.setdefault(k[0],{'baseline_instructions':0,'candidate_instructions':0,'updates':0,'intervals':0});t['baseline_instructions']+=old['whole_instructions'];t['candidate_instructions']+=new['whole_instructions'];t['updates']+=old['operations'];t['intervals']+=1
 mem.append({'control':k[0],'size':k[1],'baseline':c['memory'],'candidate':d['memory'],'baseline_population_cycles':c['population']['observed_cycle_debit'],'candidate_population_cycles':d['population']['observed_cycle_debit']})
for t in totals.values():t['instruction_change_percent']=100*(t['candidate_instructions']/t['baseline_instructions']-1)
intervals=sum(t['intervals'] for t in totals.values());updates=sum(t['updates'] for t in totals.values());assert (intervals,updates) in {(24,214),(96,856)}
result={'matched_behavior':True,'counts_per_arm':{'intervals':intervals,'measured_updates':updates},'totals':totals,'rows':rows,'memory_and_population':mem}
(candidate/'comparison.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(totals,indent=2));print('100k distributed per-call:')
for v in rows:
 if v['size']==100000 and 'distributed32' in v['case']:print(v['control'],v['case'],v['baseline_per_call'],v['candidate_per_call'],v['instruction_change_percent'])
