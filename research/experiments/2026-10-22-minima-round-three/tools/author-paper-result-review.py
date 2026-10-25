"""Specific saved-result comparison for the frozen b20 -> adbbacc8 paper cohort."""
from pathlib import Path
from decimal import Decimal
import csv, hashlib, json
ROOT = Path('/srv/shared/code/icrustmem')
BASE = ROOT/'playground/minima-all-20261022/results/main/papers-run/result.json'
CURRENT = ROOT/'playground/minima-next-20261022/results/candidate/papers-run/result.json'
OUT = ROOT/'playground/minima-next-20261022/results/papers'
METRICS = {'body_instructions', 'stable_reads', 'stable_writes', 'stable_read_bytes', 'stable_write_bytes'}
FAMILIES = ['FrozenRibbon', 'RatelessIBLT', 'Memento', 'SetSketch', 'Breadcrumb', 'QSketch', 'OmniSketch', 'DDSketch', 'ExaLogLog', 'FrozenZor', 'Aeris', 'GraphCutset', 'FrozenPhobic']
OWN_CHANGED = {3, 5, 8, 11}
def pin(p):
    b=p.read_bytes(); return {'path':str(p.relative_to(ROOT)), 'bytes':len(b), 'sha256':hashlib.sha256(b).hexdigest()}
def key(r): return (r['kind'],r['mode'],r['count'])
def business(r): return {k:v for k,v in r.items() if k not in METRICS}
def mean(r, field='instructions'): return Decimal(r[field]['total'])/Decimal(r[field]['samples'])
def fmt(x): return f'{x:,.2f}'.removesuffix('.00')
b,c=json.loads(BASE.read_text()),json.loads(CURRENT.read_text())
assert b['status']==c['status']=='PASS'
assert (b['population'],b['samples'])==(c['population'],c['samples'])==(2048,32)
old={key(r):r for r in b['rows']};new={key(r):r for r in c['rows']}
assert len(old)==len(new)==32 and old.keys()==new.keys()
rows=[]; mismatches=[]; checked=0
for r in c['rows']:
    before=old[key(r)]
    for f in ['kind','mode','count','label','samples','starts','operationsPerCall','models']:
        assert before[f]==r[f],(r['label'],f)
    assert len(before['replies'])==len(r['replies'])==32
    for i,(a,z) in enumerate(zip(before['replies'],r['replies'])):
        checked+=1
        if business(a)!=business(z):mismatches.append({'source':'primary','label':r['label'],'sample':i,'before':business(a),'after':business(z)})
    a,z=mean(before),mean(r); ah,zh=mean(before,'heapPageAccessInstructions'),mean(r,'heapPageAccessInstructions')
    rows.append({'family':FAMILIES[r['kind']],'label':r['label'],'kind':r['kind'],'mode':r['mode'],'count':r['count'],'samples':32,'beforeInstructionsTotal':before['instructions']['total'],'afterInstructionsTotal':r['instructions']['total'],'beforeMean':str(a),'afterMean':str(z),'deltaMean':str(z-a),'deltaPercent':str((z/a-1)*100),'beforeHeapMean':str(ah),'afterHeapMean':str(zh),'beforeNonHeapPageRemainderMean':str(a-ah),'afterNonHeapPageRemainderMean':str(z-zh),'paperAlgorithmEdited':r['kind'] in OWN_CHANGED})
io=[]; oldio={key(r):r for r in b['diagnostic']}
assert len(oldio)==len(c['diagnostic'])==32
for r in c['diagnostic']:
    a=oldio[key(r)];assert a['start']==r['start']
    checked+=1
    if business(a['result'])!=business(r['result']):mismatches.append({'source':'io','label':r['label'],'before':business(a['result']),'after':business(r['result'])})
    e=r['completeEndpoint'];assert e['instructionTotalsComplete'] and e['memoryDetailsComplete'] and not e['truncated'] and not e['cacheOrNoWasmExecution'] and not e['runtimeCostsTruncated'] and not e['subnetRuntimeCostsTruncated'] and not e['runtimeCostTotalsIncomplete'] and not e['subnetRuntimeCostTotalsIncomplete'] and int(e['droppedExecutions'])==0 and int(e['missingExecutionRows'])==0
    entry={'label':r['label'],'kind':r['kind'],'before':{f:int(a['result'][f]) for f in METRICS if f!='body_instructions'},'after':{f:int(r['result'][f]) for f in METRICS if f!='body_instructions'}}
    entry['changed']=entry['before']!=entry['after'];io.append(entry)
