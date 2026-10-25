from pathlib import Path
import hashlib,json
base=Path('/srv/shared/code/icrustmem')
control=next((base/'rrt/tmp/perf-round1/phase4-chat-outer-100k-250').glob('*100000users-250rate-333ms.json'))
candidate=next((base/'rrt/tmp/perf-round2/phase7-native-heads-chat-observer-100k-250').glob('*100000users-250rate-333ms.json'))
docs=[json.loads(p.read_text()) for p in [control,candidate]]
def configuration(d):return {k:v for k,v in d['manifest']['configuration'].items() if k not in ['artifactDirectory','resultDirectory']}
assert configuration(docs[0])==configuration(docs[1])
expected={'admitted':79920,'completed':79920,'committed':79920,'channelMessages':75924,'directMessages':3996,'directCopies':3996,'evicted':9037,'pending':0,'transportQueued':0,'activeCalls':0,'callFailures':0,'failed':0,'rejected':0}
expected_workflow={'admitted':79920,'completed':323676,'attempts':83916,'entered':323676,'failedExecutions':0,'failed':0,'succeeded':79920}
results={}
for label,p,d in zip(['control','candidate'],[control,candidate],docs):
 r=d['run']
 assert d['population']['counts']=={'users':100000,'channels':2000,'memberships':300182}
 assert r['finished'] is True and r['submitted']==r['readReplies']==79920
 assert r['admissionRejected']==r['ingressErrors']==0 and r['errors']==[]
 assert r['observationStatus']=='complete' and r['sustainability']['qualified'] is True
 assert r['verification']['traps']==0 and all(r['final'][k]==v for k,v in expected.items())
 assert {k:sum(int(row['workflow'][k]) for row in r['finalRows']) for k in expected_workflow}==expected_workflow
 for row in r['finalRows']:
  assert row['pending']=='0' and row['workflow']['failedExecutions']==row['workflow']['failed']=='0'
  assert row['metrics']['callFailures']=='0'
  assert all(row['transport'][k]=='0' for k in ['completions','incoming','activeCalls','outgoing'])
  assert all(row['scheduler'][k]=='0' for k in ['permits','callbackUnits','ready','immediateArmed'])
 assert len(r['resourcesAfterDrain']['rows'])==64
 assert all(row['settings']['wasm_memory_limit']=='3221225472' and row['settings']['memory_allocation']=='0' for row in r['resourcesAfterDrain']['rows'])
 assert d['manifest']['server']['sha256']=='69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792'
 for x in d['manifest']['harness']:assert hashlib.sha256(Path(x['path']).read_bytes()).hexdigest()==x['sha256']
 ins=r['messageInstructions'];entries={e['label']:int(e['count']) for e in ins['entries']}
 assert sum(int(e['instructions']) for e in ins['entries'])==int(ins['total'])
 assert entries['cdk_reply_or_reject']==entries['canister_update reactor_receive']+entries['canister_update reactor_turn']
 assert entries['timer_scope_reply_or_reject']==entries['canister_update <cdk-rsx internal> timer_executor']
 assert all(n==0 for k,n in entries.items() if 'cleanup' in k)
 closure={k:int(v) for k,v in r['messageCallbackClosure'].items()}
 assert closure['sdkCallbacks']==closure['peerReceives']+closure['continuationCalls']
 assert closure['timerExecutors']==closure['timerCallbacks']
 results[label]={'path':str(p),'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'rounds':r['rounds'],'drainRounds':r['drainRounds'],'cyclesCharged':int(r['cyclesCharged']),'instructions':int(ins['total']),'returning_entries':int(ins['calls']),'callback_entries':entries,'callback_closure':closure,'final':r['final'],'latency':r['latency'],'sustainability':r['sustainability'],'verification':r['verification'],'harness_files':len(d['manifest']['harness']),'wire_totals':{k:sum(int(row['metrics'][k]) for row in r['finalRows']) for k in ['sentRequests','processedRequests','sentResults','sentEvents','sentNotifications','processedNotifications','acceptedFrames','duplicateFrames']}}
assert docs[0]['manifest']['harness']==docs[1]['manifest']['harness']
assert results['control']['wire_totals']==results['candidate']['wire_totals']
result={'qualification':'Canonical fixed-rate Chat100k/250 whole returning-entry observer, full warmup+measure+drain. Exact work, all successful callback/timer tails, bounded backlog. No capacity ceiling or trapped-execution accounting claim.','runtime_commit':'87e836c4','configuration':configuration(docs[0]),'exact_final':expected,'exact_workflow_totals':expected_workflow,'all_tails_zero':True,'harness_and_server_match':True,**results,'whole_returning_entry_instruction_change_percent':100*(results['candidate']['instructions']/results['control']['instructions']-1),'observed_cycle_charge_change_percent':100*(results['candidate']['cyclesCharged']/results['control']['cyclesCharged']-1)}
(candidate.parent/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k not in ['control','candidate','configuration']},indent=2))
for label in ['control','candidate']:print(label,json.dumps({k:v for k,v in results[label].items() if k in ['rounds','instructions','returning_entries','cyclesCharged','callback_closure','wire_totals']},indent=2))
