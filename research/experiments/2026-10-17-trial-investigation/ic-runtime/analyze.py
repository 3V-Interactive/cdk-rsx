from pathlib import Path
import csv, hashlib, json, statistics
from collections import defaultdict
p=Path(__file__).resolve().parent
j=json.loads((p/'results.json').read_text())
assert j['sample_count']==246==len(j['samples'])
assert j['server_reaped'] and j['status']=='passed'
assert hashlib.sha256((p/'artifacts/trial-ic-runtime-probe.wasm').read_bytes()).hexdigest()==j['wasm_sha256']
groups=defaultdict(list)
for s in j['samples']:
    c=s['counters'];assert c[0]==sum(c[1:4]); assert len(c)==5
    groups[s['method'],s['stable'],s['case'],s['repeats']].append(s)
labels_read=['empty','bound_ping','scalar_projection','collection_handle_projection','map_hit_reproject','map_hit_one_projection','map_miss_reproject','full_record_scalar']
labels_write=['empty','bound_ping','scalar_read','scalar_set_same','map_replace_same','add_shared_alias','remove_shared_alias','create_8byte_blob_attach','detach_last_alias']
rows=[]
for k,values in groups.items():
    assert len(values)==3 and {v['trial'] for v in values}=={0,1,2}
    assert len({tuple(v['counters']) for v in values})==1
    method,stable,case,repeats=k
    labels=labels_write if method=='write_probe' else labels_read
    med=list(map(statistics.median,zip(*(v['counters'] for v in values))))
    rows.append(dict(method=method,placement='stable' if stable else 'retained',case=labels[case],repeats=repeats,samples=3,total=med[0],entry=med[1],inner=med[2],exit=med[3],checksum=med[4]))
with (p/'summary.csv').open('w') as f:
    writer=csv.DictWriter(f,fieldnames=list(rows[0]));writer.writeheader();writer.writerows(rows)
for s in j['samples']:
    if s['method']!='write_probe':assert s['stats_before']==s['stats_after']
    if s['method']=='write_probe' and s['case']<=6:assert s['stats_before']==s['stats_after']
checks={'status':'passed','groups':len(groups),'samples':len(j['samples']),'exact_three_trial_repeats':True,'all_arithmetic_ledgers_reconcile':True,'returned_checksums_asserted_by_runner':True,'snapshots_restored_before_each_sample':True,'server_reaped':True,'wasm_hash_matches':True}
(p/'analysis.json').write_text(json.dumps(checks,indent=2)+'\n')
print(json.dumps(checks,indent=2))
