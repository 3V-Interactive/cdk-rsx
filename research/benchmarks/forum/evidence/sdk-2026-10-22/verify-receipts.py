#!/usr/bin/env python3
"""Check compact new evidence against retained controls; no build, IC, or raw Wasm."""
import argparse
import gzip
import hashlib
import importlib.util
import json
import sys
from pathlib import Path
sys.dont_write_bytecode=True
ap=argparse.ArgumentParser();ap.add_argument('--repo',type=Path,default=Path.cwd());ap.add_argument('--packet',type=Path,default=Path(__file__).resolve().with_name('new-receipts.json.gz'));args=ap.parse_args()
repo=args.repo.resolve();base=repo/'research/experiments/2026-10-21-forum-comparison'
sys.path.insert(0,str(base));spec=importlib.util.spec_from_file_location('frozen_forum_validator',base/'report-scale.py');v=importlib.util.module_from_spec(spec);spec.loader.exec_module(v)
read=lambda p:json.loads(p.read_bytes())
sha=lambda b:hashlib.sha256(b).hexdigest()
p=json.loads(gzip.decompress(args.packet.read_bytes()));r=p['result'];small=p['smallConformance'];m=p['canonicalManifest'];a=p['sourceAttribution']
server='2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f'
assert r['status']==small['status']=='PASS' and r['fixture']=='large' and small['fixture']=='small'
assert r['wasmSha256']==small['wasmSha256']==m['wasmSha256']==p['artifactSelection']['wasmSha256']['rsx']
assert r['session']['binarySha256']==small['session']['binarySha256']==server
assert p['sourceBefore']==p['sourceAfter'] and p['smallSourceBefore']==p['smallSourceAfter']
assert p['snapshots']['restoreVerified'] and p['snapshots']['deleted']
assert p['snapshots']['afterDelete']['status']['memory_metrics']['snapshots_size']=='0'
assert r['ordinary']['baselineStatsDigest']==r['heavy']['baselineStatsDigest']
assert a['sdkCommit']==p['sourceHandoffAtBuild']['commit']==p['sdkSourceReceipt']['commit']==p['frozenSdkSourceInputs']['candidate']
assert m['commit']==a['applicationParentGitHead'] and m['sourceUnchangedDuringBuild']
assert m['canonicalBuild']['cargo_fingerprint']=='content' and not m['canonicalBuild']['debug_artifacts']
prefix=p['sdkSourceReceipt']['worktree'].rstrip('/')+'/'
sdk=0
for source in m['sources']:
    if source['path'].startswith(prefix):
        expected=p['frozenSdkSourceInputs']['sources'][source['path'][len(prefix):]]
        assert source['sha256']==expected['sha256'] and source['bytes']==expected['bytes'];sdk+=1
assert sdk==a['exactFrozenSdkInputs']==426 and a['mutableMainSdkInputs']==0
assert len(p['wireInterface']['methods'])==23
original_wire=Path(__file__).resolve().parent/'rsx/original-wire.json'
assert read(original_wire)==p['wireInterface'],'Frozen original and regenerated Wire schemas differ'
assert p['native']['status']==p['build']['status']=='PASS'
assert p['native']['sourceCommit']==a['sdkCommit'] and p['native']['metadataPackageCount']==64
assert all(step['returncode']==0 for step in p['native']['steps'])
assert '18 passed; 0 failed' in p['nativeTestOutput']
for session in p['sessions'].values():
    assert session['receipt']['binarySha256']==server
    assert session['shutdown']['temporaryDirectoryRemoved'] and session['shutdown']['exitCode']==0
assert p['hostPostguard']['status']=='PASS'
rows=0
for suite in ['ordinary','heavy']:
    rows+=v.check_suite(r[suite],p['traces'][suite],r['wasmSha256'],server,suite=='heavy')
    assert r[suite]['upgrade']['expectedPersistence'] and r[suite]['upgrade']['statePreserved']
    assert r[suite]['upgrade']['before']==r[suite]['upgrade']['after']==r[suite]['benchmark']['finalStats']
assert r['heavy']['upgrade']['summaryStateVerified']
assert small['populationVerification']['usersChecked']==100 and small['populationVerification']['topicsChecked']==200 and small['populationVerification']['postsChecked']==2000
assert small['upgrade']['statePreserved'] and small['upgrade']['before']==small['upgrade']['after']
rows+=v.check_trace(p['smallTraces']['same-code-upgrade'],r['wasmSha256'],server)
old_rows=0
for arm in ['heap','stable','motoko','rsx']:
    ordinary_name=f'{arm}-round2-ordinary-large-01';heavy_name=f'{arm}-heavy-large-'+('02' if arm=='heap' else '01')
    for suite,folder,name in [('ordinary','scale10-2026-10-21',ordinary_name),('heavy','heavy-2026-10-21',heavy_name)]:
        evidence=repo/'research/benchmarks/forum/evidence'/folder
        manifest=read(evidence/'manifest.json');rel=f'results/{name}/result.json';raw=(evidence/rel).read_bytes()
        assert sha(raw)==manifest['files'][rel]['sha256']
        control=json.loads(raw);packet=json.loads(gzip.decompress((evidence/'receipts.json.gz').read_bytes()))['runs'][name]
        old_rows+=v.check_suite(control,packet['traces'],control['wasmSha256'],server,suite=='heavy')
        actual=r[suite]
        assert control['config']==r['config'] and control['benchmark']['finalStats']==actual['benchmark']['finalStats']
        for x,y in zip(control['benchmark']['phases'],actual['benchmark']['phases'],strict=True):
            for key in ['name','method','kind','samples','responseDigest']:assert x[key]==y[key]
            if suite=='heavy':
                for key in ['limit','windows','work','meanPosts','meanBodyBytes','meanSummaryRows']:assert x[key]==y[key]
        if suite=='ordinary':assert control['benchmark']['mixed']['responseDigest']==actual['benchmark']['mixed']['responseDigest']
print(json.dumps({'status':'PASS_PORTABLE_COMPACT_RECEIPTS','packetSha256':sha(args.packet.read_bytes()),'newExecutionRows':rows,'historicalAndPreviousRsxRows':old_rows,'newTraceReceipts':sum(len(x) for x in p['traces'].values())+len(p['smallTraces']),'scope':'Retained summary arithmetic, schema/source identities, oracle-equivalent outputs/work and persistence assertions. Full raw trace/Wasm replay and rebuilding require ignored originals.'},indent=2))
