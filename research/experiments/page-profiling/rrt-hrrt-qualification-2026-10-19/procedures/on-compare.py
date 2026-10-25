from pathlib import Path
import hashlib,json,sys
candidate=Path(sys.argv[1]);control=Path(sys.argv[2])
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
def load(folder,flavor):
 files=[p for p in (folder/f'full-{flavor}-16').glob('heavy*.json') if '-pages-' not in p.name];assert len(files)==1,files
 path=files[0];d=json.loads(path.read_text());assert len(d['runs'])==1
 r=d['runs'][0];tail=r['maintenanceTail'];assert tail['finished'] and tail['reason'] is None and tail['traps']==[]
 expected={'canisters':16,'arrivalRounds':30,'ingressSubmitted':18000,'ingressRejected':0,'traps':0,'verifiedCanonicalBlocks':1024,'rootWorkflows':18000,'childWorkflows':1200,'totalWorkflows':19200,'workflowSteps':594000,'dispatches':27600,'processedEndpointMessages':180000,'taskAttempts':202800,'wireItems':360000,'wireFramesOffered':360000,'reofferedFrames':0}
 for key,value in expected.items():assert int(r[key])==value,(folder,flavor,key,r[key])
 assert len(tail['certifiedThrough'])==16 and all(int(n)==1724 for n in tail['certifiedThrough'])
 assert tail['verifiedPublishedBlocks']==16 and tail['regionStatsSupported'] is False
 for row in tail['perCanister']:
  for name in ['pending','eventWaits']:assert int(row[name])==0
  for name in ['completions','incoming','activeCalls','outgoing']:assert int(row['transport'][name])==0
  for name in ['permits','immediateArmed','callbackUnits','ready']:assert int(row['scheduler'][name])==0
  assert int(row['workflow']['failedExecutions'])==0 and int(row['workflow']['failed'])==0
  assert row['retryBytesMatch'] and int(row['total'])==1725 and int(row['fingerprints'])==1725
  assert int(row['metrics']['callFailures'])==0
 entries=None;whole=None
 if r.get('messageInstructions'):
  entries={entry['label']:{'instructions':int(entry['instructions']),'count':int(entry['count'])}for entry in r['messageInstructions']['entries']}
  for entry in tail['messageInstructions']['entries']:
   target=entries[entry['label']];target['instructions']+=int(entry['instructions']);target['count']+=int(entry['count'])
  assert entries['cdk_reply_or_reject']['count']==entries['canister_update reactor_receive']['count']+entries['canister_update reactor_turn']['count']
  assert entries['timer_scope_reply_or_reject']['count']==entries['canister_update <cdk-rsx internal> timer_executor']['count']
  assert entries['cdk_cleanup']['count']==entries['timer_scope_cleanup']['count']==0
  whole=sum(e['instructions']for e in entries.values());assert whole==int(r['completedWithMaintenance']['messageInstructions'])
 memory=lambda field:sum(int(row['memory_metrics']['wasm_memory_size'])for row in r[field]['rows'])
 result={'raw':{'path':str(path),'sha256':sha(path),'bytes':path.stat().st_size},'primary_rounds':r['rounds'],'tail_rounds':tail['rounds'],'combined_rounds':r['completedWithMaintenance']['rounds'],'combined_millis':r['completedWithMaintenance']['simulatedMillis'],'combined_cycles':r['completedWithMaintenance']['cyclesCharged'],'combined_instructions':whole,'primary_instructions':int(r['messageInstructions']['total'])if r.get('messageInstructions')else None,'tail_instructions':int(tail['messageInstructions']['total'])if tail['messageInstructions']else None,'physical_calls':int(r['physicalCalls']),'latency_millis':r['latencyMillis'],'primary_certified_prefixes':r['certifiedThrough'],'final_certified_prefixes':tail['certifiedThrough'],'logical_wasm_memory_before':memory('resourcesBefore'),'logical_wasm_memory_after_administrative_inspection':memory('resourcesAfterDrain'),'memory_scope':r['resourcesAfterDrain']['scope'],'work':expected,'entries':entries,'placement_sha256':hashlib.sha256(json.dumps(r['roundsSeries'],sort_keys=True).encode()).hexdigest()}
 return r,result
allruns={};result={}
for name,folder in [('control',control),('candidate',candidate)]:
 result[name]={}
 for flavor in ['ordinary','observer']:
  r,s=load(folder,flavor);allruns[(name,flavor)]=r;result[name][flavor]=s
 for flavor in ['ordinary','observer']:
  r=allruns[(name,flavor)]
  for row in r['perCanister']:
   assert int(row['metrics']['processedRequests'])==11175
   assert int(row['metrics']['processedNotifications'])==75
   assert int(row['workflow']['admitted'])==1200 and int(row['workflow']['succeeded'])==1200
 result[name]['ordinary_observer_round_placement_exact']=allruns[(name,'ordinary')]['roundsSeries']==allruns[(name,'observer')]['roundsSeries']
# The outer observer can alter placement; its own full-work accounting stays separate.
pct=lambda old,new:100*(new-old)/old
old=result['control'];new=result['candidate'];result['delta_percent']={'whole_instructions':pct(old['observer']['combined_instructions'],new['observer']['combined_instructions']),'ordinary_combined_cycles':pct(old['ordinary']['combined_cycles'],new['ordinary']['combined_cycles']),'ordinary_logical_wasm_memory_after_inspection':pct(old['ordinary']['logical_wasm_memory_after_administrative_inspection'],new['ordinary']['logical_wasm_memory_after_administrative_inspection'])}
result['scope']='Matched actual16 page-profile DEFAULT-OFF scope integration versus qualified selected runtime control. Primary and normal publication tail retained separately; memory uses later administrative sample, not live heap/RSS. No artifact page rewriting or enabled markers. This qualifies disabled hooks, not profiling attribution.'
(candidate/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({name:{flavor:{k:v for k,v in result[name][flavor].items()if k in ['primary_rounds','tail_rounds','combined_rounds','combined_instructions','combined_cycles','latency_millis','physical_calls','logical_wasm_memory_after_administrative_inspection']}for flavor in ['ordinary','observer']}for name in ['control','candidate']},indent=2));print(json.dumps(result['delta_percent'],indent=2))
