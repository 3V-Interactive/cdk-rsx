#!/usr/bin/env python3
"""Validate frozen evidence and render measured tables; no network or neighboring writes."""
import collections, hashlib, json, pathlib, statistics
p=pathlib.Path(__file__).resolve().parent
r=json.loads((p/'results.json').read_text())
assert r['status']=='complete' and len(r['samples'])==432
digest=lambda x:hashlib.sha256(x.read_bytes()).hexdigest()
b=r['provenance']['build']
for k,h in b['source_hashes'].items(): assert digest(p/k)==h,k
for k,h in b['artifact_hashes'].items(): assert digest(p/k)==h,k
assert digest(p/'runner/src/main.rs')==r['provenance']['runner_source_sha256']
groups=collections.defaultdict(list)
for row in r['samples']: groups[row['kind'],row['size'],row['operation'],row['implementation']].append(row)
assert len(groups)==144
for k,rows in groups.items():
    assert {x['trial'] for x in rows}=={1,2,3},k
    assert len({(x['instructions'],x['loop_instructions'])for x in rows})==1,k
def value(kind,n,op,impl,metric='instructions'):
    return statistics.median(x[metric]/x['operations']for x in groups[kind,n,op,impl])
text=[]
for kind in ['map','queue']:
    text.append(f'## {kind.title()} endpoint body instructions per operation\n')
    text.append('The ratio is RSX divided by mo:fast. Less than one favors RSX.\n')
    for n in r['sizes']:
        text.extend([f'### {n:,} entries\n','| Operation | mo:fast | RSX retained | RSX stable | Retained / fast | Stable / fast |','|---|---:|---:|---:|---:|---:|'])
        for op in dict.fromkeys(x['operation']for x in r['samples']if x['kind']==kind):
            a,c,d=[value(kind,n,op,i)for i in ['mofast','rsx-retained','rsx-stable']]
            text.append(f'| {op} | {a:,.1f} | {c:,.1f} | {d:,.1f} | {c/a:.2f}× | {d/a:.2f}× |')
        text.append('')
text.extend(['## Inner loops at 100,000 entries\n','These intervals exclude RSX root opening/finalization, while retaining service and collection work. They are not pure algorithm counts.\n','| Structure / operation | mo:fast | RSX retained | RSX stable | Retained / fast |','|---|---:|---:|---:|---:|'])
for kind,ops in [('map',['build','get-single','get-distinct32','get-repeated64','append32']),('queue',['build','push-single','push32','pop-single','pop32'])]:
 for op in ops:
    a,c,d=[value(kind,100000,op,i,'loop_instructions')for i in ['mofast','rsx-retained','rsx-stable']]
    text.append(f'| {kind} / {op} | {a:,.1f} | {c:,.1f} | {d:,.1f} | {c/a:.2f}× |')
text.extend(['','## Committed memory capacity after build\n','These are memory capacity bytes from canister status, not live allocations or retained useful payload.\n','| Structure | Entries | Implementation | Wasm bytes | Stable bytes |','|---|---:|---|---:|---:|'])
for kind in ['map','queue']:
 for n in r['sizes']:
  for impl in ['mofast','rsx-retained','rsx-stable']:
   m=groups[kind,n,'build',impl][0]['memory']
   text.append(f'| {kind} | {n:,} | {impl} | {int(m["wasm_capacity_bytes"]):,} | {int(m["stable_capacity_bytes"]):,} |')
(p/'TABLES.md').write_text('\n'.join(text)+'\n')
verification={'status':'passed','samples':432,'cohorts':144,'trials':3,'all_counters_identical_across_trials':True,'embedded_source_and_artifact_hashes_match':True,'runner_source_matches':True,'additional_files':{str(f.relative_to(p)):digest(f)for f in [p/'runner/Cargo.toml',p/'runner/Cargo.lock',p/'report.py',p/'build.py']}}
(p/'verification.json').write_text(json.dumps(verification,indent=2)+'\n')
print('PASS: 432 samples, 144 cohorts, 3 exact repetitions; source and artifact hashes match')
