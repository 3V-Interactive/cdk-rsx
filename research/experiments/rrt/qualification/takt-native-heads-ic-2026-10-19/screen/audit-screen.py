#!/usr/bin/env python3
from pathlib import Path
import hashlib,json
base=Path('/srv/shared/code/icrustmem')
root=base/'rrt/tmp/perf-round2'
control_receipt=json.loads((base/'rrt/tmp/perf-round1/screen-phase4/screen-receipt.json').read_text())
control_observer=Path(control_receipt['summary']['result']['path'])
def raw(directory):
    paths=list((root/directory).glob('heavy-*.json'))
    assert len(paths)==1,paths
    return paths[0]
paths={'control_ordinary':raw('phase4-short-ordinary'),'candidate_ordinary':raw('phase7-native-terminal-short-ordinary'),'control_observer':control_observer,'candidate_observer':raw('phase7-native-terminal-short-observer')}
expected=dict(rootWorkflows=1800,childWorkflows=120,totalWorkflows=1920,workflowSteps=59400,processedEndpointMessages='18000',dispatches=2760,wireItems='36000',ingressSubmitted=1800,ingressRejected=0,traps=0)
configuration=dict(canisters=8,workloadName='heavy',roundMillis=600,budget='500000000',concurrency=4096,batchBytes=1900000,callbacks=40,rates=[1000],arrivalRounds=3,maxRounds=1000,batchSizes=[1024],crossSubnet=False)
runs={}
for label,path in paths.items():
    doc=json.loads(path.read_text())
    assert all(doc['manifest']['configuration'][k]==v for k,v in configuration.items()),label
    assert len(doc['runs'])==1
    run=doc['runs'][0]
    assert all(run[k]==v for k,v in expected.items()),label
    assert doc['manifest']['pocketIcSha256']=='69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792'
    for row in run['perCanister']:
        assert row['pending']==row['eventWaits']==row['rejected']=='0'
        assert row['workflow']['failedExecutions']==row['workflow']['failed']=='0'
        assert row['metrics']['callFailures']=='0'
        assert all(row['transport'][k]=='0' for k in ['completions','incoming','activeCalls','outgoing'])
        assert all(row['scheduler'][k]=='0' for k in ['permits','callbackUnits','ready','immediateArmed'])
    summary={k:run[k] for k in ['rounds','simulatedMillis','physicalCalls','cyclesCharged','wallMillis','latencyMillis']}
    summary['path']=str(path)
    summary['sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
    if 'observer' in label:
        instructions=run['messageInstructions']
        entries={e['label']:int(e['count']) for e in instructions['entries']}
        assert all(n==0 for k,n in entries.items() if 'cleanup' in k)
        assert entries['cdk_reply_or_reject']==entries['canister_update reactor_receive']+entries['canister_update reactor_turn']
        assert entries['timer_scope_reply_or_reject']==entries['canister_update <cdk-rsx internal> timer_executor']
        summary.update(instructions=instructions['total'],returningEntries=instructions['calls'])
    runs[label]=summary
change=lambda after,before:100*(after/before-1)
comparison={'exact_work':expected,'configuration':configuration,'all_work_matches':True,'all_tails_zero':True,'all_traps_failures_rejections_zero':True,**runs,'instruction_change_percent':change(int(runs['candidate_observer']['instructions']),int(runs['control_observer']['instructions'])),'ordinary_cycle_charge_change_percent':change(runs['candidate_ordinary']['cyclesCharged'],runs['control_ordinary']['cyclesCharged']),'scope':'Whole returning-entry Counter0 instructions include receive,timer,selfcall,workflow/reducer/block,ACK/callback work plus small matched observer overhead. Ordinary IC cycle debits are separate. Host times are not isolated speed measurements.'}
(root/'phase7-fourcans-native-terminal/comparison.json').write_text(json.dumps(comparison,indent=2)+'\n')
print(json.dumps(comparison,indent=2))
