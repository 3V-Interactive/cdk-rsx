#!/usr/bin/env python3
"""Post-run presentation and compiler-closure audit; not a measured input."""
import csv,hashlib,json,re
from pathlib import Path
here=Path(__file__).resolve().parent; evidence=here.parent
root=next(p for p in here.parents if (p/'AGENTS.md').is_file())
experiment=root/'research/experiments/2026-10-17-round2-profile'
r=json.loads((evidence/'results.json').read_text()); manifest=json.loads((evidence/'source-manifest.json').read_text())
compiled={}
for depfile in sorted((evidence/'dep-info').glob('*.d')):
 line=depfile.read_text().splitlines()[0]; paths=line.split(': ',1)[1].split()
 for p in paths:
  f=Path(p); rel=str(f.relative_to(experiment)); assert rel in manifest,('outside frozen source closure',p)
  actual=hashlib.sha256(f.read_bytes()).hexdigest(); assert actual==manifest[rel],('source changed',rel)
  compiled[rel]=actual
(here/'compiler-closure.json').write_text(json.dumps({'status':'pass','source_manifest_sha256':hashlib.sha256((evidence/'source-manifest.json').read_bytes()).hexdigest(),'dep_info_files':len(list((evidence/'dep-info').glob('*.d'))),'compiled_local_inputs':len(compiled),'files':dict(sorted(compiled.items()))},indent=2)+'\n')
flags={(x['kind'],x['placement'],str(x['size']),x['case'],x['mode'],str(x['trial'])):x['trace_enabled'] for x in r['samples']}
rows=[]
for row in csv.DictReader((evidence/'analysis/footprints.csv').open()):
 key=tuple(row[k] for k in ['kind','placement','size','case','mode','trial']); enabled=flags[key]
 if not enabled:continue
 rows.append(row|{'trace_enabled':True})
with (here/'observed-footprints.csv').open('w') as f:
 w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
ordinary={}
for row in csv.DictReader((root/'bench/results/2026-10-17-005041/merged/summary.csv').open()):
 ordinary[(row['kind'],row['placement'],int(row['size']),row['operation'])]=row
samples={}
for x in r['samples']:
 if x['trial']==1:samples.setdefault((x['kind'],x['placement'],x['size'],x['case']),{})[x['mode']]=x
rows=[]
for key,modes in sorted(samples.items()):
 b=ordinary[key];o=modes['ordinary']['measurement'];c=modes['control']['measurement'];p=modes['profile']['measurement']
 rows.append(dict(zip(['kind','placement','size','case'],key))|{'accepted_body':int(b['body_instructions']),'ordinary_body':o['instructions'],'prepared_control_body':c['instructions'],'profile_body':p['instructions'],'profile_vs_control_pct':(p['instructions']/c['instructions']-1)*100,'trace_enabled':modes['profile']['trace_enabled']})
with (here/'paired-costs.csv').open('w') as f:
 w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
(here/'provenance.json').write_text(json.dumps({'script_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),'results_sha256':hashlib.sha256((evidence/'results.json').read_bytes()).hexdigest(),'source_manifest_sha256':hashlib.sha256((evidence/'source-manifest.json').read_bytes()).hexdigest(),'frozen_analyzer_sha256':hashlib.sha256((experiment/'analysis/analyze.py').read_bytes()).hexdigest(),'note':'Presentation only. Disabled traces omitted from footprint CSV: no observation is not zero accessed pages. Gross instrumented costs are not uninstrumented phase shares.'},indent=2)+'\n')
print('compiler closure',len(compiled),'local inputs;',len(rows),'paired cost groups')
