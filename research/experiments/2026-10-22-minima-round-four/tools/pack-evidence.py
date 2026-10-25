#!/usr/bin/env python3
"""Freeze compact new-round data. Never builds or reruns IC workloads."""
import gzip,hashlib,io,json,subprocess,tarfile
from pathlib import Path
ROOT=next(p for p in Path(__file__).resolve().parents if (p/'ver1').is_dir() and (p/'research').is_dir())
LOCAL=ROOT/'playground/minima-r4-20261022'
OUT=ROOT/'research/experiments/2026-10-22-minima-round-four/evidence'
OUT.mkdir(exist_ok=False)
sha=lambda b:hashlib.sha256(b).hexdigest()
records=[];omissions=[];trace_count=0;execution_count=0
archive=OUT/'minima-round4-2026-10-22.tar.xz'
with tarfile.open(archive,'w:xz',preset=6) as tar:
 def add(name,data):
  info=tarfile.TarInfo(name);info.size=len(data);info.mtime=0;info.mode=0o644
  tar.addfile(info,io.BytesIO(data));records.append({'path':name,'bytes':len(data),'sha256':sha(data)})
 for cohort in ['baseline-batches','candidate','main']:
  base=LOCAL/'results'/cohort
  for lane in (['batches'] if cohort=='baseline-batches' else ['core','sketches','papers','operations','batches']):
   d=base if cohort=='baseline-batches' else base/(lane+'-run');r=d/('result.json' if lane=='papers' else 'results.json')
   assert json.loads(r.read_bytes())['status']=='PASS'
   shutdown=json.loads((d/'session/shutdown.json').read_bytes())
   assert shutdown.get('teardownError') is None and shutdown['exitCode']==0 and shutdown.get('signal') is None and shutdown['temporaryDirectoryRemoved']
  for p in sorted(base.rglob('*')):
   if not p.is_file() or any(x.startswith('.cdk-') for x in p.relative_to(base).parts):continue
   rel=p.relative_to(base);name='results/'+cohort+'/'+str(rel)
   if p.name=='trace.json.gz':
    compressed=p.read_bytes();raw=gzip.decompress(compressed);trace=json.loads(raw)
    receipt=json.loads(p.with_name('receipt.json').read_bytes())
    assert (sha(compressed),sha(raw),len(compressed),len(raw))==(receipt['gzipSha256'],receipt['rawSha256'],receipt['gzipBytes'],receipt['rawBytes'])
    modules=trace.pop('modules',None)
    payload={'format':'minima-derived-trace-v1','original':str(p),'gzipSha256':sha(compressed),'rawSha256':sha(raw),'omittedModuleKeys':sorted(modules) if isinstance(modules,dict) else [],'trace':trace}
    data=json.dumps(payload,separators=(',',':'),ensure_ascii=False,allow_nan=False).encode()
    assert json.loads(data)['trace']==trace
    add(name.removesuffix('trace.json.gz')+'trace-without-modules.json',data)
    trace_count+=1;execution_count+=len(trace.get('executions',[]))
    omissions.append({'path':str(p),'bytes':len(compressed),'sha256':sha(compressed),'reason':'Only top-level modules omitted; all other parsed JSON values preserved in derived trace'})
   elif p.name=='pocket-ic' or p.name.endswith(('.raw.wasm','.wasm-tool','.source-archive.json.gz','.debug-sources.json.gz','.source-before.json')):
    b=p.read_bytes();omissions.append({'path':str(p),'bytes':len(b),'sha256':sha(b),'reason':'Pinned original retained in ignored playground; large runtime/raw/debug/source wrapper'})
   elif p.suffix in {'.json','.jsonl','.ndjson','.md','.csv','.log','.txt','.mjs','.ts','.wasm'} or p.name.endswith(('.SHA256SUMS','.metadata.json.gz')):
    add(name,p.read_bytes())
 for group in ['tools','results/combined','results/engine','results/indexed','results/sketches','results/papers','results/ic-review']:
  for p in sorted((LOCAL/group).rglob('*')):
   if not p.is_file() or '__pycache__' in p.parts or p.name.startswith('metadata') or p.name=='combined-source.patch':continue
   if p.suffix in {'.json','.py','.mjs','.sh','.log','.md','.patch','.csv','.txt'}:add('local/'+str(p.relative_to(LOCAL)),p.read_bytes())
 for name in ['main-native.log','main-native-metadata.json']:
  p=LOCAL/'results'/name
  if p.exists():add('local/results/'+name,p.read_bytes())
 (OUT/'members.json').write_text(json.dumps(records,indent=2)+'\n')
 (OUT/'omissions.json').write_text(json.dumps(omissions,indent=2)+'\n')
# Stream-verify every stored member, independently of the writer path.
expected={r['path']:r for r in records};seen=set()
with tarfile.open(archive,'r:xz') as tar:
 for member in tar:
  assert member.isfile() and member.name in expected and member.name not in seen
  b=tar.extractfile(member).read();r=expected[member.name]
  assert len(b)==r['bytes'] and sha(b)==r['sha256'];seen.add(member.name)
assert seen==set(expected)
receipt={'status':'PASS_STORED_MEMBER_HASHES','archive':archive.name,'bytes':archive.stat().st_size,'sha256':sha(archive.read_bytes()),'members':len(records),'derivedTraces':trace_count,'executionRecords':execution_count,'scope':'New baseline-query/candidate/Main cohorts only. Traces preserve all JSON values except top-level module maps. Full raw/debug/source wrappers and server binaries remain at pinned ignored paths. This does not provide full raw-auditor or offline source reconstruction. Previous qualified17c8 controls remain in the linked round-three packet.'}
(OUT/'verification.json').write_text(json.dumps(receipt,indent=2)+'\n')
(OUT/'SHA256SUMS').write_text(''.join(sha(p.read_bytes())+'  '+p.name+'\n' for p in sorted(OUT.iterdir()) if p.is_file() and p.name!='SHA256SUMS'))
print(json.dumps(receipt))
