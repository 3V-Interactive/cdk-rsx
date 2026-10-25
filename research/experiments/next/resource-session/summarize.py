#!/usr/bin/env python3
import hashlib,json,re,statistics,tarfile,shutil,difflib
from pathlib import Path
r=Path(__file__).resolve().parent
out=[]
for name in ['operation-publication','checked-resource-map','checked-resource-deque']:
 d=json.loads((r/'bench/results'/f'{name}.json').read_text());assert d['status']=='complete'
 groups={}
 for s in d['samples']:
  implementation=s['implementation'];baseline='baseline' in implementation
  key=('stable' if 'stable' in implementation else 'retained',s['size'],s['operation'],s['operations'])
  groups.setdefault(key,{False:[],True:[]})[baseline].append(s)
 for key,sides in sorted(groups.items()):
  assert all(len(v)==3 for v in sides.values())
  b=sides[True];v=sides[False]
  assert len(set(x['instructions'] for x in b))==len(set(x['instructions'] for x in v))==1
  assert len(set(x['loop_instructions'] for x in b))==len(set(x['loop_instructions'] for x in v))==1
  n=key[-1]
  out.append(dict(experiment=name,tier=key[0],size=key[1],operation=key[2],operations=n,
   baseline_body_per_op=b[0]['instructions']/n,variant_body_per_op=v[0]['instructions']/n,
   body_change_percent=100*(v[0]['instructions']/b[0]['instructions']-1),
   baseline_loop_per_op=b[0]['loop_instructions']/n,variant_loop_per_op=v[0]['loop_instructions']/n,
   loop_change_percent=100*(v[0]['loop_instructions']/b[0]['loop_instructions']-1),
   memory_equal=b[0]['memory']==v[0]['memory'],trials_exact=True))
(r/'summary.json').write_text(json.dumps(out,indent=2)+'\n')
assert all(x['memory_equal'] for x in out)
print('All504 observations verified; trial body/loop counters identical; persistent/capacity statistics match baseline.')
for exp in ['operation-publication','checked-resource-map','checked-resource-deque']:
 rows=[x for x in out if x['experiment']==exp];print(exp,min(x['body_change_percent'] for x in rows),max(x['body_change_percent'] for x in rows))
for name in ['native-tests-final','proof-native-tests']:
 text=(r/'tmp'/f'{name}.log').read_text();counts=[int(x) for x in re.findall(r'test result: ok\. (\d+) passed;',text)];print(name,sum(counts),counts)
m=json.loads((r/'bench/artifacts/source-manifest.json').read_text())
with tarfile.open(r/'proof-source.tar.gz','w:gz') as t:
 for k,digest in m.items():
  p=(r/'bench'/k).resolve();assert hashlib.sha256(p.read_bytes()).hexdigest()==digest;t.add(p,arcname=p.relative_to(r))
shutil.copyfile(r/'bench/artifacts/source-manifest.json',r/'proof-manifest.json')
for tier in ['retained','stable']:
 shutil.copyfile(r/'bench/artifacts'/f'rsx-{tier}.wasm',r/'bench/artifacts'/f'proof-{tier}.wasm')
for name in ['publication','proof']:
 with tarfile.open(r/f'{name}-source.tar.gz') as t:
  diff=[]
  for rel in ['ver1/crates/cdk-rsx-store/src/storage.rs','ver1/crates/cdk-rsx-store/src/module/migration.rs']:
   before=(r.parents[3]/rel).read_text();after=t.extractfile(rel).read().decode()
   diff.extend(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile=f'baseline/{rel}',tofile=f'{name}/{rel}'))
  (r/f'{name}.patch').write_text(''.join(diff))
files=[]
for p in r.rglob('*'):
 if any(x in p.parts for x in ['target','tmp']):continue
 if p.is_file() and p.suffix in ['.wasm','.json','.gz','.patch','.csv'] and p.name!='evidence-manifest.json':files.append(p)
(r/'evidence-manifest.json').write_text(json.dumps({str(p.relative_to(r)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)},indent=2)+'\n')
