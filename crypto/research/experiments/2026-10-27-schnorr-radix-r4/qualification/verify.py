#!/usr/bin/env python3
from pathlib import Path
import argparse,base64,gzip,hashlib,json,tarfile
P=Path(__file__).resolve().parent
a=argparse.ArgumentParser();a.add_argument('--prior-r3',type=Path,default=P.parent.parent/'2026-10-27-schnorr-radix-r3');o=a.parse_args();R=o.prior_r3
def sha(b):return hashlib.sha256(b).hexdigest()
def read(path):
 b=path.read_bytes();return gzip.decompress(b) if path.name.endswith('.gz') else b
def load(path):return json.loads(read(path))
def member(path,name):
 with tarfile.open(path,'r:gz') as t:
  m=t.getmember(name);assert m.isfile() and Path(m.name).name==m.name;return t.extractfile(m).read()
def binary(v):return base64.b64decode(v['base64'],validate=True) if isinstance(v,dict) else bytes(v)
i=load(P/'index.json')
for row in i['files']:
 path=(P/row['path']).resolve();assert path.is_relative_to(P)
 b=path.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  raw=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(raw)==row['origin']['bytes'] and sha(raw)==row['origin']['sha256']
for line in (P/'SHA256SUMS').read_text().splitlines():
 h,n=line.split('  ',1);assert sha((P/n).read_bytes())==h,n
freezes=load(P/'review-freezes.json');assert freezes['status']=='FINAL'
for row in freezes['files']:assert sha(read(P/row['retainedPath']))==row['sha256']
refs=load(P/'prior-r3-references.json');assert sha((R/'index.json').read_bytes())==refs['indexSha256']
cases={r['id']:r for r in refs['cases']}
requests=load(P/'request-index.json')
for r in cases.values():
 assert sha((R/r['summary']).read_bytes())==r['summarySha256']
 assert sha((R/r['wireArchive']).read_bytes())==r['wireArchiveSha256']
 b=member(R/r['wireArchive'],r['requestMember']);assert len(b)==r['requestBytes'] and sha(b)==r['requestSha256']
 assert read(P/requests[r['requestSha256']])==b
 assert sha(read(R/r['corpus']))==r['corpusSha256']
def closure(root):assert load(root/'session/shutdown.json')['exitCode']==0
def trace(root,method,whole,module):
 meta=load(root/'receipt.json.gz');raw=read(root/'trace.json.gz');assert sha(raw)==meta['rawSha256']
 assert sha((root/'trace.json.gz').read_bytes())==meta['gzipSha256'] and meta['summary']['instructionTotalsComplete']
 t=json.loads(raw)
 assert t['server_binary_hash']==refs['serverBinarySha256']
 if 'query' in method:
  assert len(t['executions'])==1;e=t['executions'][0]
  assert e['api_type']=='non replicated query' and e['disposition']['state']=='not_applicable' and not e['dirty_pages_tracked']
 else:
  x=[e for e in t['executions'] if e['disposition']['state']=='committed'];assert len(x)==1;e=x[0]
 assert method in e['function'] and e['attempt']['status']=='completed' and e['attempt']['instructions_available']
 assert e['attempt']['memory_details_available'] and not e['detail_truncated']
 assert e['module_hash']==module and e['module_hash_kind']=='installed_uncompressed_sha256'
 assert int(e['instructions'])==int(whole) and e['outcome']=='reply'
for v in load(P/'replay-index.json'):
 root=P/v['path'];closure(root);s=load(root/'summary.json');assert s['status']=='PASS' and len(s['rows'])==13
 for row in s['rows']:
  ref=cases[row['id']];assert row['requestSha256']==ref['requestSha256'] and row['priorQueries']==0
  assert row['reply']['ok'] and row['reply']['verified'] and row['reply']['logical_operations']==100
  assert int(row['instructions'])-ref['expectedR3']==row['deltaFromR3']
  assert sha((root/'responses'/(row['id']+'.wire')).read_bytes())==row['responseSha256']
  if row['id'] in v['retainedRows']:
   assert sha((root/'responses'/(row['id']+'.wire')).read_bytes())==row['responseSha256']
   trace(root/'traces'/row['id'],row['method'],row['instructions'],v['wasmSha256'])
for v in load(P/'final-index.json'):
 root=P/v['path'];closure(root);a=load(root/'artifact.json');r=load(root/'results.json.gz');oracle=load(root/'oracle.json.gz')
 assert r['status']=='PASS' and oracle['oracle']['originalTerms']==201
 for row in r['rows']:
  assert row['query']['reply']['logical_operations']==105 and row['query']['reply']['individual_checks']==105
  assert row['query']['reply']['rejected_indices']==[100,101,102,103,104]
  assert row['update']['reply']['logical_operations']==100 and row['update']['reply']['verified']
  p=binary(row['query']['reply']['proof']);assert sha(p[:v['baseProofBytes']])==oracle['expectedBaseSha256']
  assert sha(p)==oracle['expectedBaseSha256' if row['kind']=='base' else 'expectedCheckpointSha256']
 for row in r['diagnostics']:assert row['reply']['verified'] is False
 for x in load(root/'wire-index.json'):
  b=member(root/'wire.tar.gz',x['member']);assert len(b)==x['bytes'] and sha(b)==x['sha256']
 for c in v['calls']:
  trace(root/'traces'/c['label'],c['method'],c['instructions'],a['wasmSha256'])
  for d in ['request','response']:assert sha(member(root/'wire.tar.gz',c['label']+'.'+d+'.wire'))==c[d+'Sha256']
 off=load(root/'offchain-direct-update.json.gz');assert off['noPriorQuery'] and off['queryCalls']==off['queryExecutions']==0
 assert len(off['callHistory'])==2 and all(c['mode']=='update' for c in off['callHistory'])
 direct=off['update']['label'];ref=off['packetEquivalence']['referenceLabel']
 assert member(root/'wire.tar.gz',direct+'.request.wire')==member(root/'wire.tar.gz',ref+'.request.wire')
 assert int(off['summary']['wholeInstructionDelta'])==0
for v in load(P/'profile-index.json'):
 root=P/v['path'];closure(root);data=load(P/v['profile']);summary=load(root/'summary.json')
 rows=data if isinstance(data,list) else [{'profile':data,'observerInstructionDelta':summary['observerInstructionDelta']}]
 for row in rows:
  p=row['profile'];l=p['ledger'];assert int(row['observerInstructionDelta'])==0
  assert l['reconciled'] and int(l['unexplained_instructions'])==0 and not p['truncated'] and not p['pageDetailsTruncated']
  assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
  assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
for v in load(P/'control-index.json'):
 root=P/v['path'];closure(root);assert load(P/v['report'])['status']=='PASS'
 assert sha(read(P/v['input']))==v['corpusSha256']
print('PASS',len(i['files']),'indexed files; committed R3 requests, exact wire hashes, native costs, oracle proofs, closures and charge ledgers verified. Bounded stacks remain as recorded.')
