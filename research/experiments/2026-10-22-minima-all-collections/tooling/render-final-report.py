#!/usr/bin/env python3
"""Render only dated Minima reports from frozen comparison/operator evidence."""
import argparse,csv,hashlib,json,os
from collections import Counter,defaultdict
from decimal import Decimal,localcontext
from fractions import Fraction
from pathlib import Path

ROOT=Path(__file__).resolve().parents[4]
STUDY=ROOT/'research/experiments/2026-10-22-minima-all-collections'
REPORT=ROOT/'research/benchmarks/minima/optimization-2026-10-22'
FAMILIES=['FixedVec','SlotArena','BitmapSet','FrozenHashMap','FrozenSortedMap','FrozenHashSet','FrozenPrefixSums','BlockedBloomFilter','MinimaHll','CountMinSketch','BlockedCountingBloom','CuckooFilter','FrozenBinaryFuse','FrozenRibbon','RatelessIBLT','MementoFilter','SetSketch','BreadcrumbFilter','QSketch','OmniSketch','DDSketch','ExaLogLog','FrozenZor','AerisFilter','ExternalGraphSketch','FrozenPhobic']
PAPER_FAMILIES=FAMILIES[13:]
LAYERS={
 'FixedVec':'Slice/grouped access + shared engine','SlotArena':'Grouped access + shared engine','BitmapSet':'Access/write paths + shared engine',
 'FrozenHashMap':'Builder/access paths + shared engine/hash','FrozenSortedMap':'Builder spans + shared engine','FrozenHashSet':'Builder/access paths + shared engine/hash',
 'FrozenPrefixSums':'New grouped API + shared engine','BlockedBloomFilter':'Grouped construction + shared engine/hash','MinimaHll':'Fresh/partial spans + shared engine/hash',
 'CountMinSketch':'Early-zero/sparse paths + shared engine/hash','BlockedCountingBloom':'Packed staging + shared engine/hash','CuckooFilter':'Bounded search implementation + shared engine/hash','FrozenBinaryFuse':'Construction prefix + shared engine/hash',
 'FrozenRibbon':'Prepared multi-seed hash + shared engine','RatelessIBLT':'Sibling access/append + shared engine/hash','MementoFilter':'Shared engine/hash; first-pass range paths','SetSketch':'Shared engine/hash; first-pass estimator paths','BreadcrumbFilter':'Shared engine/hash; source unchanged','QSketch':'Shared engine/hash; first-pass estimator paths','OmniSketch':'Prepared hashes/access + shared engine','DDSketch':'Shared quantile scan + shared engine','ExaLogLog':'Grouped observations/spans + shared engine/hash','FrozenZor':'Shared engine/hash','AerisFilter':'Shared engine/hash; first-pass range paths','ExternalGraphSketch':'Paired XOR/access + prepared hash/engine','FrozenPhobic':'Prepared multi-seed hash + shared engine'}
REPRESENTATIVES={
 'FixedVec':'fixed-vec-distant-32-scalar','SlotArena':'slot-arena-distant-32-scalar','BitmapSet':'bitmap-distant-32-scalar',
 'FrozenHashMap':'frozen-hash-distant-32-scalar','FrozenSortedMap':'frozen-sorted-distant-32-scalar','FrozenHashSet':'frozen-hash-set-distant-32-scalar',
 'FrozenPrefixSums':'prefix-sums-distant-32-scalar','BlockedBloomFilter':'bloom-99miss-100-scalar','MinimaHll':'hll-p12-estimate',
 'CountMinSketch':'count-min-100-50miss-scalar-only','BlockedCountingBloom':'counting-100-50miss-scalar-only','CuckooFilter':'cuckoo-100-50miss-scalar-only','FrozenBinaryFuse':'binary-fuse-100-50miss-scalar-only',
 'FrozenRibbon':'ribbon-query-32','RatelessIBLT':'rateless-progress-32','MementoFilter':'memento-point-32','SetSketch':'set-sketch-estimate','BreadcrumbFilter':'breadcrumb-point-32','QSketch':'qsketch-estimate','OmniSketch':'omni-sketch-conjunction-32','DDSketch':'ddsketch-query-32','ExaLogLog':'exaloglog-estimate','FrozenZor':'zor-query-32','AerisFilter':'aeris-range-32','ExternalGraphSketch':'graph-cutset-cut-32','FrozenPhobic':'phobic-query-32'}
