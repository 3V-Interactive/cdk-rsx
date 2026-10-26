import json, pathlib, runpy, hashlib
ROOT=pathlib.Path('/srv/shared/code/newstack')
NOTES=ROOT/'playground/sha256-opt-20261026/combined/crypto/tmp/sha256-qualification-20261026'
base=runpy.run_path(str(NOTES/'audit-staged.py'),run_name='sha_audit')
ledger=base['ledger'];traces={};sha=base['sha']
def audit(directory):
 p=pathlib.Path(directory);d=json.loads((p/'results.json').read_text());assert d['status']=='PASS'
 module=json.loads((p/'artifact.json').read_text())['wasmSha256'];out=[]
 for i,row in enumerate(d['diagnostics']):
  assert row['observerInstructionDelta']=='0';r,pro=row['pair'];assert r['ok'] and pro['ok']
  for item in [r,pro]:assert item['reply']['ok'];ledger(item['endpoint'],module,traces)
  assert r['endpoint']['instructions']==pro['endpoint']['instructions']
  assert r['endpoint']['heapPageInstructions']==pro['endpoint']['heapPageInstructions']
  assert r['reply']['body_instructions']==pro['reply']['body_instructions']
  assert r['reply']['checksums']==pro['reply']['checksums']
  prof=pro['profile'];assert not prof['truncated'] and not prof['pageDetailsTruncated']
  assert not prof['moduleOriginMapTruncated'] and not prof['moduleOriginMapUnavailable']
  source=p/f'source-profile-{i}.json';s=json.loads(source.read_text());assert s['installed_sha256']==module and not s['trace_truncated']
  le=s['executions'][0]['ledger'];assert le['reconciled'] and le['unexplained_instructions']=='0' and le['adjustment']=='0'
  assert le['reported_instructions']==pro['endpoint']['instructions']
  entries={}
  for b in prof['blocks']:
   if int(b['entry_weight']):assert b['function_index'] not in entries;entries[b['function_index']]=int(b['hits'])
  functions=[dict(**f,physical_entry_calls=entries.get(f['function_index']))for f in s['functions']]
  out.append(dict(row=row['row'],whole=pro['endpoint']['instructions'],body=pro['reply']['body_instructions'],
   pages=pro['endpoint']['heapPageInstructions'],observer_delta='0',ledger=le,origin_complete=True,
   stack_details_truncated=prof['stackDetailsTruncated'],source_coverage=s['source_coverage'],
   source_attribution=s['source_attribution'],source_sha256=sha(source.read_bytes()),functions=functions,
   interpretation='Complete charge ledger; physical entry hits. Source attribution is prepaid block-boundary attribution, not exact executed source-line or operator counts. Inlined source calls do not create physical entry hits.'))
 return out
if __name__=='__main__':
 import argparse
 ap=argparse.ArgumentParser();ap.add_argument('--out',required=True);ap.add_argument('directories',nargs='+');a=ap.parse_args()
 rows=[r for p in a.directories for r in audit(p)]
 result=dict(status='PASS',profiles=rows,traces=list(traces.values()),trace_count=len(traces))
 with open(a.out,'x')as f:json.dump(result,f,indent=2);f.write('\n')
 print(json.dumps(dict(status='PASS',profiles=len(rows),traces=len(traces),out=a.out)))
