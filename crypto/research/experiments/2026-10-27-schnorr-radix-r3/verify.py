#!/usr/bin/env python3
from pathlib import Path
import base64,gzip,hashlib,json,tarfile
R=Path(__file__).resolve().parent
def sha(b):return hashlib.sha256(b).hexdigest()
def read(n):
 b=(R/n).read_bytes()
 return gzip.decompress(b) if n.endswith('.gz') else b
def load(n):return json.loads(read(n))
def binary(v):return base64.b64decode(v['base64'],validate=True) if isinstance(v,dict) else bytes(v)
wire_cache={}
def wire(root,member):
 if root not in wire_cache:
  with tarfile.open(R/(root+'/wire.tar.gz'),'r:gz') as archive:
   items=archive.getmembers();assert all(x.isfile() and Path(x.name).name==x.name for x in items)
   contents={x.name:archive.extractfile(x).read() for x in items}
   assert len(contents)==len(items)
  entries=load(root+'/wire-index.json');assert set(contents)=={x['member'] for x in entries}
  for x in entries:
   b=contents[x['member']];assert len(b)==x['bytes'] and sha(b)==x['sha256']
  wire_cache[root]=contents
 return wire_cache[root][member]
i=load('index.json')
for row in i['files']:
 p=(R/row['path']).resolve();assert p.is_relative_to(R)
 b=p.read_bytes();assert len(b)==row['bytes'] and sha(b)==row['sha256'],row['path']
 if row['encoding'] in ['copy','gzip']:
  original=gzip.decompress(b) if row['encoding']=='gzip' else b
  assert len(original)==row['origin']['bytes'] and sha(original)==row['origin']['sha256'],row['path']
for line in (R/'SHA256SUMS').read_text().splitlines():
 h,n=line.split('  ',1);assert sha((R/n).read_bytes())==h,n
