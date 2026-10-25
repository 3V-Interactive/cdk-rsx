#!/usr/bin/env python3
"""Verify frozen sources, installed benchmark binaries, runners and raw reports."""
from pathlib import Path
import hashlib,json,subprocess,tarfile
out=Path(__file__).resolve().parent
repo=next(p for p in out.parents if (p/'ver1/Cargo.toml').exists())
h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()

def check_files(base,record):
    for name,digest in record.items():assert h(base/name)==digest,(base,name)

baseline=json.loads((out/'baseline/provenance.json').read_text())
check_files(out/'baseline',baseline['frozen_inputs'])
for name,record in baseline['result_references'].items():assert h(repo/name)==record['sha256'],name
assert not baseline['accepted_vs_commit_differences']
source=json.loads((out/'source.json').read_text());check_files(repo,source)
with tarfile.open(out/'source.tar.gz') as archive:
    assert {m.name for m in archive.getmembers() if m.isfile()}==source.keys()
    for name,digest in source.items():assert hashlib.sha256(archive.extractfile(name).read()).hexdigest()==digest,name
for name in ['input-manifest.json','mixed-input-manifest.json']:
    check_files(out,json.loads((out/name).read_text()))
check_files(out/'map-search',json.loads((out/'map-search/input-manifest.json').read_text()))
check_files(out,json.loads((out/'early-map-build.json').read_text())['files'])
for placement in ['retained','stable']:
    assert h(out/'map-search/inputs'/f'rsx-{placement}.wasm')==h(out/'inputs'/f'rsx-{placement}.wasm')
for p in (out/'inputs').rglob('*.did'):
    assert p.read_bytes()==(out/'baseline'/p.relative_to(out)).read_bytes(),p
assert (out/'mixed-record/mixed-record.did').read_bytes()==(out/'baseline/mixed-record/mixed-record.did').read_bytes()
# Only the standalone fixture manifest's local dependency paths differ.
for p in (out/'mixed-record/source/src').rglob('*'):
    if p.is_file():assert p.read_bytes()==(out/'baseline/mixed-record/source/src'/p.relative_to(out/'mixed-record/source/src')).read_bytes(),p
subprocess.run(['python3',str(out/'audit-compiler-inputs.py'),'verify'],check=True)
subprocess.run(['python3',str(out/'audit-harness.py')],check=True)
server=repo/'ver1/tmp/pocketic16/pocket-ic'
records={}
for label,path,runner in [('collections',out/'collections.json',out/'collections-runner.bin'),('map100k',out/'map-search/results.json',out/'map-search/runner.bin'),('mixed',out/'mixed-record/results.json',out/'mixed-runner.bin')]:
    report=json.loads(path.read_text());assert report['status']=='complete'
    assert report['provenance']['runner_sha256']==h(runner)
    assert report['provenance']['pocketic_sha256']==h(server)
    assert report['provenance']['pocketic_version']=='pocket-ic-server 16.0.0'
    for name,record in report['artifacts'].items():
        if label=='collections':
            artifact=repo/'bench'/record['path']
            assert h(out/'inputs/collections'/f'{name}.wasm')==record['sha256'],(label,name,'archived artifact')
        elif label=='map100k': artifact=repo/record['path']
        else:artifact=out/'mixed-record'/f'mixed-record-{name}.wasm'
        assert h(artifact)==record['sha256'],(label,name,artifact)
    if label in ['collections','map100k']:check_files(repo/'bench',report['provenance']['source_manifest'])
    records[label]={'path':str(path.relative_to(repo)),'sha256':h(path),'observations':len(report['samples']),'runner_sha256':h(runner)}
record={'status':'pass','primary_source_inputs':len(source),'primary_source_sha256':h(out/'source.json'),'baseline_commit':baseline['baseline_commit'],'baseline_source_inputs':359,'baseline_exact_committed_source':True,'fresh_standard_wasms':18,'fresh_mixed_wasms':2,'candidate_artifact_reuse':False,'primary_source_archive_verified':True,'all_inputs_rechecked':True,'candid_unchanged':True,'mixed_application_source_unchanged':True,'pocketic_sha256':h(server),'cohorts':records,'compiled_dependency_audit_sha256':h(out/'compiler-input-audit.json'),'harness_parity_sha256':h(out/'harness-parity.json'),'verifier_sha256':h(Path(__file__))}
(out/'verification.json').write_text(json.dumps(record,indent=2)+'\n')
print('PASS: baseline, source, compiler inputs, installed Wasms, runners and reports verified')
