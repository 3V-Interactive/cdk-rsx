from pathlib import Path
import hashlib,json
base=Path('/srv/shared/code/icrustmem');folder=base/'rrt/tmp/perf-round4';oldfolder=base/'rrt/tmp/perf-round3'
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
def raw(directory):
 ps=list(directory.glob('*100000users-250rate-333ms.json'));assert len(ps)==1,ps
 return ps[0]
paths={'control_ordinary':raw(oldfolder/'join-results-chat-ordinary-100k-250'),'control_observer':raw(oldfolder/'join-results-chat-observer-100k-250'),'candidate_ordinary':raw(folder/'final-compact-body-chat-ordinary-100k-250'),'candidate_observer':raw(folder/'final-compact-body-chat-observer-100k-250')}
docs={k:json.loads(p.read_text()) for k,p in paths.items()}
expected=dict(admitted=79920,rejected=0,completed=79920,failed=0,committed=79920,channelMessages=75924,directMessages=3996,directCopies=3996,evicted=9037,pending=0,transportQueued=0,activeCalls=0,callFailures=0)
workkeys=['userCount','ratePerSubnet','offeredPerSecond','startSequence','nextSequence','submitted','readReplies','activeUsers','kinds','routing','channelSends','destinationSends','submissionsBySubnet','ingressPayloadBytes','applicationPayloadBytes','warmupRounds','measureRounds','feedRounds']
results={}
for label,d in docs.items():
 r=d['run'];p=paths[label]
 assert all(r['final'][k]==v for k,v in expected.items()),label
 assert r['finished'] and r['observationStatus']=='complete' and not r['errors']
 assert r['verification']['traps']==r['admissionRejected']==r['ingressErrors']==0
 assert len(r['finalRows'])==64
 assert d['population']['counts']==dict(users=100000,channels=2000,memberships=300182)
 assert d['manifest']['server']['sha256']=='69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792'
 for row in r['finalRows']:
  assert row['pending']==row['failed']==row['rejected']=='0'
  assert row['workflow']['failedExecutions']==row['workflow']['failed']=='0'
  assert row['metrics']['callFailures']=='0'
  assert all(row['transport'][k]=='0' for k in ['completions','incoming','activeCalls','outgoing'])
  assert all(row['scheduler'][k]=='0' for k in ['permits','callbackUnits','ready','immediateArmed'])
 for k in ['admitted','completed','channelMessages','directMessages','directCopies','evicted']:
  assert sum(int(row[k]) for row in r['finalRows'])==r['final'][k]
 for pin in d['manifest']['harness']:assert sha(pin['path'])==pin['sha256']
 v={k:r[k] for k in ['rounds','drainRounds','simulatedMillis','cyclesCharged','latency','wallMillis','sustainability']}
 v.update(raw_path=str(p),raw_sha256=sha(p),physicalBatches=r['final']['sentBatches'],work={k:r[k] for k in workkeys},final=r['final'],verification=r['verification'])
 if 'observer' in label:
  c=r['messageInstructions'];entries={e['label']:e for e in c['entries']};closure=r['messageCallbackClosure']
  assert sum(int(e['instructions']) for e in c['entries'])==int(c['total'])
  assert sum(int(e['count']) for e in c['entries'])==int(c['calls'])
  assert len(c['rows'])==64
  for name,e in entries.items():
   local=[next(v for v in row['entries'] if v['label']==name) for row in c['rows']]
   assert sum(int(v['instructions']) for v in local)==int(e['instructions'])
   assert sum(int(v['count']) for v in local)==int(e['count'])
   if 'cleanup' in name:assert e['count']==e['instructions']=='0'
  assert int(closure['sdkCallbacks'])==int(closure['peerReceives'])+int(closure['continuationCalls'])
  assert closure['timerExecutors']==closure['timerCallbacks']
  v.update(instructions=c['total'],returningEntries=c['calls'],callbackClosure=closure)
 results[label]=v
for mode in ['ordinary','observer']:
 a,b=docs['control_'+mode],docs['candidate_'+mode]
 ca=dict(a['manifest']['configuration']);cb=dict(b['manifest']['configuration'])
 for key in ['artifactDirectory','resultDirectory']:ca.pop(key);cb.pop(key)
 assert ca==cb,(ca,cb)
 assert a['population']['counts']==b['population']['counts']
 assert all(a['run'][k]==b['run'][k] for k in workkeys)
for model in ['control','candidate']:
 a,b=results[model+'_ordinary'],results[model+'_observer']
 results[model+'_ordinary_observer_placement_equal']=all(a[k]==b[k] for k in ['rounds','drainRounds','simulatedMillis','physicalBatches','latency'])
change=lambda after,before:100*(int(after)/int(before)-1)
comparison={'runtime':'623f8d6b','control_runtime':'8b239b71','exact_final_work':expected,'configurations_match':True,'errors_traps_tails_zero':True,'all_counter_sums_and_callback_closure':True,**results,'instruction_change_percent':change(results['candidate_observer']['instructions'],results['control_observer']['instructions']),'ordinary_cycle_charge_change_percent':change(results['candidate_ordinary']['cyclesCharged'],results['control_ordinary']['cyclesCharged']),'scope':'Full100k users, 250rps/subnet,8subnets×8canisters,40warmup+80measured333ms rounds and full drain. Whole entry instructions include matched diagnostic overhead. Primary throughput/latency use ordinary; placement differences remain explicit. Concurrent host walls are not sequential speed comparisons.'}
out=folder/'final-compact-body-chat-canonical/comparison.json';out.write_text(json.dumps(comparison,indent=2)+'\n')
print(json.dumps({k:v for k,v in comparison.items() if k not in results},indent=2))
for k,v in results.items():
 if isinstance(v,dict):print(k,json.dumps({x:v[x] for x in ['rounds','drainRounds','cyclesCharged','physicalBatches','latency','instructions','returningEntries'] if x in v}))
 else:print(k,v)
