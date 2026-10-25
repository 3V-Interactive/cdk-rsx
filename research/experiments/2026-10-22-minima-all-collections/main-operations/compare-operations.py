#!/usr/bin/env python3
import gzip
import hashlib
import json
from decimal import Decimal, getcontext
from pathlib import Path
getcontext().prec = 36
ROOT = Path('/srv/shared/code/icrustmem/playground/minima-all-20261022/results/ops')
OUT = ROOT.parent / 'main/operations-comparison'
OUT.mkdir(exist_ok=False)
load = lambda p: json.loads(p.read_text())
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
fmt = lambda n: format(n, 'f')
def metric(row, key):
    a = row[key]
    assert int(a['samples']) == 32 and int(a['meanDenominator']) == 32
    return Decimal(a['meanNumerator']) / Decimal(a['meanDenominator'])
def without_body(reply):
    return {k: str(v) for k, v in reply.items() if k not in ['body_instructions', 'temporary_blocks']}
def audit_trace(row):
    trace = load_gzip(Path(row['tracePath']))
    assert not trace['truncated'] and int(trace['dropped_executions']) == 0
    assert int(trace['dropped_instructions']) == 0 and not trace['dropped_instructions_incomplete']
    executions = trace['executions']
    assert len(executions) == 32
    instructions, fees, accessed, dirty = [], [], [], []
    sequences = []
    for execution in executions:
        assert execution['function'] == 'canister_update ' + row['method']
        assert execution['attempt']['status'] == 'completed'
        assert execution['disposition']['state'] == 'committed'
        assert execution['attempt']['instructions_available']
        assert execution['attempt']['memory_details_available'] and not execution['detail_truncated']
        sequences.append(int(execution['sequence_number']))
        instructions.append(int(execution['instructions']))
        fees.append(int(execution['page_access_instructions']))
        accessed.append(sum(int(end)-int(start) for start,end in execution['accessed_pages']))
        dirty.append(sum(int(end)-int(start) for start,end in execution['dirty_pages']))
    assert sequences == sorted(set(sequences))
    for key, values in [('instructions', instructions), ('heapPageFees', fees), ('accessedHeapRegions', accessed), ('dirtyHeapRegions', dirty)]:
        assert sum(values) == int(row[key]['total'])
        assert min(values) == int(row[key]['min']) and max(values) == int(row[key]['max'])
    assert len(row['replies']) == len(row['oracles']) == len(row['starts']) == 32
    for reply, oracle in zip(row['replies'], row['oracles']):
        if row['method'] == 'lookup':
            assert int(reply['checksum']) == int(oracle['checksum'])
            assert int(reply['found']) == int(oracle['found'])
            assert int(reply['exact_lookups']) == row['count']
        else:
            for k,v in oracle.items(): assert int(reply[k]) == int(v), (row['label'],k)
            assert int(reply['accepted']) + int(reply['rejected']) == row['count']
            assert int(reply['temporary_blocks']) > 0
    return {'sha256': sha(Path(row['tracePath'])), 'executions': len(executions), 'instructionTotalsComplete': True,
            'memoryDetailsComplete': True, 'committed': True}
def load_gzip(p): return json.loads(gzip.decompress(p.read_bytes()))

data = {}
for name in ['control','current']:
    directory = ROOT / 'control-run-v2' if name == 'control' else ROOT.parent / 'main/operations-run'
    rows = [json.loads(line) for line in (directory/'rows.jsonl').read_text().splitlines()]
    assert len(rows) == 37 and len(set(row['label'] for row in rows)) == 37
    receipt = load(directory/'host-receipt.json')
    capture = load(directory/('failure.json' if name == 'control' else 'results.json'))
    assert len(capture['rows']) == 37 and len(capture['profiles']) == 6
    if name == 'current':
        assert capture['status'] == 'PASS'
        assert len(capture['profileCoverage']['qualifiedDiagnosticRows']) == 6
    assert receipt['samples'] == 32
    assert load(directory/'session/shutdown.json')['temporaryDirectoryRemoved']
    traces = {row['label']: audit_trace(row) for row in rows}
    profiles = {}
    for item in capture['profiles']:
        p = item['profile']
        assert not p['truncated'] and not p['pageDetailsTruncated'] and not p['stackDetailsTruncated']
        assert p['ledger']['reconciled'] and int(p['ledger']['unexplained_instructions']) == 0
        assert int(p['ledger']['reported_instructions']) == int(p['instructions'])
        assert item['observerInstructionDelta'] == '0'
        assert item['value'] == item['unprofiledCompanion']['value']
        rules = {r['rule_id']: r for r in p['rules']}
        stable = rules.get('ic.stable.api.v1', {'events':'0','instructions':'0'})
        calls = int(stable['events'])
        payload = int(stable['instructions'])-20*calls
        assert payload >= 0
        reads = sum(int(rules.get(k, {'events':'0'})['events']) for k in ['ic.stable.read.direct.v1','ic.stable.read.native.v1'])
        assert calls >= reads
        profiles[item['row']['label']] = {'row':item['row'], 'instructions':p['instructions'], 'ledger':p['ledger'],
          'rules':p['rules'], 'apiCalls':p['apiCalls'], 'observerInstructionDelta':item['observerInstructionDelta'],
          'stable_replacement_calls':calls, 'stable_payload_bytes':payload, 'stable_read_calls':reads,
          'stable_write_calls':calls-reads,
          'direct_read_calls':int(rules.get('ic.stable.read.direct.v1',{'events':'0'})['events']),
          'native_read_calls':int(rules.get('ic.stable.read.native.v1',{'events':'0'})['events']),
          'profile_trace':item['tracePath'], 'unprofiled_trace':item['unprofiledCompanion']['tracePath']}
    data[name] = {'rows':rows, 'receipt':receipt, 'traceAudits':traces, 'profiles':profiles,
                  'session':load(directory/'session/receipt.json'), 'populatedInspection':load(directory/'inspection/operations-populated.json')}
