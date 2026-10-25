from pathlib import Path
from collections import defaultdict
import hashlib
import json

ROOT = Path('/srv/shared/code/icrustmem')
HERE = ROOT / 'rrt/tmp/perf-round8/motoko16-driver'
raw = next((ROOT / 'rrt/tmp/perf-round8/motoko-outer-full-16-v2').glob('*.json'))
old = next((ROOT / 'rrt/tmp/matched-large/motoko-fourcans-16').glob('*.json'))
data = json.loads(raw.read_bytes())
run = data['runs'][0]
control = json.loads(old.read_bytes())['runs'][0]

def pin(path):
    path = Path(path)
    b = path.read_bytes()
    return dict(path=str(path), bytes=len(b), sha256=hashlib.sha256(b).hexdigest())

assert data['manifest']['wasmSha256'] == '1c0c4f9b4a4d2d9fbbbf7af989966828f1041812ec23d22dccedb2cd3c37c715'
assert run['canisters'] == 16 and run['rounds'] == 50
for name, expected in dict(rootWorkflows=18000, childWorkflows=1200, totalWorkflows=19200,
                           workflowSteps=594000, dispatches=27600, verifiedCanonicalBlocks=1024,
                           processedEndpointMessages=180000, taskAttempts=202800, wireItems=360000,
                           requestItems=178800, resultItems=178800, scheduleItems=1200,
                           eventItems=1200, physicalCalls=2133).items():
    assert int(run[name]) == expected, name
for name in ['rounds', 'simulatedMillis', 'rootWorkflows', 'childWorkflows', 'totalWorkflows',
             'workflowSteps', 'processedEndpointMessages', 'dispatches', 'taskAttempts',
             'wireItems', 'physicalCalls', 'certifiedThrough', 'latencyMillis',
             'requestItems', 'resultItems', 'scheduleItems', 'eventItems', 'offeredFrames', 'wireFramesOffered']:
    assert run[name] == control[name], name
assert len(run['roundsSeries']) == len(control['roundsSeries']) == 50
for before, after in zip(control['roundsSeries'], run['roundsSeries']):
    assert {k:v for k,v in before.items() if k not in ['rts','accountedInstructions','perCanisterInstructions']} == {
        k:v for k,v in after.items() if k not in ['rts','accountedInstructions','perCanisterInstructions']}
for before, after in zip(control['perCanister'], run['perCanister']):
    assert {k:v for k,v in before.items() if k != 'rts'} == {k:v for k,v in after.items() if k != 'rts'}
    assert all(int(after['transport'][k]) == 0 for k in ['outgoing','incoming','completions','activeCalls'])
    assert all(int(after['scheduler'][k]) == 0 for k in ['ready','immediateArmed','callbackUnits','permits'])
    assert all(int(after[k]) == 0 for k in ['pending','eventWaits','rejected'])
    assert all(int(after['workflow'][k]) == 0 for k in ['failed','failedExecutions'])

intervals = run['messageInstructions']
total = defaultdict(lambda: [0, 0])
assert len(intervals['before']) == len(intervals['after']) == 16
for before, after in zip(intervals['before'], intervals['after']):
    assert before['canister'] == after['canister']
    assert len(before['entries']) == len(after['entries']) == 28
    for a,b in zip(before['entries'], after['entries']):
        assert a['label'] == b['label']
        delta = [int(b['sum']) - int(a['sum']), int(b['count']) - int(a['count'])]
        assert min(delta) >= 0
        total[b['label']][0] += delta[0]
        total[b['label']][1] += delta[1]
for entry in intervals['entries']:
    assert total[entry['label']] == [int(entry['instructions']), int(entry['count'])]
assert sum(x[0] for x in total.values()) == int(intervals['total']) == 202444990872
assert sum(x[1] for x in total.values()) == int(intervals['calls']) == 29131
count = lambda label: total[label][1]
assert count('canister_update reactor_receive') == count('motoko_reply_6') == 2133
assert count('canister_update __motoko_async_helper') == count('motoko_reply_0') + count('motoko_reply_7') == 3197
assert all(v[1] == 0 for k,v in total.items() if any(word in k for word in ['reject','cleanup','upgrade','stabiliz']))
assert run['traps'] == 0

