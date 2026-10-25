#!/usr/bin/env python3
"""Validate and summarize diagnostic JSON; never infer IC charges from page unions."""
import argparse,csv,json,hashlib,statistics
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('input',type=Path);p.add_argument('output',type=Path);a=p.parse_args()
r=json.loads(a.input.read_text());assert r['status']=='complete';a.output.mkdir(parents=True,exist_ok=True)
rows=r['samples'];assert len(rows)==r['expected_samples'];assert all(x['verified'] for x in rows)

def category(name):
 for prefix in ['Memory','Runtime','Store','Sequence','Node','Map','RTree']:
  if name.startswith(prefix):return prefix
 return 'ScopeBindingOther'

def pages(start,length,width):
 return set(range(start//width,(start+length-1)//width+1)) if length else set()

def emit(name,items):
 if not items:return
 with (a.output/name).open('w') as f:
  w=csv.DictWriter(f,fieldnames=list(items[0]));w.writeheader();w.writerows(items)
summary=[];phase_rows=[];events=[];footprints=[];groups={}
for row in rows:
 key=(row['kind'],row['placement'],row['size'],row['case'],row['mode']);groups.setdefault(key,[]).append(row)
 profile=row['profile']
 if not profile:continue
 assert not profile['overflow'] and not profile['unfinished_depth'] and not profile['trace']['dropped']
 for ledger,root in [('phases','EndpointBody'),('operation_phases','Operation')]:
  phases=profile[ledger]; names=[p['name'] for p in phases];assert len(names)==len(set(names))
  assert all(p['exclusive']<=p['inclusive'] for p in phases)
  if not phases:continue
  span=next(p for p in phases if p['name']==root)
  assert sum(p['exclusive'] for p in phases)==span['inclusive']
  limit=row['measurement']['instructions' if ledger=='phases' else 'loop_instructions']
  assert span['inclusive']<=limit
  for phase in phases:
   phase_rows.append(dict(zip(['kind','placement','size','case','mode'],key))|{'trial':row['trial'],'ledger':ledger,'phase':phase['name'],'category':category(phase['name']),'calls':phase['calls'],'inclusive':phase['inclusive'],'exclusive':phase['exclusive']})
 if row.get('trace_enabled'):assert profile['trace']['events'],'missing backend hooks'
 else:assert not profile['trace']['events'],'unexpected trace events'
 if row['trial']!=0 and row['trial']!=1:continue
 # Keep one exact repeat's chronological footprint. Rows below label observed
 # range overlap, which is not sufficient to reconstruct hidden IC bytemaps.
 seen={};writes={};counts={}
 for i,event in enumerate(profile['trace']['events']):
  kind=event['kind'];space='retained-wasm' if kind<=4 else 'stable';growth=kind in [4,7]
  write=kind in [2,6];start=event['native_address'];length=event['len']
  ps=pages(start,length,4096) if not growth else set();rs=pages(start,length,65536) if not growth else set()
  old=seen.setdefault((space,4096),set());oldr=seen.setdefault((space,65536),set());oldw=writes.setdefault(space,set())
  item=dict(zip(['kind','placement','size','case','mode'],key))|{'trial':row['trial'],'event':i,'backend_kind':kind,'phase':profile['phase_names'][event['phase']] if event['phase']<len(profile['phase_names']) else 'None','space':space,'offset':event['offset'],'native_address':start,'other_address':event['other_address'],'bytes_requested':length,'start_instructions':event['start_instructions'],'inclusive_instructions':event['instructions'],'observed_new_4k_pages':len(ps-old),'observed_new_64k_regions':len(rs-oldr),'overlaps_prior_observed_pages':bool(ps&old),'overlaps_prior_observed_writes':bool(ps&oldw),'growth_excluded_from_unions':growth}
  events.append(item);old.update(ps);oldr.update(rs)
  if write:oldw.update(ps)
  if not growth:counts[space]=counts.get(space,0)+length
  if event['other_address'] and not growth:
   # A read copies into scratch; a write copies from scratch. This is a
   # separate observed Wasm range, not necessarily another source-page fault.
   for width in [4096,65536]:seen.setdefault(('copy-buffer-wasm',width),set()).update(pages(event['other_address'],length,width))
 for space in ['retained-wasm','stable','copy-buffer-wasm']:
  footprints.append(dict(zip(['kind','placement','size','case','mode'],key))|{'trial':row['trial'],'space':space,'observed_4k_pages':len(seen.get((space,4096),set())),'observed_64k_regions':len(seen.get((space,65536),set())),'requested_bytes_with_repetition':counts.get(space,0)})
for key,samples in sorted(groups.items()):
 body=[x['measurement']['instructions'] for x in samples];inner=[x['measurement']['loop_instructions'] for x in samples]
 assert len(set(body))==1 and len(set(inner))==1,('non-repeatable',key)
 summary.append(dict(zip(['kind','placement','size','case','mode'],key))|{'trials':len(samples),'body_instructions':body[0],'operation_instructions':inner[0]})
emit('summary.csv',summary);emit('phases.csv',phase_rows);emit('ordered-events.csv',events);emit('footprints.csv',footprints)
(a.output/'validation.json').write_text(json.dumps({'status':'pass','input_sha256':hashlib.sha256(a.input.read_bytes()).hexdigest(),'samples':len(rows),'groups':len(groups),'phase_rows':len(phase_rows),'event_rows':len(events),'limitations':['Gross phase instrumentation; bounded cases also trace. Not uninstrumented shares.','Observed range unions do not establish charged IC pages; prior SDK/heap/stack accesses are incomplete.','Retained lends can contain callback work; event durations overlap.','Growth records excluded from read/write footprint.']},indent=2)+'\n')
print('validated',len(rows),'samples;',len(groups),'groups')