# Guard/diagnostic scheduling and source-receipt paths changed in the final
# production host. Primary row recipes, oracle/checks and call-series did not.
old_host = (ROOT.parent/'sketch-filters/operations-host-v2.mjs').read_text()
new_host = Path('/srv/shared/code/icrustmem/bench/minima/operations.mjs').read_text()
for first,last in [('export function operationRows()', 'function interfaceChecks('),
                   ('  const samples = Number(', '  const output = resolve('),
                   ('    for (const row of selected) {', '    const diagnostics = selected.filter(')]:
    old = old_host[old_host.index(first):old_host.index(last)]
    new = new_host[new_host.index(first):new_host.index(last)]
    if first == '    for (const row of selected) {':
        new = new[:new.index('    // Full P12 estimates')]
    assert old == new, first
old_candidate = Path('/srv/shared/code/icrustmem/playground/minima-all-20261022/worktrees/ops/bench/minima/src/tables/operations.rs')
new_candidate = Path('/srv/shared/code/icrustmem/bench/minima/src/tables/operations.rs')
assert sha(old_candidate) == sha(new_candidate)
assert data['current']['receipt']['artifact']['sourceUnchangedDuringBuild'] is True
assert data['control']['receipt']['starts'] == data['current']['receipt']['starts']
assert data['control']['session']['binarySha256'] == data['current']['session']['binarySha256']
assert data['control']['receipt']['artifact']['interfaceSha256'] == data['current']['receipt']['artifact']['interfaceSha256']

pairs=[]
for a,b in zip(data['control']['rows'], data['current']['rows']):
    for key in ['label','method','kind','count','starts','samples']: assert a[key] == b[key]
    assert a['oracles'] == b['oracles']
    assert [without_body(v) for v in a['replies']] == [without_body(v) for v in b['replies']]
    metrics={}
    for key in ['instructions','bodyCounter0','heapPageFees','accessedHeapRegions','dirtyHeapRegions']:
        old,new=metric(a,key),metric(b,key)
        metrics[key]={'control':fmt(old),'current':fmt(new),'delta':fmt(new-old),
                      'percent':fmt((new-old)*100/old) if old else None}
    blocks = lambda row: sorted({int(v['temporary_blocks']) for v in row['replies']}) if row['method']=='exercise' else None
    pairs.append({'label':a['label'],'kind':a['kind'],'method':a['method'],'count':a['count'],'samples':32,
                  'metrics':metrics,'temporary_blocks':{'control':blocks(a),'current':blocks(b)},
                  'businessWorkMatched':True,'traceAudits':{name:data[name]['traceAudits'][a['label']] for name in data}})
profiles=[]
assert data['control']['profiles'].keys() == data['current']['profiles'].keys()
for label in data['control']['profiles']:
    a,b=(data[name]['profiles'][label] for name in ['control','current'])
    ledger={key:{'control':a['ledger'][key],'current':b['ledger'][key],
                 'delta':str(int(b['ledger'][key])-int(a['ledger'][key]))}
            for key in a['ledger'] if key.endswith('_instructions')}
    profiles.append({'label':label,'control':a,'current':b,'ledgerComparison':ledger})
status={'primaryTimings':'PASS','rows':37,'callsPerRow':32,'profileAttribution':'SIX_BOUNDED_PROFILES_PASS_OTHERS_UNQUALIFIED',
 'qualifiedProfiles':len(profiles),'unqualified':[
  'P12 HLL, Count-Min, frozen builders and full Cuckoo have no default final-Main profile attribution',
  'Historical old/A probes preserved P12 and CMS stack-detail limits and FrozenMap trace truncation'],
 'note':'No completeness guard was relaxed. Full primary instruction/page/work rows are qualified independently of profile attribution.'}
