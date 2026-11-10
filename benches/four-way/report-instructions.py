#!/usr/bin/env python3
"""Audit and report direct generated-wrapper instruction observations."""
import argparse,collections,datetime,gzip,hashlib,importlib.util,json,os,pathlib,statistics,re
root=pathlib.Path(__file__).resolve().parents[2]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('input',type=pathlib.Path)
parser.add_argument('baseline',type=pathlib.Path)
parser.add_argument('--report',type=pathlib.Path)
args=parser.parse_args()
p=args.input.resolve();base=args.baseline.resolve()
dated=re.search(r'\d{4}-\d{2}-\d{2}-\d{6}',p.name)
stamp=dated.group(0) if dated else datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%d-%H%M%S')
doc=(args.report or root/'research/archive/benchmarks/reports'/f'bench-{stamp}-whole-instructions.md').resolve()
archive=pathlib.Path(os.path.relpath(p,doc.parent)).as_posix()
accounting=pathlib.Path(os.path.relpath(root/'research/experiments/2026-10-18-memory/2026-10-18-ic-instruction-accounting.md',doc.parent)).as_posix()
protocol=pathlib.Path(os.path.relpath(root/'research/experiments/2026-10-18-whole-instructions/protocol.md',doc.parent)).as_posix()
assert not doc.exists(), 'Refusing to overwrite a dated report'
def read_raw(q):return (q/'results.json').read_bytes() if (q/'results.json').exists() else gzip.decompress((q/'results.json.gz').read_bytes())
def load(q):return json.loads(q.read_text())
def sha(b):return hashlib.sha256(b).hexdigest()
raw=read_raw(p);r=json.loads(raw);old=json.loads(read_raw(base));assert r['status']=='passed' and r['instruction_observer']
sources=load(p/'source-before.json');assert sources==load(p/'source-after-build.json')==load(p/'source-after-run.json')
# Historical campaigns must be audited using their frozen source revision.
differences=[k for k,v in sources.items() if not (root/k).is_file() or sha((root/k).read_bytes())!=v]
assert not differences, f'Source changed: {differences}; audit historical results at their frozen revision'
artifacts=load(p/'artifacts.json');actual=0
rsx_targets={meta['target'].removesuffix('-unknown-unknown') for name,meta in artifacts.items() if name.startswith('rsx-')};assert rsx_targets=={'wasm64'}
rsx_target='wasm64'
for name,meta in artifacts.items():
 receipt=load(p/'inputs'/f'{name}.instructions.json');assert receipt['input_sha256']==meta['original_sha256'] and receipt['output_sha256']==meta['instrumented_sha256']
 assert receipt['memory64']==meta['target'].startswith('wasm64')
 assert receipt['original_function_bodies_unchanged'] and receipt['import_data_memory_table_custom_sections_unchanged']
 f=p/'inputs'/f'{name}.wasm'
 if f.exists():assert sha(f.read_bytes())==meta['instrumented_sha256'];actual+=1
oldc={(c['control'],c['size']):c for c in old['cohorts']}
counts=collections.Counter();intervals=0
for c in r['cohorts']:
 previous=oldc[c['control'],c['size']]
 assert c['population']['steps']==previous['population']['steps'];counts['population_calls']+=len(c['population']['steps'])
 pending=[(c['population']['whole_instructions'],len(c['population']['steps']))]
 assert c['empty_memory']==previous['empty_memory'] and c['populated_memory']==previous['populated_memory']
 for a,b in zip(c['samples'],previous['samples'],strict=True):
  assert (a['case'],a['trial'],a['keys'],a['sample'])==(b['case'],b['trial'],b['keys'],b['sample']);counts['isolated_calls']+=1
  pending.append((a['whole_instructions'],1));assert a['whole_instructions']['measure_total']>=a['sample']['body']
 for a,b in zip(c['consecutive_samples'],previous['consecutive_samples'],strict=True):
  assert (a['case'],a['trial'])==(b['case'],b['trial']);assert a['memory_before']==a['memory_after']
  pending.append((a['whole_instructions'],32))
  for x,y in zip(a['calls'],b['calls'],strict=True):
   assert (x['key'],x['sample'])==(y['key'],y['sample']);counts['consecutive_calls']+=1
  assert a['whole_instructions']['measure_total']>=sum(x['sample']['body'] for x in a['calls'])
 for observer,n in pending:
  a=observer['before'];b=observer['after'];intervals+=1
  assert b[1]-a[1]==observer['measure_calls']==n and b[4]-a[4]==observer['noop_calls']==1
  assert b[0]-a[0]==observer['measure_total']>0 and b[2]==observer['measure_last']>0
  assert b[3]-a[3]==b[5]==observer['noop_total']>0
  if n==1:assert b[0]-a[0]==b[2]
 for bucket in ['samples','consecutive_samples']:
  for case in {s['case'] for s in c[bucket]}:
   group=[s['whole_instructions'] for s in c[bucket] if s['case']==case]
   assert len(group)==r['trials'] and len({(x['measure_total'],x['noop_total']) for x in group})==1
