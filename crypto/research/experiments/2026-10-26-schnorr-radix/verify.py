#!/usr/bin/env python3
from pathlib import Path
import gzip,hashlib,json,re
ROOT=Path(__file__).resolve().parent
def sha(b):return hashlib.sha256(b).hexdigest()
def read(name):
 b=(ROOT/name).read_bytes()
 return gzip.decompress(b) if name.endswith('.gz') else b
def load(name):return json.loads(read(name))
index=load('index.json');total=0
for row in index['files']:
 p=(ROOT/row['path']).resolve();assert p.is_relative_to(ROOT)
 b=p.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  original=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(original)==row['origin']['bytes'] and sha(original)==row['origin']['sha256'],row['path']
 total+=len(b)
for line in (ROOT/'SHA256SUMS').read_text().splitlines():
 expected,name=line.split('  ',1);assert sha((ROOT/name).read_bytes())==expected,name
s=load('final/summary.json');assert s['status']=='PASS' and len(s['screen'])==42
assert s['independentProofOracle']['checkedProofs']==95
a=load('final/artifact.json');assert a['factoryCommit']==index['pins']['source'] and a['wasmSha256']==index['pins']['wasmSha256']
for row in load('final/profiles.json.gz'):
 p=row['profile'];l=p['ledger'];assert l['reconciled'] and int(l['unexplained_instructions'])==0
 assert not p['truncated'] and not p['pageDetailsTruncated']
 assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
 assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])==int(row['captured']['instructions'])
 assert p['moduleHash']==a['wasmSha256']
off=load('final/offchain-direct-update.json');assert off['noPriorQuery'] and off['queryCalls']==off['queryExecutions']==0
assert [r['method'] for r in off['callHistory']]==['noop','fresh_schnorr_radix_verify']
reference=off['packetEquivalence']['referenceLabel'];left=read('final/wire/offchain-direct-update.request.wire');right=read('final/wire/'+reference+'.request.wire')
assert left==right and len(left)==off['packetEquivalence']['requestBytes'] and sha(left)==off['packetEquivalence']['requestSha256']
assert load('final/session/shutdown.json')['exitCode']==0
assert sum(map(int,re.findall(rb'test result: ok\. (\d+) passed;',read('validation/native-clean.log.gz'))))==153
assert re.search(rb'pass 18\b',read('validation/host-final.log'))
print(f'PASS: {len(index["files"])} indexed files, {total:,} indexed bytes; original-byte hashes, profile ledgers and offchain identity verified. Stack attribution remains partial.')