result={'status':status,'controlArtifact':data['control']['receipt']['artifact'],
 'currentArtifact':data['current']['receipt']['artifact'],'rows':pairs,'profiles':profiles,
 'scope':'Complete build/verify/drop or grouped lookup updates; preparation included. No no-op subtraction. No KEEP/rollback qualification.',
 'stablePayloadDerivation':'For these wasm64 nonempty replacements, pinned catalog ic.stable.api.v1 charges 20+length. Payload bytes = rule instructions - 20*rule events, combined read+write bytes. Native/heap taxes remain separate.',
 'catalog':str(ROOT/'control-run-v2/session/computation-catalog.json'),
 'beforeInspections':{name:data[name]['populatedInspection'] for name in data},
 'finalMainAfterInspection':load(ROOT.parent/'main/operations-run/inspection/operations-finished.json'),
 'profileCoverage':load(ROOT.parent/'main/operations-run/results.json')['profileCoverage'],
 'protocolAudit':'Primary operation rows, oracles/checks, sample/start series and guest exercise module are unchanged from the validated candidate fixture. Old missing APIs use fixture-only scalar loops.'}
(OUT/'comparison.json').write_text(json.dumps(result,indent=2)+'\n')
lines=['# Supplementary operations: old 9ede fixture vs final Main','',
 '37 complete primary rows × 32 fresh committed calls per version. Every business result/work count matches. Preparation, verification and Drop are included for temporary rows. No subtraction. Both versions use identical primary row recipes, oracles, count/start series and public Wire interface; final Main uses the corrected production descriptor guard and six bounded diagnostics.','',
 'Primary timing/page/work qualification: PASS. Six matched diagnostic profiles pass all strict completeness checks and have zero observer delta. Final Main production runner PASS includes all 37 primary rows and those six diagnostics. Other operations have no default stack/API attribution; historical rejected probes remain preserved.','',
 '| Row | Before instructions | After instructions | Change | Heap fee change | Temporary blocks before → after |',
 '| --- | ---: | ---: | ---: | ---: | ---: |']
for row in pairs:
    m=row['metrics']; blocks=row['temporary_blocks']; bs='—' if blocks['control'] is None else f"{blocks['control']} → {blocks['current']}"
    lines.append(f"| {row['label']} | {m['instructions']['control']} | {m['instructions']['current']} | {Decimal(m['instructions']['percent']):+.2f}% | {m['heapPageFees']['delta']} | {bs} |")
lines += ['', 'SlotArena grouping improves repeated/neighboring requests but regresses distant reads at both measured counts. Prefix grouping improves all measured patterns. Bloom construction across the 4096-key chunk boundary and Cuckoo high occupancy/Full improve when all preparation and verification are included. Frozen builders improve at every measured size. These complete endpoint comparisons include the final Main allocator/collection changes and are not isolated estimates of optional patch contributions. The earlier A optional-source comparison is retained separately for selection evidence.', '',
 '| Complete diagnostic | Stable calls before → after | Stable payload bytes before → after | Direct/native reads before → after | Heap charges before → after | Native stable charges before → after |',
 '| --- | ---: | ---: | ---: | ---: | ---: |']
for row in profiles:
    a,b=row['control'],row['current']
    lines.append(f"| {row['label']} | {a['stable_replacement_calls']} → {b['stable_replacement_calls']} | {a['stable_payload_bytes']} → {b['stable_payload_bytes']} | {a['direct_read_calls']}/{a['native_read_calls']} → {b['direct_read_calls']}/{b['native_read_calls']} | {a['ledger']['heap_page_instructions']} → {b['ledger']['heap_page_instructions']} | {a['ledger']['stable_page_instructions']} → {b['ledger']['stable_page_instructions']} |")
lines += ['', 'Stable payload bytes use the exact pinned rule (20 + nonempty byte length); read/write payloads are combined. API replacement fees, direct/native path decisions, heap fees and native stable fees are kept separate in comparison.json. Do not extrapolate these six ledgers to unprofiled operations or larger counts.', '', 'Unqualified profile attribution:', '']
lines += ['- '+s for s in status['unqualified']]
lines += ['', 'Old primary windows are reused by exact hashes. The initial old/A 37-row runs stopped only after primary timing completion at strict profile limits; none of those failed traces was cleared or represented as complete. Final Main completes its production runner with the six bounded profiles and before/after capacity inspections. Old end-of-suite capacity inspection is unavailable from the rejected historical run. Per-call temporary block counts, restored live-layout checks and complete per-window heap regions are retained. Both timing servers shut down cleanly.','']
(OUT/'comparison.md').write_text('\n'.join(lines))
print(json.dumps(status,indent=2))
for r in pairs:
    if r['label'].startswith(('bloom-','cuckoo-','slot-get-many-distant')):
        print(r['label'],r['metrics']['instructions'])
print(OUT)
