#!/usr/bin/env python3
"""Summarize same-trace core Candid intervals; never infer codecs from a residual."""
import gzip, hashlib, json, pathlib, sys
archive=pathlib.Path(sys.argv[1]); historical=pathlib.Path(sys.argv[2])
def raw_results(path):
 plain=path/'results.json'
 return plain.read_bytes() if plain.exists() else gzip.decompress((path/'results.json.gz').read_bytes())
raw=raw_results(archive)
r=json.loads(raw); old=json.loads(raw_results(historical))
assert r['status']=='passed' and r['size']==100000 and r['trials']==1
oldc={c['control']:c for c in old['cohorts'] if c['size']==100000}
rows=[]
for c in r['cohorts']:
 assert c['plain_whole_phase_outcome_and_memory_identity'] is True
 modes={m['mode']:m for m in c['modes']};assert set(modes)=={'plain','whole','phases'}
 for m in modes.values():
  assert m['population_counts']==[100000,100000,10000] and m['population']['all_populated_records_verified']
  assert len(m['samples'])==3
 for plain,whole,phase in zip(*(modes[m]['samples'] for m in ['plain','whole','phases'])):
  for field in ['case','operations','actions','outcomes','inspection_before','inspection_after','memory_before','memory_after']:
   assert plain[field]==whole[field]==phase[field],(c['control'],field)
  assert phase['operations']==32
  p=phase['phases'];assert set(p)=={'whole','input','decode','encode','reply'}
  for i,name in enumerate(['whole','input','decode','encode','reply']):
   assert p[name]['calls']==32==phase['observer_after'][3*i+1]-phase['observer_before'][3*i+1]
   assert p[name]['instructions']==phase['observer_after'][3*i]-phase['observer_before'][3*i]
   assert p[name]['mean_per_call']==p[name]['instructions']/32
  assert sum(p[x]['instructions'] for x in ['input','decode','encode','reply'])<=p['whole']['instructions']
  baseline=whole['whole_instructions'];total=p['whole']['instructions'];core=p['decode']['instructions']+p['encode']['instructions']
  prior=[s for s in oldc[c['control']]['samples'] if s['case']==whole['case']]
  assert len(prior)==3
  for before in prior:
   for field in ['actions','outcomes','inspection_before','inspection_after','memory_before','memory_after']:
    assert before[field]==whole[field],('historical mismatch',field)
  rows.append({'control':c['control'],'operation':phase['case'],'calls':32,'baseline_whole_per_call':baseline/32,'phase_whole_per_call':total/32,'phase_probe_delta_per_call':(total-baseline)/32,'decode_per_call':p['decode']['instructions']/32,'encode_per_call':p['encode']['instructions']/32,'core_candid_per_call':core/32,'core_candid_percent':100*core/total,'input_per_call':p['input']['instructions']/32,'reply_per_call':p['reply']['instructions']/32,'other_unclassified_per_call':(total-sum(p[x]['instructions'] for x in ['input','decode','encode','reply']))/32,'baseline_matches_all_three_old_whole_totals':all(s['whole_instructions']==baseline for s in prior),'plain_cycles':plain['total_cycles'],'whole_cycles':whole['total_cycles'],'phase_cycles':phase['total_cycles']})
assert len(rows)==12
summary={'status':'passed','rows':rows,'controls':4,'population_records_per_canister':210000,'updates_per_mode':384,'measured_updates_total':1152,'original_sdk_fixture_revision':r['original_sdk_fixture_revision'],'percent_denominator':'sum of phase-instrumented whole endpoint instructions for the same32 calls','client_work':'not included'}
(archive/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
lines=['# Core Candid costs on the archived wasm32 application fixtures','',
 'This measures the exact archived application Wasms behind the earlier table. It does not restore wasm32 support to the current SDK. Every canister first receives 100,000 accounts, 100,000 stock rows and 10,000 receipts in committed updates. Each row averages 32 distinct requests, using the original seeded traces and one untimed no-op before each sequence. There are no diagnostic calls inside those sequences. Client encoding and decoding are outside all canister counters.','',
 'Core Candid covers deserializer/serializer construction through the successful internal destructor. It excludes caller-side configuration, input-buffer acquisition/drop, reply syscalls/output-buffer drop, business logic and executor cleanup. Input acquisition and reply are measured separately. The remainder is unclassified; it is not assigned to Candid or business logic. Counters include IC instruction metering and any memory-tracking charges encountered inside the interval, not just CPU work.','',
 'Baseline whole is the existing outer-only observer. Phase whole adds the interior probes; its observed whole-counter increase is shown explicitly. Some phase-wrapper validation, recording and reset work follows the whole counter read, so this increase is not an exact price for every probe instruction. The Candid percentage uses decode plus encode divided by phase whole over the same 32 calls. Both observers have small instrumentation/precharged-block overhead. Plain original, outer-only and phase-instrumented executions passed identical outcome and memory checks.','',
 '| Control | Operation | Baseline whole/call | Phase whole/call | Whole-counter increase/call | Decode/call | Encode/call | Core Candid/call | Core Candid share |',
 '|---|---|---:|---:|---:|---:|---:|---:|---:|']
fmt=lambda x:f'{x:,.1f}'
for row in rows:
 lines.append('| '+ ' | '.join([row['control'],row['operation'].removesuffix('-distributed32'),*(fmt(row[k]) for k in ['baseline_whole_per_call','phase_whole_per_call','phase_probe_delta_per_call','decode_per_call','encode_per_call','core_candid_per_call']),f"{row['core_candid_percent']:.2f}%"])+' |')
lines+=['','| Control | Operation | Input acquisition/call | Reply syscalls/call | Other unclassified/call |','|---|---|---:|---:|---:|']
for row in rows:lines.append('| '+' | '.join([row['control'],row['operation'].removesuffix('-distributed32'),*(fmt(row[k]) for k in ['input_per_call','reply_per_call','other_unclassified_per_call'])])+' |')
lines+=['','One trial per trace qualifies this fixed population history, not all Candid shapes or application workloads. The preview trace deliberately includes four missing-stock responses; its mixed reply variants are preserved. No pure codec CPU-price or current-wasm64 performance claim follows from these historical-artifact measurements.','', '[Raw counters and oracles](results.json.gz), [numeric summary](summary.json), [source and artifact inventory](source-before.json).']
(archive/'report.md').write_text('\n'.join(lines)+'\n')
if not (archive/'results.json.gz').exists():
 with (archive/'results.json.gz').open('wb') as f:
  with gzip.GzipFile(fileobj=f,mode='wb',mtime=0) as z:z.write(raw)
print(json.dumps(rows,indent=2))
