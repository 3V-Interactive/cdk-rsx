#!/usr/bin/env python3
from pathlib import Path
import hashlib,json
base=Path('/srv/shared/code/icrustmem')
output=base/'rrt/tmp/perf-round2/phase7-native-heads-full-observer-8'
control=next((base/'rrt/tmp/perf-round1/phase4-fourcans-outer-8').glob('heavy-*.json'))
candidate=next(output.glob('heavy-*.json'))
documents=[json.loads(p.read_text()) for p in [control,candidate]]
assert documents[0]['manifest']['configuration']==documents[1]['manifest']['configuration']
assert documents[1]['manifest']['configuration']['canisters']==8
assert documents[1]['manifest']['configuration']['crossSubnet'] is False
assert documents[1]['manifest']['wasmSha256']=='ee760e76239c0c937b3b1a7921313b5dfe9a7fa0a2f20a9bf02ea255accbfafb'
expected=dict(rootWorkflows=18000,childWorkflows=1200,totalWorkflows=19200,workflowSteps=594000,processedEndpointMessages='180000',dispatches=27600,wireItems='360000',ingressSubmitted=18000,ingressRejected=0,traps=0)
runs={}
for label,path,document in zip(['control','candidate'],[control,candidate],documents):
 assert len(document['runs'])==1
 r=document['runs'][0]
 assert all(r[k]==v for k,v in expected.items()),label
 assert document['manifest']['pocketIcSha256']=='69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792'
 instructions=r['messageInstructions'];entries={e['label']:int(e['count']) for e in instructions['entries']}
 assert all(n==0 for k,n in entries.items() if 'cleanup' in k)
 assert entries['cdk_reply_or_reject']==entries['canister_update reactor_receive']+entries['canister_update reactor_turn']
 assert entries['timer_scope_reply_or_reject']==entries['canister_update <cdk-rsx internal> timer_executor']
 assert sum(int(e['instructions']) for e in instructions['entries'])==int(instructions['total'])
 for row in r['perCanister']:
  assert row['pending']==row['eventWaits']==row['rejected']=='0'
  assert row['workflow']['failedExecutions']==row['workflow']['failed']=='0'
  assert row['metrics']['callFailures']=='0'
  assert all(row['transport'][k]=='0' for k in ['completions','incoming','activeCalls','outgoing'])
  assert all(row['scheduler'][k]=='0' for k in ['permits','callbackUnits','ready','immediateArmed'])
 for x in document['manifest']['harness']:
  assert hashlib.sha256(Path(x['path']).read_bytes()).hexdigest()==x['sha256']
 runs[label]={k:r[k] for k in ['rounds','simulatedMillis','physicalCalls','packingFactor','cyclesCharged','wallMillis','latencyMillis','schedulerTurns','instructionYields','taskAttempts','drainMillis','duringArrivals','steadyArrivals','verifiedCanonicalBlocks','certifiedThrough']}
 runs[label]['instructions']=int(instructions['total'])
 runs[label]['returning_entries']=int(instructions['calls'])
 runs[label]['callback_entries']=entries
 runs[label]['path']=str(path)
 runs[label]['sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
 runs[label]['last_rounds']=r['roundsSeries'][-10:]
result={'qualification':'Selected NativeMap terminal-trim full8 whole returning-entry observer, immutable ee760 artifact corresponding to e667 ordinary runtime. Canonical interface/lifecycle qualification is separate; no compilation for this run.','configuration':documents[0]['manifest']['configuration'],'exact_work':expected,'all_work_matches':True,'all_tails_zero':True,'all_traps_failures_rejections_zero':True,'harness_files_match_control':len(documents[0]['manifest']['harness']),**runs,'whole_returning_entry_instruction_change_percent':100*(runs['candidate']['instructions']/runs['control']['instructions']-1),'observed_cycle_charge_change_percent':100*(runs['candidate']['cyclesCharged']/runs['control']['cyclesCharged']-1),'feed_plus_drain_round_change_percent':100*(runs['candidate']['rounds']/runs['control']['rounds']-1),'scope':'Rounds include 30 arrival/feed rounds and full drain. CyclesCharged are IC cycle debits, not metered instructions. Host wall time is not an isolated capacity metric.', 'runtime_commit':'87e836c4', 'tool_commit':'3453ccae', 'retention_fix_exception':{'commit':'32b1b3be', 'accepted_main_commit':'a7502038', 'max_results_per_typed_engine':4096, 'upper_bound_total_workflows_per_canister':2400, 'typed_engines_per_canister':7, 'scope':'The result-retention eviction branch is inactive because even the total population per canister is below each typed engine limit; this does not qualify that independent correctness fix.'}}
(output/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k not in ['control','candidate','configuration']},indent=2))
for label in ['control','candidate']:
 print(label,json.dumps({k:v for k,v in runs[label].items() if k not in ['last_rounds','duringArrivals','steadyArrivals']},indent=2))