tail = run['maintenanceTail']
assert tail['finished'] and tail['rounds'] == tail['simulatedMillis'] == tail['cyclesCharged'] == 0
assert tail['traps'] == [] and tail['verifiedPublishedBlocks'] == 16
assert tail['messageInstructions']['before'] == intervals['after']
assert tail['messageInstructions']['after'] == intervals['after']
assert int(tail['messageInstructions']['total']) == int(tail['messageInstructions']['calls']) == 0
assert tail['certifiedThroughBefore'] == tail['certifiedThrough'] == run['certifiedThrough'] == ['1724'] * 16
assert tail['regionStatsBefore'] is None and tail['regionStatsAfter'] is None
assert int(run['completedWithMaintenance']['messageInstructions']) == 202444990872

before = json.loads((HERE / 'source-before.json').read_text())
after = json.loads((HERE / 'source-after-run.json').read_text())
assert before == after
for row in after:
    assert row == pin(row['path'])
process = json.loads((HERE / 'process-receipt.json').read_text())
assert process['returncode'] == 0 and process['allInputHashesUnchanged'] and process['processReaped']

receipt = dict(
    format=1, status='PASS', executor='perf_ic', accountingReview='perf_ic; root independent review remains separate',
    raw=pin(raw), historicalOrdinary16=pin(old), process=pin(HERE / 'process-receipt.json'),
    sourceBefore=pin(HERE / 'source-before.json'), sourceAfter=pin(HERE / 'source-after-run.json'),
    launch=pin(HERE / 'launch.json'), audit=pin(__file__),
    frozenHostAndArtifactFiles=len(before), noCompilation=True, neighborWrites=False,
    artifact=data['manifest']['wasmSha256'], originalArtifact='0d0c398b486645575f8488725fe9db16cf1cf1943bdb66f49a4827e4e6a6a8de',
    server=data['manifest']['pocketIcSha256'],
    configuration=data['manifest']['configuration'],
    work=dict(roots=18000, children=1200, workflows=19200, visits=594000, attempts=202800,
              endpointDeliveries=180000, blocks=27600, wireItems=360000, canonicalSamples=1024),
    primary=dict(counter0=202444990872, entries=29131, rounds=50, simulatedMillis=30000,
                 physicalBatches=2133, cyclesCharged=run['cyclesCharged'], latencyMillis=run['latencyMillis']),
    callbackClosure=dict(peerReceives=2133, typedAcks=2133, asyncHelpers=3197, unitReplies=3189,
                         booleanReplies=8, rejectCleanupUpgrade=0),
    publicationTail=dict(rounds=0, counter0=0, cycles=0, finalPublishedIndex=[1724]*16,
                         verifiedFinalBlocks=16, regionStats=None),
    combined=run['completedWithMaintenance'],
    ordinaryComparison=dict(all50PlacementRowsExact=True, allNonRtsFinalStateExact=True,
                            ordinaryCycles=control['cyclesCharged'], observerCycles=run['cyclesCharged'],
                            cyclesPercent=100*(run['cyclesCharged']/control['cyclesCharged']-1)),
    entries=[dict(label=k,instructions=v[0],count=v[1]) for k,v in total.items() if v[1]],
    scope=[
        'Complete successful returning update/global-timer/callback Counter0, including observer overhead; no query/replica-only/trapped work.',
        'Primary workflow/transport/immediate scheduler completion plus separately measured normal 600ms publication tail before management snapshots.',
        'All final published tips and callback identities close; no forced GC or full physical heap collection claim. Motoko collector phase/debt is not exposed.',
        'RTS lifetime instructions remain separate: 202438620132 for this observer run; never substitute them for Counter0.',
        'First host import-resolution failure occurred before instance creation/work and is preserved under attempt-import-failed; successful workload executed once.',
    ],
)
(HERE / 'accounting-review.json').write_text(json.dumps(receipt, indent=2) + '\n')
print(json.dumps(receipt, indent=2))