COVERAGE={
 'FixedVec':'Scalar/grouped get, set and scans; measured slice append/set build+verify+drop. Pop/truncate and all widths are not IC timed.',
 'SlotArena':'Scalar get/set and grouped get; generation/reuse checks and native faults. Allocation/removal correctness setup is not a mutation cost measurement.',
 'BitmapSet':'Scalar/grouped membership. Insert/remove and allocation boundaries have native/correctness coverage, not primary IC mutation timings.',
 'FrozenHashMap':'Hit/miss lookup and finite measured builders at 128/2048/8192 u64 keys. Reseed/growth geometries and all widths are not exhausted.',
 'FrozenSortedMap':'Hit/miss lookup, scans and finite measured builders. The measured u64 geometries do not exhaust every height/width.',
 'FrozenHashSet':'Hit/miss membership, exact-set followups and finite measured builders. Build failures/replacements have native/correctness coverage.',
 'FrozenPrefixSums':'Scalar ranges and sorted shared prefix endpoints including preparation. Prefix construction and all overflow paths are not IC timed.',
 'BlockedBloomFilter':'Scalar/grouped probes with/without exact followups, miss mixes and memory budgets; measured construction across chunk boundary.',
 'MinimaHll':'P12/P14/P16 scalar/batch new/duplicate observations and estimates; P8/P12 fresh merge construction. All precisions/merge states are not exhausted.',
 'CountMinSketch':'Frequency queries, weighted scalar/default/sparse/dense adds, dense merge, sparse build+merge. Overflow/atomicity has separate native/fault coverage.',
 'BlockedCountingBloom':'Scalar/batch membership and exact-authorized insert/remove at 1/32 keys; overflow/underflow preflight has native/fault coverage.',
 'CuckooFilter':'Membership, exact-authorized insert/remove, measured high occupancy/Full construction and verification. Bounded search remains max64.',
 'FrozenBinaryFuse':'Scalar/grouped membership. Build/replace setup and native/fault correctness are covered; their build cost is not IC timed here.',
 'FrozenRibbon':'Retrieval at 1/8/32 keys; construction/replacement not primary timed. Retrieval does not establish membership.',
 'RatelessIBLT':'Encoder/decoder retained progress at two budgets, interrupted progress/KEEP and exact recovered differences. Count is a budget, not fixed operations.',
 'MementoFilter':'Point and bounded range queries; exact-authorized mutation and limits have separate correctness coverage.',
 'SetSketch':'Estimate, duplicate updates and joint estimate for the fixed configured registers; other merge/build geometries are not timed.',
 'BreadcrumbFilter':'Point membership and fingerprint counts; not original-key enumeration or exhaustive mutation costs.',
 'QSketch':'Estimate and duplicate observations with immutable weights; configured register/weight model only.',
 'OmniSketch':'Equality conjunctions at 1/8/32 predicates; append/merge construction is outside primary timing.',
 'DDSketch':'Scalar and batched quantiles including caller sorting/output restoration; fixed positive range and exact zero, no collapsing bins.',
 'ExaLogLog':'Estimate and grouped duplicate observations including preparation; configured dense variant only.',
 'FrozenZor':'Membership at 1/32 keys with mandatory exceptional-key path. Construction/replacement costs are outside primary timing.',
 'AerisFilter':'Point and bounded range queries with exact-authorized adaptation checked separately; queries do not adapt.',
 'ExternalGraphSketch':'Cut sampling at 1/8/32 requests, with vertex-prefix preparation charged; buffered progress/flush has lifecycle coverage.',
 'FrozenPhobic':'Index queries at 1/32 keys; an index does not establish membership. Builder cost is outside primary timing.'}

def load(p):
 p=Path(p);assert p.name!='game_of_compute_and_memory.md';return json.loads(p.read_text())
