from pathlib import Path
import hashlib, json

base = Path('/srv/shared/code/icrustmem')
folder = base/'rrt/tmp/perf-round3'
control_folder = base/'rrt/tmp/perf-round2'
def raw(name):
    directory = control_folder if name.startswith('phase7-') else folder
    paths = list((directory/name).glob('heavy-*.json'))
    assert len(paths) == 1, paths
    return paths[0]
paths = {
    'control_ordinary':raw('phase7-native-heads-full-ordinary-16'),
    'control_observer':raw('selected87e-control-full-observer-16'),
    'candidate_ordinary':raw('saved-completion-full-ordinary-16'),
    'candidate_observer':raw('saved-completion-full-observer-16')}
expected = dict(rootWorkflows=18000,childWorkflows=1200,totalWorkflows=19200,
                workflowSteps=594000,processedEndpointMessages='180000',dispatches=27600,
                wireItems='360000',ingressSubmitted=18000,ingressRejected=0,traps=0,taskAttempts='202800',
                requestItems='178800',resultItems='178800',scheduleItems='1200',eventItems='1200',
                wireFramesOffered='360000',reofferedFrames='0',verifiedCanonicalBlocks=1024)
configuration = dict(canisters=16,workloadName='heavy',roundMillis=600,
    budget='500000000',concurrency=4096,batchBytes=1900000,callbacks=40,rates=[1000],
    arrivalRounds=30,maxRounds=1000,batchSizes=[1024],crossSubnet=False)
# Preserve every workload/admission/timing/budget configuration key within mode.
for mode in ['ordinary', 'observer']:
    old_config = json.loads(paths['control_'+mode].read_text())['manifest']['configuration']
    new_config = json.loads(paths['candidate_'+mode].read_text())['manifest']['configuration']
    assert old_config == new_config, (mode, old_config, new_config)
runs = {}
for label,path in paths.items():
    document = json.loads(path.read_text())
    assert all(document['manifest']['configuration'][k] == v for k,v in configuration.items()), label
    assert document['manifest']['pocketIcSha256'] == '69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792'
    assert len(document['runs']) == 1
    run = document['runs'][0]
    assert all(run[k] == v for k,v in expected.items()), label
    assert len(run['perCanister']) == 16
    for row in run['perCanister']:
        assert row['pending'] == row['eventWaits'] == row['rejected'] == '0'
        assert row['workflow']['failedExecutions'] == row['workflow']['failed'] == '0'
        assert row['metrics']['callFailures'] == '0'
        assert all(row['transport'][k] == '0' for k in ['completions','incoming','activeCalls','outgoing'])
        assert all(row['scheduler'][k] == '0' for k in ['permits','callbackUnits','ready','immediateArmed'])
    result = {k:run[k] for k in ['rounds','simulatedMillis','physicalCalls','cyclesCharged','wallMillis','latencyMillis']}
    result.update(path=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),wasm_sha256=document['manifest']['wasmSha256'])
    if 'observer' in label:
        instructions = run['messageInstructions']
        entries = {e['label']:int(e['count']) for e in instructions['entries']}
        assert all(n == 0 for k,n in entries.items() if 'cleanup' in k)
        assert entries['cdk_reply_or_reject'] == entries['canister_update reactor_receive']+entries['canister_update reactor_turn']
        assert entries['timer_scope_reply_or_reject'] == entries['canister_update <cdk-rsx internal> timer_executor']
        assert sum(int(e['instructions']) for e in instructions['entries']) == int(instructions['total'])
        assert sum(int(e['count']) for e in instructions['entries']) == int(instructions['calls'])
        result.update(instructions=instructions['total'],returningEntries=instructions['calls'])
    runs[label] = result
for model in ['control','candidate']:
    a,b = runs[model+'_ordinary'],runs[model+'_observer']
    runs[model+'_placement_equal'] = all(a[k] == b[k] for k in ['rounds','simulatedMillis','physicalCalls','latencyMillis'])
canonical = folder/'saved-completion-fourcans-canonical'
package = json.loads((canonical/'package-receipt.json').read_text())
assert runs['candidate_ordinary']['wasm_sha256'] == package['ordinary']['sha256']
assert runs['candidate_observer']['wasm_sha256'] == package['observer']['sha256']
old = json.loads((control_folder/'phase7-native-heads-fourcans-canonical/canonical-equality.json').read_text())
assert runs['control_ordinary']['wasm_sha256'] == old['wasm_sha256']
change = lambda after,before:100*(after/before-1)
comparison = {
    'control_runtime':'87e836c42a64d11b16ab4bc604e124b378662d75',
    'reactor_runtime':'1ee070bf','frozen_source':'db1fcc9c','qualified_build_dependency':'dacd875f base',
    'exact_work':expected,'configuration':configuration,
    'all_work_matches':True,'all_tails_zero':True,'all_errors_rejections_traps_zero':True,
    'ordinary_observer_placement_and_latency_equal':runs['control_placement_equal'] and runs['candidate_placement_equal'],
    **runs,
    'instruction_change_percent':change(int(runs['candidate_observer']['instructions']),int(runs['control_observer']['instructions'])),
    'ordinary_cycle_charge_change_percent':change(runs['candidate_ordinary']['cyclesCharged'],runs['control_ordinary']['cyclesCharged']),
    'scope':'Full16 exact-work gate after full8 pass; selected87e observer control freshly run with identical existing artifact; same original qualified ordinary16 control. Lifecycle qualification separate. Whole returning-entry Counter0 includes encoding, runtime and transport work plus matched observer overhead; ordinary cycles remain separate. Fresh instances, no cross-contract saved-state reuse.'}
(canonical/'full16-comparison.json').write_text(json.dumps(comparison,indent=2)+'\n')
print(json.dumps(comparison,indent=2))
