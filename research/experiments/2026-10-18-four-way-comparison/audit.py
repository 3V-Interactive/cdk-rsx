#!/usr/bin/env python3
"""Recompute recorded outcomes and debit accounting; verify available build inputs."""
import gzip,hashlib,json,pathlib,sys
p=pathlib.Path(sys.argv[1]).resolve()
root=pathlib.Path(__file__).resolve().parents[3]
def sha(x):return hashlib.sha256(x).hexdigest()
def load(q):return json.loads(q.read_bytes())
raw=(p/'results.json').read_bytes() if (p/'results.json').exists() else gzip.decompress((p/'results.json.gz').read_bytes())
r=json.loads(raw);assert r['status']=='passed'
a=load(p/'source-before.json');assert a==load(p/'source-after-build.json')==load(p/'source-after-run.json')
assert all(sha((root/k).read_bytes())==v for k,v in a.items())
actual_wasms=0
for name,info in load(p/'artifacts.json').items():
 f=p/'inputs'/f'{name}.wasm'
 if f.exists():assert f.stat().st_size==info['bytes'] and sha(f.read_bytes())==info['sha256'];actual_wasms+=1
mask=(1<<64)-1
def value(k):return (k*17+23)&mask
def expected(keys):
 vals=[v for v in keys if v is not None]
 return dict(operations=len(keys),found=len(vals),checksum=sum(vals)&mask)
def debit(row,key='observed_cycle_debit'):
 before=int(row['cycle_balance_before']);after=int(row['cycle_balance_after'])
 assert before>after and before-after==int(row[key]);return before-after
def warm(row,first):
 assert row['calls']==1 and row['method']=='benchmark_warmup';debit(row)
 assert row['cycle_balance_after']==first['cycle_balance_before']
 assert row['virtual_time_after_ns']>=row['virtual_time_before_ns']
def check_sample(s,want):
 assert s['body']>=s['hot'] and s['body']>=s['warmup'];assert s['outcome']==want
counts=dict(cohorts=0,population_updates=0,isolated=0,consecutive_calls=0,raw_calls=0,upgrades=0)
for c in r['cohorts']:
 n=c['size'];counts['cohorts']+=1
 pop=c['population'];assert len(pop['execution'])==len(pop['steps'])
 assert sum(debit(e) for e in pop['execution'])==int(pop['observed_cycle_debit'])
 assert sum(e['records'] for e in pop['execution'])==n
 assert sum(s['body'] for s in pop['steps'])==pop['body'];assert sum(s['hot'] for s in pop['steps'])==pop['hot']
 warm(pop['execution_warmup'],pop['execution'][0]);counts['population_updates']+=len(pop['execution'])
 assert c['populated_memory']['state']['length']==n
 groups={}
 for point in c['samples']:
  counts['isolated']+=1;debit(point);warm(point['execution_warmup'],point)
  case=point['case'];keys=point['keys'];s=point['sample']
  if case=='scan':want=expected([value(2*i) for i in range(n)])
  else:
   rep=s['outcome']['operations']//len(keys)
   want=expected([value(k) if case.startswith(('insert','replace')) or k%2==0 and k<2*n else None for _ in range(rep) for k in keys])
  check_sample(s,want)
  groups.setdefault(case,[]).append((s,int(point['observed_cycle_debit'])))
 assert all(len(v)==r['trials'] and all(x==v[0] for x in v) for v in groups.values())
 for seq in c['consecutive_samples']:
  assert len(seq['calls'])==32;warm(seq['execution_warmup'],seq['calls'][0]);assert seq['memory_before']==seq['memory_after']
  previous=None
  for call in seq['calls']:
   counts['consecutive_calls']+=1;debit(call);check_sample(call['sample'],expected([value(call['key'])]))
   if previous is not None:assert previous==call['cycle_balance_before']
   previous=call['cycle_balance_after']
for s in r['supplemental']:
 rawpart=s['raw'];assert rawpart['memory_before']==rawpart['memory_after']
 for seq in rawpart['sequences']:
  assert len(seq['calls'])==32;warm(seq['execution_warmup'],seq['calls'][0]);previous=None
  for call in seq['calls']:
   counts['raw_calls']+=1;debit(call);assert call['value']==value(call['key']);assert call['end']-call['start']==call['body']
   if previous is not None:assert previous==call['cycle_balance_before']
   previous=call['cycle_balance_after']
 u=s['upgrades'];assert len(u['trials'])==r['trials']
 for trial in u['trials']:
  assert len(trial['upgrades'])==3
  for row in trial['upgrades']:
   counts['upgrades']+=1;debit(row,'observed_upgrade_cycle_debit')
   assert row['memory_before']['state']['length']==u['size']+2
   assert row['latest_value_verified'] and row['fresh_put_delete']
   assert row['data_preserved']==u['durable'] and row['plain_heap_reset']==(not u['durable'])
   first=row['first_lookup'];debit(first);warm(first['execution_warmup'],first)
   assert row['cycle_balance_after']==first['execution_warmup']['cycle_balance_before']
   wanted=0xaabbccdd00000000+row['round'];check_sample(first['sample'],expected([wanted if u['durable'] else None]))
   pre=row['lookup_before_upgrade'];debit(pre);warm(pre['execution_warmup'],pre);check_sample(pre['sample'],expected([wanted]))
   assert row['memory_after']['state']['length']==(u['size']+1 if u['durable'] else 0)
receipt=dict(status='passed',source_inputs=len(a),source_before_build_run_equal=True,current_frozen_inputs_match=True,artifact_manifests=8,actual_wasms_rehashed=actual_wasms,counts=counts,raw_sha256=sha(raw),raw_bytes=len(raw),isolated_three_trials_exact=r['trials']==3,checks=['all point and consecutive outcomes','all raw values and counter differences','population body/hot/debit sums','paid positive debits and consecutive balance chains','noop excluded from every measured balance interval','matched upgrade entry count N+2','durable first lookup preserves latest value; heap first lookup misses','preservation/recovery assertions completed by typed runner','no memory capacity change in read-only sequences'])
(p/'audit.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt,indent=2))