def pin(p):
 p=Path(p);data=p.read_bytes();return {'path':str(p.relative_to(ROOT)),'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()}
def rel(p):return os.path.relpath(p,REPORT.parent)
def number(f):
 f=Fraction(f)
 with localcontext() as c:c.prec=50;s=format(Decimal(f.numerator)/Decimal(f.denominator),'f')
 return s.rstrip('0').rstrip('.') if '.' in s else s
def format_number(s):return f'{Decimal(str(s)):,.3f}'.rstrip('0').rstrip('.')
def metric(before,after):
 x,y=Fraction(before),Fraction(after);return {'before':number(x),'after':number(y),'delta':number(y-x),'percent':number((y-x)*100/x) if x else None}
def core_rows(a):
 rows=[]
 for lane in a['lanes']:
  assert lane['status']=='PASS' and not lane['missingBefore'] and not lane['missingAfter']
  for row in lane['rows']:
   m={}
   for key,value in row['metrics'].items():
    if value['before'] is not None:m[key]=metric(Fraction(int(value['before']['total']),value['before']['samples']),Fraction(int(value['after']['total']),value['after']['samples']))
   rows.append({'lane':lane['adapter'],'family':row['family'],'label':row['label'],'count':row['work'].get('count',0),'samples':32,'metrics':m,'match':row['match'],'sourceLane':lane['name']})
 return rows

def main():
 ap=argparse.ArgumentParser();ap.add_argument('--core',required=True);ap.add_argument('--checkpoint-core',required=True);ap.add_argument('--core-csv',required=True);ap.add_argument('--checkpoint-csv',required=True);args=ap.parse_args()
 cp,ddp=Path(args.core).resolve(),Path(args.checkpoint_core).resolve();core,dd=load(cp),load(ddp);assert core['status']==dd['status']=='PASS'
 pp=STUDY/'main-papers/comparison.json';paper=load(pp);assert paper['status']=='PASS';original=next(c for c in paper['comparisons'] if c['label']=='canonical-original-paper-ic-v3');checkpoint=next(c for c in paper['comparisons'] if c['label']=='dd-firstbatch-full-paper')
 op=STUDY/'main-operations/comparison.json';ops=load(op);assert ops['status']['primaryTimings']=='PASS' and ops['status']['qualifiedProfiles']==6
 rows=core_rows(core);ddrows=core_rows(dd)
 for item in original['rows']:
  m={}
  for key,out in [('completeInstructions','instructions'),('bodyCounter0','bodyCounter0'),('heapPageInstructions','heapPageFees'),('accessedHeapRegions','accessedHeapRegions'),('dirtyHeapRegions','dirtyHeapRegions')]:
   v=item['metrics'][key];m[out]=metric(Fraction(int(v['beforeMean']['numerator']),int(v['beforeMean']['denominator'])),Fraction(int(v['afterMean']['numerator']),int(v['afterMean']['denominator'])))
  rows.append({'lane':'paper','family':PAPER_FAMILIES[item['kind']],'label':item['label'],'count':item['count'],'samples':32,'metrics':m,'match':'qualified-original-paper-same-inputs-and-public-results','sourceLane':original['label']})
 opsrows=[]
 for item in ops['rows']:
  family=('SlotArena' if item['kind']==1 else 'FrozenPrefixSums') if item['method']=='lookup' else {0:'FixedVec',1:'FixedVec',2:'BlockedBloomFilter',3:'MinimaHll',4:'MinimaHll',5:'CountMinSketch',6:'CuckooFilter',7:'FrozenHashMap',8:'FrozenHashSet',9:'FrozenSortedMap'}[item['kind']]
  r={'lane':'operations','family':family,'label':item['label'],'count':item['count'],'samples':32,'metrics':{k:metric(v['control'],v['current']) for k,v in item['metrics'].items()},'temporaryBlocks':item['temporary_blocks'],'match':'equivalent-scalar-old-fixture-or-existing-api-work'};rows.append(r);opsrows.append(r)
 assert len(rows)==378 and len(opsrows)==37
 checkpointrows=ddrows[:]
 for item in checkpoint['rows']:
  m={}
  for key,out in [('completeInstructions','instructions'),('bodyCounter0','bodyCounter0'),('heapPageInstructions','heapPageFees'),('accessedHeapRegions','accessedHeapRegions'),('dirtyHeapRegions','dirtyHeapRegions')]:
   v=item['metrics'][key];m[out]=metric(Fraction(int(v['beforeMean']['numerator']),int(v['beforeMean']['denominator'])),Fraction(int(v['afterMean']['numerator']),int(v['afterMean']['denominator'])))
  checkpointrows.append({'lane':'paper','family':PAPER_FAMILIES[item['kind']],'label':item['label'],'count':item['count'],'samples':32,'metrics':m,'sourceLane':checkpoint['label']})
 grouped=defaultdict(list)
 for r in rows:
  if r['family'] in FAMILIES:grouped[r['family']].append(r)
 assert set(grouped)==set(FAMILIES)
 families=[]
 for name in FAMILIES:
  found=[r for r in grouped[name] if r['label']==REPRESENTATIVES[name]];assert len(found)==1,(name,REPRESENTATIVES[name])
  counts=Counter('lower' if Fraction(r['metrics']['instructions']['delta'])<0 else 'higher' if Fraction(r['metrics']['instructions']['delta'])>0 else 'equal' for r in grouped[name])
  ddfamily=[r for r in checkpointrows if r['family']==name]
  ddfound=[r for r in ddfamily if r['label']==REPRESENTATIVES[name]];assert len(ddfound)==1
  ddcounts=Counter('lower' if Fraction(r['metrics']['instructions']['delta'])<0 else 'higher' if Fraction(r['metrics']['instructions']['delta'])>0 else 'equal' for r in ddfamily)
  families.append({'family':name,'secondPassChangeLayer':LAYERS[name],'checkpointRepresentative':ddfound[0],'checkpointScenarioRows':len(ddfamily),'checkpointInstructions':{k:ddcounts[k] for k in ['lower','equal','higher']},'scenarioRows':len(grouped[name]),'instructions':{k:counts[k] for k in ['lower','equal','higher']},'representative':found[0],'measuredScopeAndLimits':COVERAGE[name]})
 regressions=[r for r in rows if Fraction(r['metrics']['instructions']['delta'])>0];regressions.sort(key=lambda r:Fraction(r['metrics']['instructions']['delta']),reverse=True)
 ddregressions=[r for r in ddrows if Fraction(r['metrics']['instructions']['delta'])>0]
 for r in checkpoint['rows']:
  v=r['metrics']['completeInstructions'];m=metric(Fraction(int(v['beforeMean']['numerator']),int(v['beforeMean']['denominator'])),Fraction(int(v['afterMean']['numerator']),int(v['afterMean']['denominator'])))
  if Fraction(m['delta'])>0:ddregressions.append({'lane':'paper','family':PAPER_FAMILIES[r['kind']],'label':r['label'],'count':r['count'],'metrics':{'instructions':m}})
 ddregressions.sort(key=lambda r:Fraction(r['metrics']['instructions']['delta']),reverse=True)
 manifest_paths=[ROOT/'playground/minima-all-20261022/results/main'/d/(stem+'.manifest.json') for d,stem in [('core','minima-bench-canister'),('core-reject','minima-bench-canister'),('papers','minima-papers-canister'),('papers-io','minima-papers-canister'),('papers-reject','minima-papers-canister')]]
 artifacts=[]
 for path in manifest_paths:
  a=load(path);assert a['sourceUnchangedDuringBuild'];b=a['canonicalBuild'];artifacts.append({'variant':path.parent.name,'manifest':pin(path),'recordedGitHead':a['commit'],'wasmSha256':a['wasmSha256'],'features':a['features'],'compiler':a['compiler'],'canonicalBuild':b})
 paper_totals={'scope':'Fixed 32 paper scenarios times 32 calls each; matrix sums, not application frequencies or throughput','original':sum(int(r['metrics']['completeInstructions']['before']) for r in original['rows']),'checkpoint':sum(int(r['metrics']['completeInstructions']['before']) for r in checkpoint['rows']),'main':sum(int(r['metrics']['completeInstructions']['after']) for r in original['rows'])}
 assert paper_totals['original']==6028095398 and paper_totals['checkpoint']==1559264311 and paper_totals['main']==1436280997
 paper_totals['originalPercent']=metric(paper_totals['original'],paper_totals['main'])['percent'];paper_totals['checkpointPercent']=metric(paper_totals['checkpoint'],paper_totals['main'])['percent']
 coreprofiles=load(STUDY/'main-to-matched-control/profiles-vs-matched-control.json');corecapacity=load(STUDY/'main-to-matched-control/capacity-vs-matched-control.json');assert coreprofiles['status']=='PASS' and len(coreprofiles['profiles'])==26
 pscope=load(STUDY/'main-papers/profile-scope.json');native=load(STUDY/'main-qualification/source-native-equivalence.json');rrt=load(STUDY/'main-qualification/rrt-exact-reuse.json');assert native['status']==rrt['status']=='PASS';assert len(pscope['profiles'])==13
 inputs=[STUDY/'main-to-matched-control/profiles-vs-matched-control.json',STUDY/'main-to-matched-control/profiles-vs-matched-control.csv',STUDY/'main-to-matched-control/capacity-vs-matched-control.json',STUDY/'final-core-evidence/index.json',STUDY/'main-qualification/repository-checks.json',cp,ddp,Path(args.core_csv).resolve(),Path(args.checkpoint_csv).resolve(),pp,STUDY/'main-papers/functions.csv',STUDY/'main-papers/operator-receipt.json',STUDY/'main-papers/profile-scope.json',op,STUDY/'main-operations/functions.csv',STUDY/'main-operations/operator-receipt.json',STUDY/'main-qualification/source-native-equivalence.json',STUDY/'main-qualification/rrt-exact-reuse.json']
 result={'format':'minima-all-collections-optimization-v1','date':'2026-10-22','status':'ACTUAL_MAIN_MATCHED_GATES_PASS','scope':'26 collection families with explicitly bounded function/geometry coverage; no global mixed-scenario instruction aggregate or application-throughput claim. Rateless encoder/decoder count together; frozen Map/Set separately.','sourceIdentity':native,'artifacts':artifacts,'inputs':[pin(p) for p in inputs],'families':families,'rows':rows,'checkpointRows':checkpointrows,'primaryRegressions':regressions,'checkpointRegressions':ddregressions,'paperControls':[{'label':v['label'],'artifact':v['controlArtifact']} for v in paper['comparisons']],'coreSketchDiagnosticProfiles':coreprofiles,'coreSketchCapacityInspections':corecapacity,'paperFixedMatrix':paper_totals,'paperProviderDiagnostics':original['providerDiagnostics'],'paperProfileScope':pscope,'supplementaryProfileComparisons':ops['profiles'],'supplementaryProfileCoverage':ops['profileCoverage'],'capacityEvidence':{'coreAndSketch':[{'lane':l['name'],'before':l['before']['memory'],'after':l['after']['memory']} for l in core['lanes']],'operationsBefore':ops['beforeInspections'],'operationsAfterMain':ops['finalMainAfterInspection']},'rrtReuse':rrt,'limitations':['Representative rows are examples; full function CSVs retain every compared case. Count is work or a documented budget, not comparable throughput across structures.','Primary paper denominator is canonical-original-paper-ic-v3, historical manifest Git eadeea6b; original-9ede-baseline-v4-matched-micro reuses its exact normal Wasm and is separately labelled.','IC profile stable event charges/counts do not expose original per-event stable API names or read/write lengths. Paper provider IO is a separate instrumented build and excludes allocator/growth/init; it is not exhaustive IC API/page accounting.','Only six supplementary profiles are qualified by strict stack/detail guards. Historical P12/CMS/FrozenMap observer-limit captures remain preserved. Paper Exa physical stacks are partial while full ledgers reconcile; other primary batch rows are not individually stack-profiled.','All builders not explicitly named as build+verify+drop remain setup or native correctness coverage. No blanket all-API/all-geometry or universal precision/accuracy claim.','Tracked evidence is a compact metrics/replies/ledgers/pins/patches/bounded-profile capsule, not complete raw replay. Full raw/debug/source/origin bundles remain gitignored locally with hashes; full re-symbolization needs those exact inputs.','Actual Main artifacts record Git HEAD dd497158 while selected code was staged. Exact source manifests and source-native-equivalence proof identify the built inputs, not the HEAD alone.']}
 REPORT.with_suffix('.json').write_text(json.dumps(result,indent=2)+'\n')
 md=['# Minima optimization — 22 October 2026','',
 'Matched actual-canister results now cover **all 26 collection families**. This report uses the final Main artifacts, the matched old control, and a separate checkpoint comparison. It does not turn mixed populations or scenario counts into application throughput. Every named scenario retains complete endpoint instructions, separate body/page metrics and exact work/results.','',
 f"[Exact generated data]({REPORT.name}.json), [core/sketch functions]({rel(args.core_csv)}), [checkpoint comparison]({rel(args.checkpoint_csv)}), [all labelled paper controls]({rel(STUDY/'main-papers/functions.csv')}), and [supplementary operations]({rel(STUDY/'main-operations/functions.csv')}) preserve every row. The [experiment]({rel(STUDY/'README.md')}) retains selection and rejected cohorts. The final source combines the first pass with this pass; comparison with the original is not a measurement of this pass alone.",'',
 '## Per-family coverage and representative complete costs','',
 'Core/sketch populations are 100,000; the paper population is 2,048. Each row uses 32 fresh calls after warmup. The representative rule uses distant scalar batches for fixed indexes, 100-key 50%-miss filter-only checks, or the named estimate/query/progress case. Bloom’s representative includes exact-set followups at 99% misses. Rateless count is a progress budget. Lower/equal/higher counts cover all measured family scenarios across the linked lanes, including supplementary cases; they are not an API inventory.','',
 '| Family | Second-pass change layer | Representative row | Old mean | Main mean | Change | Measured lower/equal/higher |','| --- | --- | --- | ---: | ---: | ---: | ---: |']
 for f in families:
  r=f['representative'];m=r['metrics']['instructions'];c=f['instructions'];md.append(f"| {f['family']} | {f['secondPassChangeLayer']} | {r['label']} | {format_number(m['before'])} | {format_number(m['after'])} | {Decimal(m['percent']):+.4f}% | {c['lower']}/{c['equal']}/{c['higher']} |")
 md+=['','The change layer describes implementation work in this pass, not a causal decomposition of the representative row. Shared engine/hash labels do not imply a bespoke algorithm rewrite; original-to-Main also includes the first accepted pass. Displayed means round to 0.001 instruction; the JSON/CSVs retain exact rational statistics.','',
 'The same representatives against checkpoint `dd497158` follow. Their lower/equal/higher counts cover existing functions only; the 37 supplementary cases use the separate old scalar/equivalent-work control.','',
 '| Family | Checkpoint mean | Main mean | Change vs checkpoint | Existing lower/equal/higher |','| --- | ---: | ---: | ---: | ---: |']
 for f in families:
  m=f['checkpointRepresentative']['metrics']['instructions'];c=f['checkpointInstructions'];md.append(f"| {f['family']} | {format_number(m['before'])} | {format_number(m['after'])} | {Decimal(m['percent']):+.4f}% | {c['lower']}/{c['equal']}/{c['higher']} |")
 md+=['',f"The fixed 32-scenario paper-matrix instruction sum is **{paper_totals['original']:,} → {paper_totals['main']:,} ({Decimal(paper_totals['originalPercent']):.4f}%)**; checkpoint is **{paper_totals['checkpoint']:,} → {paper_totals['main']:,} ({Decimal(paper_totals['checkpointPercent']):.4f}%)**. Each sum weights the recorded case series equally and is dominated by particular cases such as Aeris range. It is a matrix sum, not a workload frequency model, a combined 26-family aggregate or application throughput.",
 '','Frozen Map/Set/Sorted construction is timed separately below. Other static builders, prefix construction, bitmap mutation and APIs not listed in each family’s JSON coverage remain setup/native correctness work. The 26-family table does not claim every API, key width, tree height, precision or error regime is timed.','',
 '## Supplementary APIs, construction and slow paths','',
 'The same bounded guest API/data/count/result oracle is used on both sides. Missing old slice/grouped APIs use explicit scalar loops only in the old benchmark fixture. Caller preparation, sorting, allocation, verification and Drop are charged inside the temporary exercise endpoint. Every temporary owner retires before return; the live layout is checked after every row. Frozen builders use the same unique rotated unsorted runs. Cuckoo attempts every key, checks unchanged length on Full, and verifies positive membership for every admitted key. Native/fault tests separately check payload immutability on rejected insertion.','',
 '| Complete operation | Old mean | Main mean | Change | Heap fee change | Temporary blocks old → Main |','| --- | ---: | ---: | ---: | ---: | ---: |']
 for r in opsrows:
  m=r['metrics']['instructions'];h=r['metrics']['heapPageFees'];b=r['temporaryBlocks'];bs='—' if b['control'] is None else f"{b['control']} → {b['current']}";md.append(f"| {r['label']} | {format_number(m['before'])} | {format_number(m['after'])} | {Decimal(m['percent']):+.2f}% | {format_number(h['delta'])} | {bs} |")
 md+=['','Bloom construction and bounded Cuckoo search are retained. Their earlier A-source evidence includes preparation and an extra 160,000 heap charge for large Bloom input, yet improves complete calls; final Main includes the selected allocator refinements too. These are combined-source comparisons, not isolated causal estimates of individual patches.','',
 'SlotArena grouping is opt-in: repeated/nearby requests benefit, while distant32/128 regress by about 2.24%/6.73% with unchanged heap fees. Sorting and grouping require enough source-page reuse to repay their work. Scalar access remains the appropriate separate API when that reuse is absent. Prefix grouping improves the recorded patterns.','',
 '## Regressions and separate checkpoint denominator','',
 '| Denominator | Lane | Row | Complete delta/call | Change |','| --- | --- | --- | ---: | ---: |']
 for name,items in [('Original matched control',regressions),('Checkpoint dd497158',ddregressions)]:
  for r in items[:12]:
   m=r['metrics']['instructions'];md.append(f"| {name} | {r['lane']} | {r['label']} | {format_number(m['delta'])} | {Decimal(m['percent']):+.6f}% |")
 md+=['','Every existing Minima core/sketch row improves against the original; its 22 regressions are Hylix control lookups (+19/+27/+275 instructions, at most 0.0222%) in Minima’s virtual-provider context. The two supplementary regressions are the opt-in distant Slot batches. The table shows the twelve largest positive instruction deltas per denominator. Every positive delta remains in the JSON/CSVs; none is hidden by an average. DDS scalar is +8 instructions/call versus checkpoint (+0.001067%), while its original-denominator comparison improves. Original and checkpoint controls are not blended. The paper CSV also labels A/B/E and the historical matched-micro control separately; the canonical and micro original cohorts use the same normal Wasm but differ by four total instructions across the fixed paper matrix.','',
 '## APIs, page charges and capacity','',
 f"The [core/sketch comparison]({rel(cp)}) retains its exact diagnostic labels and source/work proofs. The [26 diagnostic ledgers]({rel(STUDY/'main-to-matched-control/profiles-vs-matched-control.json')}), [diagnostic CSV]({rel(STUDY/'main-to-matched-control/profiles-vs-matched-control.csv')}) and [capacity inspections]({rel(STUDY/'main-to-matched-control/capacity-vs-matched-control.json')}) are retained separately. The [paper scope]({rel(STUDY/'main-papers/profile-scope.json')}) separates 13 reconciled instruction/API/page ledgers from physical stack attribution: Exa alone reaches its stack-detail cap. Unmapped source/inline origins remain unavailable. Paper provider read/write counts and bytes come from separate instrumented `io-counts` companions, exclude allocator/growth/init and are not exhaustive IC API/page counts.",'',
 f"The [operation comparison]({rel(op)}) qualifies six strict matched profiles: neighboring Slot/prefix32, Vec append/set32, Bloom32 and HLL P8-32. Each has zero observer delta and equal saved replies. Its explicitly derived combined stable payload bytes use the pinned wasm64 nonempty replacement rule `20 + length`; per-event names/directional lengths are not reconstructed, and no inference is transferred to other operations. Historical P12/CMS/FrozenMap observer failures remain unqualified and preserved.",'',
 'The pinned implementation tracks 64KiB heap/native stable charge regions, with first access and first dirty each costing 80,000 instructions. Direct stable-read eligibility checks untouched 4KiB logical source granules. Tracking starts fresh for each new physical execution; DTS suspension resumes the same trackers, while restart starts a new epoch. It does not remove copy/API or destination-heap work. Grouping/copy savings can add scratch regions; complete endpoint totals, stable charges and heap charges must remain separate.','',
 'Exclusive payload blocks remain 64KiB; small logical payloads still pay whole blocks. Inline metadata holds the first sixteen physical-page/generation pairs and spills beyond that; it is not an ownership limit. Main operation heap capacity remains 16,842,752B; stable capacity grows 4,259,840→4,456,448B for reusable arena capacity while all temporary owners retire. The historical old operation run did not reach its final inspection; no old final-capacity value is invented. Other lane inspections and per-owner block layouts remain in the linked JSON. Capacity is neither live allocation nor host RSS.','',
 '## Exact source, flags and qualification','',
 'Five canonical Main Minima artifacts were rebuilt: core normal/reject, paper normal/IO/reject. They use wasm64, pinned nightly-2026-10-15 (rustc 7df81381/LLVM23.1.3), opt3, thin LTO, one codegen unit, panic abort, SIMD128, 1MiB stack and 16,842,752B initial heap. Full debug/source/origin archives remain local with exact hashes/root remaps per artifact; IO/reject flags are separate. PocketIC is 16.1 with SHA256 `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`, with deterministic slicing and ordinary application limits.','',
 '| Main variant | Features | Installed Wasm SHA256 |','| --- | --- | --- |']
 for a in artifacts:md.append(f"| {a['variant']} | {', '.join(a['features']) or 'normal'} | `{a['wasmSha256']}` |")
 md+=['',
 'Main manifests record HEAD `dd497158` because the selected code was staged during the builds. Exact source/output manifests and the [formal source proof]('+rel(STUDY/'main-qualification/source-native-equivalence.json')+') identify the actual inputs: compiled Rust/Cargo/host code equals selected E `8dd48fb1`; only three package READMEs differ. This is not a claim that HEAD alone identifies the built implementation. The core old control is `3318fc1a` with the original library plus benchmark-only adapters; paper’s canonical original artifact records historical Git `eadeea6b`, not `9ede538d`.','',
 '| Gate | Primary rows/calls | Diagnostic pairs | Lifecycle stages |','| --- | ---: | ---: | ---: |',
 '| Core | 159 / 5,088 | 17 | 5 |','| Sketch | 150 / 4,800 | 9 | 4 |','| Paper | 32 / 1,024 | 13 + 32 IO companions | 9 |','| Supplementary | 37 / 1,184 | 6 complete | separate suites |','',
 'All final Main gates and independent raw/semantic/source audits pass. Core’s no-op accounts for 32 calls without business replies; 5,056 core business replies are retained. Paper’s 91 traces contain 1,083 committed captured executions; its 13 observer deltas are zero. Native evidence is reused by exact source equality: 317 engine/collection/integration/doctest passes, one existing ignore, one independent operation-model fixture and five paper-fixture tests. Native wall time is not IC performance evidence.','',
 f"The [RRT proof]({rel(STUDY/'main-qualification/rrt-exact-reuse.json')}) confirms actual installed **and raw** Main Nyxus/Hylix modules match their qualified controls, with compiler/flags/features/Cargo/Wasm-tool equality. Historical Heavy16 work, latency and capacities are reused unchanged; no fresh Heavy16 execution or collection-matrix throughput claim is made. SDK/Store and ordinary engine implementations remain unchanged; Minima’s provider wrapping does not qualify arbitrary ordinary-carrier workloads.",'',
 'Root/owner/domain/generation/bounds checks, exact encoding/hash/seed semantics, overflow/full preflight and exact-set-authorized deletion remain required. Mutation failures trap and use IC rollback. There is no journal, silent cuckoo eviction, production compatibility adapter or abandoned-format migration. Native/reference/property/fault tests and lifecycle checks supplement the bounded measured operation coverage; they do not create a universal performance claim.','',
 f"[Frozen core/sketch evidence index]({rel(STUDY/'final-core-evidence/index.json')}) and [scoped repository checks]({rel(STUDY/'main-qualification/repository-checks.json')}) retain the final receipts. Modified Minima packages and both fixtures pass scoped formatting; whole-workspace formatting still reports unrelated unchanged packages.",'',
 'Tracked evidence is a compact capsule of before/after metrics, replies, page/API ledgers, pins, patches and selected bounded profiles/lifecycle captures. Complete raw sessions and full raw/debug/source/origin bundles remain gitignored in `playground/minima-all-20261022/`, indexed by manifest/hashes. The compact tracked capsule does not provide portable replay of every raw frame. Full re-symbolization or complete raw replay requires those exact local inputs; independent raw audits were performed on them.','',
 'Generated by `research/experiments/2026-10-22-minima-all-collections/tooling/render-final-report.py` from pinned dated comparison evidence.','']
 REPORT.with_suffix('.md').write_text('\n'.join(md))
 print(json.dumps({'families':len(families),'scenarioRows':len(rows),'primaryRegressions':len(regressions),'checkpointRegressions':len(ddregressions),'report':str(REPORT.with_suffix('.md'))},indent=2))
if __name__=='__main__':main()
