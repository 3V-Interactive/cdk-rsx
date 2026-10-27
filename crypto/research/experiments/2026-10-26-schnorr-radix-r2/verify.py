#!/usr/bin/env python3
from pathlib import Path
import gzip,hashlib,json
R=Path(__file__).resolve().parent
def sha(b):return hashlib.sha256(b).hexdigest()
def read(n):
 b=(R/n).read_bytes()
 return gzip.decompress(b) if n.endswith('.gz') else b
def load(n):return json.loads(read(n))
i=load('index.json')
for row in i['files']:
 p=(R/row['path']).resolve();assert p.is_relative_to(R)
 b=p.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  original=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(original)==row['origin']['bytes'] and sha(original)==row['origin']['sha256'],row['path']
for line in (R/'SHA256SUMS').read_text().splitlines():
 h,n=line.split('  ',1);assert sha((R/n).read_bytes())==h,n
for run in load('run-index.json'):
 s=load(run['summary']);assert s['status']=='PASS'
 root=str(Path(run['summary']).parent)
 assert load(root+'/session/shutdown.json')['exitCode']==0
 if run['tier']=='final':
  assert sha(read(root+'/generated-corpus.json.gz'))==run['corpusSha256']
  p=R/(root+'/profiles.json.gz')
  for row in load(root+'/profiles.json.gz') if p.exists() else []:
   l=row['profile']['ledger'];assert l['reconciled'] and int(l['unexplained_instructions'])==0
   assert not row['profile']['truncated'] and not row['profile']['pageDetailsTruncated']
   assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
   assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
  p=R/(root+'/offchain-direct-update.json')
  if p.exists():
   o=load(root+'/offchain-direct-update.json');assert o['noPriorQuery'] and o['queryCalls']==o['queryExecutions']==0
   assert len(o['callHistory'])==2 and all(x['mode']=='update' for x in o['callHistory'])
   ref=o['packetEquivalence']['referenceLabel'];direct=o['update']['label']
   a=read(root+'/wire/'+direct+'.request.wire');b=read(root+'/wire/'+ref+'.request.wire')
   assert a==b and sha(a)==o['packetEquivalence']['requestSha256']
o=load('ordering-qualification.json');c=load('corpora/ten-shared-scattered.json.gz');p=load('corpora/ten-shared.json.gz')
assert sha(read('corpora/ten-shared-scattered.json.gz'))==o['corpusSha256']
import collections
canonical=lambda r:json.dumps(r,sort_keys=True,separators=(',',':'))
a=c['populations'][0]['records'];b=p['populations'][0]['records']
assert collections.Counter(map(canonical,a[:100]))==collections.Counter(map(canonical,b[:100])) and a[100:]==b[100:]
counts=collections.Counter(r['publicX'] for r in a[:100]);key=next(k for k,v in counts.items() if v==10)
assert [j for j,r in enumerate(a[:100]) if r['publicX']==key]==list(range(0,100,10))
print('PASS:',len(i['files']),'indexed files; stored/original hashes, closures, retained charge ledgers and offchain packet identity verified. Stack completeness remains as recorded.')
