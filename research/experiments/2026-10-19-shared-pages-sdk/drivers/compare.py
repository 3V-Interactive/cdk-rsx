#!/usr/bin/env python3
from pathlib import Path
import csv,hashlib,json,subprocess,time
root=Path('/srv/shared/code/icrustmem');study=root/'rrt/tmp/perf-round9/shared-pages-sdk';archive=study/'main-be687a22';old=root/'rrt/tmp/perf-round9/unified-screen'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
assert json.loads((archive/'execution.json').read_text())['all_source_artifact_execution_hashes_unchanged']
for name,label in [('combined-main','first-ten'),('control-1fc9','296f')]:
    baseline=old/name
    assert (baseline/'pocketic.sha256').read_text().split()[0]=='1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c'
    subprocess.run(['python3',str(old/'compare.py'),str(baseline),str(archive)],cwd=root,check=True)
    result=json.loads((archive/'comparison.json').read_text())
    result['baseline']=str(baseline);result['candidate']=str(archive)
    result['comparison_scope']='Combined current public Wire SDK, shared-page runtime and Store stack versus immutable historical Candid artifacts; not an isolated allocator ablation.'
    result['server_sha256']='1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c'
    reference=[v for v in result['rows'] if v['control']=='upstream-stable']
    assert all(v['baseline_instructions']==v['candidate_instructions'] and v['baseline_cycles']==v['candidate_cycles'] for v in reference)
    result['unchanged_reference_instructions_and_cycles']=True
    (archive/f'comparison-{label}.json').write_text(json.dumps(result,indent=2)+'\n')
    with (archive/f'comparison-{label}.csv').open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=list(result['rows'][0]));writer.writeheader();writer.writerows(result['rows'])
(archive/'comparison.json').write_bytes((archive/'comparison-first-ten.json').read_bytes())
controls=json.loads((archive/'controls.json').read_text());results=json.loads((archive/'results.json').read_text())
upstream_old=old/'combined-main/inputs/upstream-stable.instructions.json';upstream_new=archive/'inputs/upstream-stable.historical.instructions.json'
assert sha(upstream_old)==sha(upstream_new)
for suffix in ['.wasm','.original.wasm']:
    assert sha(old/'combined-main/inputs'/('upstream-stable'+suffix))==sha(archive/'inputs'/('upstream-stable'+suffix))
summary={'status':'passed','code_base':'be687a225fa71d6312e44c0dab2e1d2fe4f19731','git_head_at_build':(archive/'git-head.txt').read_text().strip(),'source_files':len(json.loads((archive/'source-before.json').read_text())),'cohorts':len(results['cohorts']),'intervals':sum(len(c['samples']) for c in results['cohorts']),'measured_updates':sum(s['operations'] for c in results['cohorts'] for s in c['samples']),'candidate_protocols':{c['name']:c['protocol'] for c in controls},'reused_upstream_guest_and_historical_receipt_exact':True,'source_build_run_hashes_unchanged':True,'build_seconds':(archive/'source-after-build.json').stat().st_mtime-(archive/'source-before.json').stat().st_mtime,'run_seconds':json.loads((archive/'execution.json').read_text())['seconds'],'comparisons':{label:json.loads((archive/f'comparison-{label}.json').read_text())['totals'] for label in ['first-ten','296f']},'scope':'Successful populated SDK calls only; combined public codec/runtime/Store change. Observed end-of-wrapper instructions and whole-call cycles remain distinct. The observer adds a small counter/call overhead; it does not count scheduler-only round work. This SDK screen is a tradeoff measurement, not the complete Heavy16 selection.'}
assert (summary['intervals'],summary['measured_updates'])==(96,856)
(archive/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
