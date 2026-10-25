#!/usr/bin/env python3
"""Check the compact SDK screen packet without compiling or starting a server."""
import hashlib,json
from pathlib import Path

root=Path(__file__).resolve().parent
load=lambda p:json.loads((root/p).read_text())
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
manifest=load('manifest.json')
for name,item in manifest['files'].items():
    p=root/name
    assert p.stat().st_size==item['bytes'] and sha(p)==item['sha256'],name
guards=load('sources/guards.json')
for arm in ['current','first-ten','296f']:
    p=root/'sources'/f'{arm}.json'
    assert set(guards[arm]['sha256_by_stage'].values())=={sha(p)}
    assert len(json.loads(p.read_text()))==guards[arm]['source_files']
current=load('raw/current.json')
assert current['status']=='passed'
index=lambda data:{(c['control'],c['size']):c for c in data['cohorts']}
new=index(current)
assert len(new)==8
for label in ['first-ten','296f']:
    baseline=load(f'raw/{label}.json');assert baseline['status']=='passed'
    old=index(baseline);comparison=load(f'comparisons/{label}.json')
    rows={(r['control'],r['size'],r['case']):r for r in comparison['rows']}
    assert len(rows)==96 and new.keys()==old.keys()
    totals={}
    for key,c in new.items():
        b=old[key]
        assert c['population_counts']==b['population_counts']
        assert c['population']['all_populated_records_verified'] and b['population']['all_populated_records_verified']
        assert len(c['samples'])==len(b['samples'])==12
        assert c['memory64']==b['memory64'] and c['target']==b['target']
        for before,after in zip(b['samples'],c['samples']):
            for field in ['case','trial','operations','setup_actions','actions','outcomes','inspection_before','inspection_after']:
                assert before[field]==after[field],(key,field)
            for sample in [before,after]:
                first,last=sample['observer_before'],sample['observer_after']
                assert last[0]-first[0]==sample['whole_instructions']
                assert last[1]-first[1]==sample['operations']
                assert last[4]-first[4]==1 and int(sample['total_cycles'])>0
            row=rows[(*key,after['case'])]
            assert row['baseline_instructions']==before['whole_instructions']
            assert row['candidate_instructions']==after['whole_instructions']
            assert row['operations']==after['operations']
            assert row['baseline_cycles']==int(before['total_cycles'])
            assert row['candidate_cycles']==int(after['total_cycles'])
            assert abs(row['instruction_change_percent']-100*(after['whole_instructions']/before['whole_instructions']-1))<1e-10
            if key[0]=='upstream-stable':
                assert before['whole_instructions']==after['whole_instructions']
                assert before['total_cycles']==after['total_cycles']
                assert c['wasm_sha256']==b['wasm_sha256']
            total=totals.setdefault(key[0],dict(baseline_instructions=0,candidate_instructions=0,updates=0,intervals=0))
            total['baseline_instructions']+=before['whole_instructions'];total['candidate_instructions']+=after['whole_instructions']
            total['updates']+=after['operations'];total['intervals']+=1
    for name,total in totals.items():
        total['instruction_change_percent']=100*(total['candidate_instructions']/total['baseline_instructions']-1)
        assert total==comparison['totals'][name]
    assert sum(t['intervals'] for t in totals.values())==96
    assert sum(t['updates'] for t in totals.values())==856
artifacts=load('receipts/artifacts.json')
controls={c['name']:c for c in load('receipts/controls.json')}
for (name,size),cohort in new.items():
    assert cohort['wasm_sha256']==artifacts[f'inputs/{name}.wasm']['sha256']
    assert cohort['public_protocol']==controls[name]['protocol']
    if size==100:assert cohort['original_observed_outcome_state_identity']
    receipt=load(f'receipts/{name}.instructions.json')
    assert receipt['response_protocol']==controls[name]['protocol']
    assert receipt['input_sha256']==artifacts[f'inputs/{name}.original.wasm']['sha256']
    assert receipt['output_sha256']==cohort['wasm_sha256']
sidecar=load('receipts/upstream-stable.instructions.json')
historical=root/'receipts/upstream-stable.historical.instructions.json'
assert sidecar['metadata_sidecar']['original_receipt_sha256']==sha(historical)
assert sidecar['response_protocol']=='reference-candid'
lifecycle=load('receipts/lifecycle-independent-review.json')
for name,expected in lifecycle['result_sha256'].items():
    assert sha(root/'receipts'/f'lifecycle-{name}')==expected
print('PASS: packet hashes, 2 × 96 compared rows / 856 updates, source guards, exact reference, ABI sidecar and lifecycle result hashes')
