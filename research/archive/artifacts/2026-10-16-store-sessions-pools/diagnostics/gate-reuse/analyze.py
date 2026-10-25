import csv, hashlib, json
from pathlib import Path
D=Path(__file__).resolve().parent
R=D.parents[4]
A=D.parents[1]
IC=json.loads((A/'mutation-gates/results.json').read_text())
CASES={'first-pop':'sequence-pop-offset-0','chunk-boundary-pop':'sequence-pop-offset-15','drained-reuse':'sequence-drained-reuse'}
def count(rows):
    def regions(kind=None):
        return sorted({f"{x['storage']}:{r}" for x in rows if kind is None or x['kind']==kind for r in range(int(x['region_64k_first']), int(x['region_64k_last'])+1)})
    return {'reads':sum(x['kind']=='r' for x in rows),'writes':sum(x['kind']=='w' for x in rows),'read_bytes':sum(int(x['bytes']) for x in rows if x['kind']=='r'),'write_bytes':sum(int(x['bytes']) for x in rows if x['kind']=='w'),'regions64k':regions(),'read_regions64k':regions('r'),'write_regions64k':regions('w')}
comparison=[]
for label in ['baseline','final']:
    for row in csv.DictReader((D/f'{label}-summary.csv').open()):
        name=f"{label}-deque-{row['storage']}-{row['size']}-{row['operation']}.csv"
        events=list(csv.DictReader((D/name).open()))
        case=CASES[row['operation']]
        ic=next(s for s in IC['summary'] if s['label']==f"{label}-{row['storage']}" and s['case']==case)
        samples=[s for s in IC['samples'] if s['label']==ic['label'] and s['case']==case]
        for sample in samples:
            for when in ['before','after']:
                counters=dict(sample[when]['state']['counters'])
                assert counters['allocated_blocks']==int(row[when+'_blocks'])
                assert counters['allocated_block_bytes']==int(row[when+'_bytes'])
        comparison.append({'trace':name, 'label':label, 'storage':row['storage'], 'case':case,'physical_stats':row,'ic_body_median':ic['body']['median'],'ic_inner_median':ic['inner']['median'],'phases':{p:count([r for r in events if r['phase']==p]) for p in ['1','2','3']},'all_requests':count(events),'matches_all_three_ic_physical_counter_samples':True})
(D/'comparison.json').write_text(json.dumps(comparison,indent=2)+'\n')
before=json.loads((D/'production-before.json').read_text())
after={p:hashlib.sha256((R/p).read_bytes()).hexdigest() for p in before}
assert before==after, 'production changed during diagnosis'
(D/'production-after.json').write_text(json.dumps(after,indent=2)+'\n')
inputs={str(p.relative_to(D)):hashlib.sha256(p.read_bytes()).hexdigest() for p in D.rglob('*') if p.is_file() and p.name!='manifest.json'}
fixture=A/'mutation-gates/fixture/canister/src/workload'
fixture_files=list(fixture.rglob('*.rs'))+list((A/'mutation-gates/fixture/protocol').rglob('*.rs'))+[A/'mutation-gates/fixture/protocol/Cargo.toml',A/'mutation-gates/fixture/Cargo.toml']
fixture_hashes={str(p.relative_to(R)):hashlib.sha256(p.read_bytes()).hexdigest() for p in fixture_files}
baseline_source=A/'baseline/source'
baseline_files=list((baseline_source/'ver1/crates/cdk-rsx-store').rglob('*.rs'))+list((baseline_source/'ver1/crates/cdk-rsx-store-derive').rglob('*.rs'))
baseline_hashes={str(p.relative_to(baseline_source)):hashlib.sha256(p.read_bytes()).hexdigest() for p in baseline_files}
(D/'manifest.json').write_text(json.dumps({'note':'Native ordered backing request diagnosis, not instruction accounting or a page fault trace. All12 before/after physical allocation pairs match all3 PocketIC samples. Fixture includes same opaque module binding, root attachment, 100000 Map records built first in512-entryscopes, thenDeque256. No production files changed. Phases1=open+rootentry,2=Workload apply includingmodulefieldadmission,3=scopefinalization. Retainedphysicalbase16MiB+64; stablebase0.','production_inputs_unchanged':after,'fixture_inputs':fixture_hashes,'baseline_inputs':baseline_hashes,'baseline_source_archive_sha256':hashlib.sha256((A/'baseline/source.tar.gz').read_bytes()).hexdigest(),'sha256':inputs},indent=2)+'\n')