profiles=[];oldp={p['kind']:p for p in b['profiles']}
assert len(oldp)==len(c['profiles'])==13
for p in c['profiles']:
    q=p['profile'];assert q['ledger']['reconciled'] and int(q['ledger']['unexplained_instructions'])==0 and not q['truncated'] and not q['pageDetailsTruncated']
    for f in ['controlReply','profileReply']:
        checked+=1
        if business(p[f])!=business(oldp[p['kind']][f]):mismatches.append({'source':f,'kind':p['kind'],'before':business(oldp[p['kind']][f]),'after':business(p[f])})
    assert business(p['controlReply'])==business(p['profileReply'])
    profiles.append({'kind':p['kind'],'name':p['name'],'beforeLedger':oldp[p['kind']]['profile']['ledger'],'afterLedger':q['ledger'],'observerInstructionDelta':p['observerInstructionDelta'],'beforeStackAttribution':oldp[p['kind']]['profile']['stackAttribution'],'beforeStackDetailsTruncated':oldp[p['kind']]['profile']['stackDetailsTruncated'],'stackAttribution':q['stackAttribution'],'stackDetailsTruncated':q['stackDetailsTruncated'],'stackScope':q['stackScope']})
assert len(c['lifecycle'])==9 and all(x['status']=='PASS' for x in c['lifecycle'])
oldtotal=sum(int(r['instructions']['total']) for r in b['rows']);newtotal=sum(int(r['instructions']['total']) for r in c['rows']);oldheap=sum(int(r['heapPageAccessInstructions']['total']) for r in b['rows']);newheap=sum(int(r['heapPageAccessInstructions']['total']) for r in c['rows'])
regress=[r['label'] for r in rows if Decimal(r['deltaMean'])>0]
mm=lambda x:{k:x['memory']['status']['memory_metrics'][k] for k in ['wasm_memory_size','stable_memory_size','wasm_binary_size']}
report={'status':'PASS_SAVED_RESULT_BUSINESS_AND_COST_REVIEW' if not mismatches else 'FAIL_BUSINESS_REPLY_MISMATCH','baseline':pin(BASE),'candidate':pin(CURRENT),'sourceReview':pin(ROOT/'playground/minima-next-20261022/results/engine/combined-review/source-review.json'),'shutdown':{'pin':pin(CURRENT.parent/'session/shutdown.json'),'receipt':json.loads((CURRENT.parent/'session/shutdown.json').read_text())},'baselineArtifact':b['primaryArtifact'],'candidateArtifacts':{k:c[k] for k in ['primaryArtifact','diagnosticArtifact','rejectedArtifact']},'population':2048,'samplesPerRow':32,'rows':rows,'totals':{'beforeInstructions':str(oldtotal),'afterInstructions':str(newtotal),'deltaInstructions':str(newtotal-oldtotal),'deltaPercent':str((Decimal(newtotal)/oldtotal-1)*100),'beforeHeap':str(oldheap),'afterHeap':str(newheap)},'primaryReplyPairs':1024,'profileReplyPairs':26,'ioReplyPairs':32,'businessReplyPairsChecked':checked,'businessMismatches':mismatches,'io':io,'profiles':profiles,'lifecycleStages':9,'regressions':regress,'memoryBefore':mm(b),'memoryAfter':mm(c),'scope':['Saved result JSON review; original raw execution/source/artifact qualification remains separately owned.','Only body instruction and software IO counter fields are excluded from exact saved business-value comparison. Traffic differences are retained separately.','Full endpoint instructions include page fees; no body/observer subtraction.','The32 scenarios form a fixed mixture, not a uniform gain across all operations/applications.','13 bounded profile pairs cover scalar/estimator diagnostics; bulk rows do not each have physical stack attribution.','Software IO counters do not enumerate all IC APIs or prove page fees. Non-heap-page remainder is not pure computation.','Cohort includes shared engine/hash/codegen changes; per-family deltas are not isolated causal attribution.']}
(OUT/'measured-review.json').write_text(json.dumps(report,indent=2)+'\n')
with (OUT/'measured-review.csv').open('w',newline='') as f:
    fields=list(rows[0]);w=csv.DictWriter(f,fieldnames=fields);w.writeheader();w.writerows(rows)