runs=load('run-index.json')
for run in runs:
 s=load(run['summary']);assert s['status']=='PASS'
 root=str(Path(run['summary']).parent);server=load(root+'/session/receipt.json')['binarySha256']
 assert load(root+'/session/shutdown.json')['exitCode']==0
 assert sha(read(run['input']))==run['corpusSha256']
 if run['tier'] not in ['selected','controls','qualification']:continue
 result=load(root+'/results.json.gz') if run['tier']=='selected' else None
 if result is not None:assert result['status']=='PASS'
 oracle_path=R/(root+'/oracle.json')
 if result is not None and oracle_path.exists() and any('kind' in row for row in result.get('rows',[])):
  oracle=load(root+'/oracle.json');basebytes=s['baseProofBytes']
  for row in result['rows']:
   p=binary(row['query']['reply']['proof']);assert sha(p[:basebytes])==oracle['expectedBaseSha256']
   expected=oracle['expectedBaseSha256'] if row['kind']=='base' else oracle['expectedCheckpointSha256']
   assert sha(p)==expected and len(p)==(basebytes if row['kind']=='base' else s['checkpointProofBytes'])
  assert oracle['oracle']['originalTerms']==201
  for bad in result.get('diagnostics',[]):assert bad['reply']['verified'] is False
 if run['tier'] in ['controls','qualification']:
  oracle=load(root+'/oracle.json');checks=load(root+'/proof-checks.json')
  assert oracle['oracle']['originalTerms']==201 and len(checks['proofs'])==oracle['checkedCompleteProofs']
  for p in checks['proofs']:
   assert p['prefixSha256']==oracle['expectedBaseSha256']
   assert p['proofSha256']==oracle['expectedBaseSha256' if p['kind']=='base' else 'expectedCheckpointSha256']
   assert p['proofBytes']==s['baseProofBytes' if p['kind']=='base' else 'checkpointProofBytes']
 for call in run['rawCalls']:
  for direction in ['request','response']:
   b=wire(root,call['wireMember']+'.'+direction+'.wire')
   assert len(b)==call[direction+'Bytes'] and sha(b)==call[direction+'Sha256']
  receipt=load(call['trace']+'/receipt.json.gz');raw=read(call['trace']+'/trace.json.gz')
  assert receipt['summary']['instructionTotalsComplete'] and sha(raw)==receipt['rawSha256']
  assert sha((R/(call['trace']+'/trace.json.gz')).read_bytes())==receipt['gzipSha256']
  trace=json.loads(raw);assert trace['server_binary_hash']==server
  if 'query' in call['method']:
   assert len(trace['executions'])==1
   execution=trace['executions'][0]
   assert execution['api_type']=='non replicated query' and execution['function']=='canister_query '+call['method']
   assert execution['disposition']['state']=='not_applicable' and not execution['dirty_pages_tracked']
   assert execution['attempt']['memory_details_available'] and not execution['detail_truncated']
  else:
   candidates=[x for x in trace['executions'] if 'update' in x['api_type'].lower() and x['disposition']['state']=='committed']
   assert len(candidates)==1;execution=candidates[0]
   assert call['method'] in execution['function'] and execution['disposition']['logical_execution_id']
  assert execution['attempt']['status']=='completed' and execution['attempt']['instructions_available']
  assert execution['outcome']=='reply' and int(execution['instructions'])==int(call['instructions'])
  assert execution['module_hash']==run['wasmSha256'] and execution['module_hash_kind']=='installed_uncompressed_sha256'
 p=R/(root+'/profiles.json.gz')
 for profile in load(root+'/profiles.json.gz') if p.exists() else []:
  l=profile['profile']['ledger'];assert l['reconciled'] and int(l['unexplained_instructions'])==0
  assert not profile['profile']['truncated'] and not profile['profile']['pageDetailsTruncated']
  assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
  assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
 p=R/(root+'/offchain-direct-update.json.gz')
 if p.exists():
  o=load(root+'/offchain-direct-update.json.gz');assert o['noPriorQuery'] and o['queryCalls']==o['queryExecutions']==0
  assert len(o['callHistory'])==2 and all(x['mode']=='update' for x in o['callHistory'])
  assert o['callHistory'][0]['method']=='noop' and o['callHistory'][1]['method']==o['update']['method']
  assert o['update']['canisterId']==o['canisterId']
  assert int(o['update']['instructions'])==int(o['summary']['referenceUpdateInstructions'])
  assert int(o['summary']['wholeInstructionDelta'])==0
  ref=o['packetEquivalence']['referenceLabel'];direct=o['update']['label']
  a=wire(root,direct+'.request.wire');b=wire(root,ref+'.request.wire')
  assert a==b and sha(a)==o['packetEquivalence']['requestSha256']
for group in load('matched-inputs.json'):
 members=[r for r in runs if r['name'] in group['runs']]
 assert len(members)==len(group['runs']) and len({r['corpusSha256'] for r in members})==1
for row in load('profile-index.json'):
 root=row['path'];summary=load(root+'/summary.json')
 assert summary['status']=='PASS' and load(root+'/session/shutdown.json')['exitCode']==0
 data=load(row['profile']);profiles=data if isinstance(data,list) else [{'profile':data,'observerInstructionDelta':summary['observerInstructionDelta']}]
 for capture in profiles:
  p=capture['profile'];l=p['ledger']
  assert int(capture['observerInstructionDelta'])==0 and l['reconciled'] and int(l['unexplained_instructions'])==0
  assert not p['truncated'] and not p['pageDetailsTruncated']
  assert sum(int(l[k]) for k in ['static_instructions','dynamic_instructions','api_instructions','stable_api_instructions','heap_page_instructions','stable_page_instructions','other_known_instructions'])==int(l['raw_instructions'])
  assert int(l['raw_instructions'])+int(l['adjustment'])==int(l['reported_instructions'])
 f=R/(root+'/functions.json')
 if f.exists():
  functions=load(root+'/functions.json');assert functions['canonicalWasmSha256']==row['wasmSha256']
  assert sum(int(x['instructions']) for x in functions['functions'])==int(profiles[0]['profile']['ledger']['static_instructions'])+int(profiles[0]['profile']['ledger']['dynamic_instructions'])
print('PASS:',len(i['files']),'indexed files; stored/original hashes, inputs, closures, retained raw calls, oracle commitments and offchain packets. Profile stack completeness remains as recorded.')