controls=['rsx-retained','rsx-stable','rsx-heap','upstream-stable','upstream-heap'];labels=['RSX retained','RSX stable','RSX heap','Upstream stable','Upstream heap']
cohorts={(c['control'],c['size']):c for c in r['cohorts']}
spec=importlib.util.spec_from_file_location('representative_report',root/'benches/four-way/representative-report.py')
representative=importlib.util.module_from_spec(spec);spec.loader.exec_module(representative)
representative_text,representative_summary,representative_audit=representative.audit_and_report(cohorts,controls,labels)
receipt={'status':'passed','source_inputs':len(sources),'recorded_source_before_build_run_equal':True,'current_compiled_inputs_exact':True,'instrumented_artifacts':len(artifacts),'actual_artifacts_rehashed':actual,'counts':dict(counts),'observer_intervals_checked':intervals,'all_original_body_hot_warmup_outcome_records_identical':sum(counts.values()),'all_point_and_sequence_totals_repeat_exactly':True,'representative_traces':representative_audit,'raw_sha256':sha(raw),'original_raw_sha256':sha(read_raw(base)),'query_growth_discarded':True,'no_sdk_changes':True}
(p/'audit.json').write_text(json.dumps(receipt,indent=2)+'\n');(p/'results.json.gz').write_bytes(gzip.compress(raw,compresslevel=9,mtime=0))
def get(c,case,bucket='samples',field='measure_total'):
 return statistics.mean(s['whole_instructions'][field] for s in c[bucket] if s['case']==case)
def fmt(v):return f'{v:,.0f}' if v==int(v) else f'{v:,.2f}'
def table(rows):
 return '| Operation | '+' | '.join(labels)+' |\n|---|'+'---:|'*5+'\n'+''.join('| '+name+' | '+' | '.join(fmt(v) for v in values)+' |\n' for name,values in rows)