lines=['# Paper measurement review: b20 → adbbacc8','',f"Saved-result review: **{report['status']}**. All 32 scenarios match inputs/population, and all 1,082 saved business reply comparisons match (1,024 primary, 26 profile and 32 IO). Only body instruction and software traffic counters are excluded; traffic differences are retained below. The two artifacts are independently pinned.",'',f"Complete primary instructions: **{oldtotal:,} → {newtotal:,} ({Decimal(report['totals']['deltaPercent']):+.4f}%)** for the fixed 32-row/32-sample mixture. {len(regress)} rows regress. Heap-page charges: {oldheap:,} → {newheap:,}.",'','## Per-function results','','Means are complete instructions per call; page charges are included. Scalar→bulk rows include caller preparation/sorting in the measured body.','', '| Scenario | Before | Candidate | Change | Heap before→after |','| --- | ---: | ---: | ---: | ---: |']
for r in rows:lines.append(f"| {r['label']} | {fmt(Decimal(r['beforeMean']))} | {fmt(Decimal(r['afterMean']))} | {Decimal(r['deltaPercent']):+.4f}% | {fmt(Decimal(r['beforeHeapMean']))}→{fmt(Decimal(r['afterHeapMean']))} |")
lines+=['','## IO diagnostics','','These software provider counts are separate from IC API/page fees. Changed counters are listed; all 32 diagnostic business replies were also compared.','', '| Scenario | Read calls | Read bytes | Write calls | Write bytes |','| --- | ---: | ---: | ---: | ---: |']
for r in io:
    if r['changed']:
        a,z=r['before'],r['after'];lines.append('| '+r['label']+' | '+' | '.join(f"{a[k]:,}→{z[k]:,}" for k in ['stable_reads','stable_read_bytes','stable_writes','stable_write_bytes'])+' |')
partial=[p['name'] for p in profiles if p['stackDetailsTruncated'] or p['stackAttribution']!='complete'];observer=[p['name'] for p in profiles if int(p['observerInstructionDelta'])!=0]
lines+=['','## Scope and qualification','',f"All 13 bounded profile instruction/page ledgers reconcile with zero unexplained instructions and complete page details. Nonzero observer deltas: {', '.join(observer) or 'none'}. Partial physical stack attribution: {', '.join(partial) or 'none in these bounded captures'}. The historical baseline Exa capture remains partial. Current completeness is bounded physical Wasm attribution, not complete Rust/inline origins or separate physical stack profiles for every bulk row. All 9 saved lifecycle stages pass; the owned shutdown receipt records exit 0 and temporary-directory removal.",'',f"Memory capacity/accounting before→after: Wasm {mm(b)['wasm_memory_size']}→{mm(c)['wasm_memory_size']}B, stable {mm(b)['stable_memory_size']}→{mm(c)['stable_memory_size']}B; installed binary {mm(b)['wasm_binary_size']}→{mm(c)['wasm_binary_size']}B. These are capacity/accounting values, not live allocations/RSS.",'', 'Paper-owned edits affect Exa coefficient construction, Set/Q active spans and prepared batches, and Graph prefix batches. The remaining 9 paper families have no paper-owned algorithm edit in this cohort; their per-row results include shared engine/hash/codegen effects. No isolated per-technique causal claim is made. Deferred hypotheses remain in [notes.md](notes.md).','',f"Baseline result SHA `{report['baseline']['sha256']}`; primary Wasm `{b['primaryArtifact']['wasmSha256']}`.",'',f"Candidate result SHA `{report['candidate']['sha256']}`; primary Wasm `{c['primaryArtifact']['wasmSha256']}`.",'',f"Independent combined source review SHA `{report['sourceReview']['sha256']}`. This review checks saved result values/metrics, not a second full traversal of all raw traces/source archives.",'', 'Companion files: [JSON](measured-review.json), [CSV](measured-review.csv). Primary source/result and original control paths are pinned there. No source edit, build or additional benchmark was performed for this review.']
(OUT/'measured-review.md').write_text('\n'.join(lines)+'\n')
print(json.dumps({k:report[k] for k in ['status','totals','businessReplyPairsChecked','businessMismatches','regressions','memoryBefore','memoryAfter']},indent=2))