n=max(r['sizes']);cs=[cohorts[k,n] for k in controls]
ops=[('Lowest-key lookup','get-first'),('Middle key lookup','get-middle'),('Last key lookup','get-last'),('Missing key lookup','get-miss'),('Insert one new key','insert-one'),('Replace one existing value','replace-one'),('Insert 128 new keys, total','insert-128'),('1,024 admitted reads, total','get-1024'),('32 same-key admitted reads, total','same-key-get-32'),('32 same-key ordinary reads, total','same-key-point-get-32'),('32 near-key ordinary reads, total','near-keys-point-get-32'),('32 far-key ordinary reads, total','far-keys-point-get-32'),('One warmup + one same-key read, total','warm-same-key-1'),('32 warmup + 32 same-key reads, total','warm-same-key-32'),('32 warmup + 32 far-key reads, total','warm-far-keys-32'),('1,024 warmup + 16,384 reads, total','warm-get-16384'),(f'Scan all {n:,} entries, total','scan')]
rows=[(label,[get(c,case) for c in cs]) for label,case in ops]
seq=[(label,[get(c,case,'consecutive_samples')/32 for c in cs]) for label,case in [('32 same-key calls, mean per call','same-key-32'),('32 near-key calls, mean per call','near-keys-32'),('32 far-key calls, mean per call','far-keys-32'),('32 spread-key calls, mean per call','spread-keys-32')]]
noop=[(f'{size:,} entries',[get(cohorts[k,size],'get-middle',field='noop_total') for k in controls]) for size in r['sizes']]
small=[(f'{size:,}: middle lookup',[get(cohorts[k,size],'get-middle') for k in controls]) for size in r['sizes'] if size!=n]
lookup_loops=[(label,[get(c,case)/32 for c in cs]) for label,case in [('Same-key loop, per lookup','same-key-point-get-32'),('Near-key loop, per lookup','near-keys-point-get-32'),('Far-key loop, per lookup','far-keys-point-get-32')]]
population=[(f'{size:,} inserts, total',[cohorts[k,size]['population']['whole_instructions']['measure_total'] for k in controls]) for size in r['sizes']]
trial_note=(f"All {r['trials']} restored trials produced identical totals." if r['trials']>1 else "One restored trial was run; repeatability was not measured.")
text=f'''# Whole-wrapper instruction comparison — {stamp[:10]}

These are direct IC `performance_counter(0)` readings after the **actual generated
update wrapper returns**: decoding, application work, response encoding, reply and
executor cleanup are included. The appended observer adds a small call/counter
cost and the IC may precharge its small bookkeeping block. These are metered
wrapper-through-return counts, not cycle conversions or subtracted noop estimates.
[Scheduler-only round overhead]({accounting})
is outside this canister counter.

All maps were populated in earlier committed calls. The five controls use the
same `Request {{ kind, operation, keys, repeat }}` endpoint. This is not a generic
scalar `get(u64)` cost or a comparison of collection algorithms alone. RSX is
{rsx_target}; upstream is wasm32. Unlike cycle prices, instruction-budget counts are
reported directly in the IC meter's units.

'''+representative_text+f'''
## {n:,} entries: individual point and batch diagnostics

Every cell is the **generated-endpoint instruction total**. Multi-read,
scan and insert-128 rows are totals; warmup reads inside a method are included.
{trial_note}

'''+table(rows)+'''
## Consecutive updates

Each trace consists of 32 actual updates, one lookup per update. Values are the
mean of all 32 wrapper counts, over the configured trial count. There are no intervening
queries, warmups, status calls or snapshot operations within a trace.

'''+table(seq)+'''
## Thirty-two ordinary reads inside one update

These divide the complete update by its 32 lookups; they include request and
reply work once. This is batching/amortization, not the cost of 32 separate calls.

'''+table(lookup_loops)+'''
## Noop after committed population

A noop still executes its normal SDK endpoint wrapper. The observed noop before
the middle-key measurement is shown separately and is never subtracted. Any
population-dependent wrapper cost requires separate profiling; it is not
attributed to the map lookup here.

'''+table(noop)+'''
## Smaller maps and population

'''+table(small)+'''
Population totals cover the earlier committed insertion updates, excluding their
separate preparatory noop. Population occurs once per control/size, followed by
the configured restored measurement trials.

'''+table(population)+f'''
## Qualification and reproduction

All **{sum(counts.values()):,}** original body/hot/warmup/outcome records are identical
to the uninstrumented run: {counts['population_calls']:,} population chunks,
{counts['isolated_calls']:,} isolated updates and {counts['consecutive_calls']:,}
consecutive updates. Instrumentation preserved every original function body,
import, data segment, memory/table layout and custom metadata. The query used to
read totals grows a temporary page; actual IC checks confirm that growth is
 discarded. Totals are queried only before the preparatory noop and after the
complete measured interval, with exact measure/noop call-count deltas.

The [compressed raw results]({archive}/results.json.gz),
[audit]({archive}/audit.json), [artifact identities]({archive}/artifacts.json)
and [protocol]({protocol})
retain the evidence. All {len(sources)} source inputs matched before/build/after
execution. No SDK implementation changed. This probe measures ordinary calls;
it does not repeat the separate upgrade suite.

```sh
FOUR_WAY_ORIGINALS=/absolute/path/to/qualified/four-way/archive \\
  bash benches/four-way/instructions.sh
```
'''
doc.parent.mkdir(parents=True,exist_ok=True)
doc.write_text(text.replace('\n discarded.','\ndiscarded.'))
(p/'summary.json').write_text(json.dumps({'controls':controls,'size':n,'representative_traces':representative_summary,'complete_update_rows':rows,'consecutive_per_call_rows':seq,'ordinary_loop_per_lookup_rows':lookup_loops,'noop_by_population':noop,'population_total_rows':population},indent=2)+'\n')
print(doc);print(json.dumps(receipt,indent=2))
