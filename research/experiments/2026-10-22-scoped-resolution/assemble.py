from pathlib import Path
import gzip, hashlib, json, shutil
from decimal import Decimal
ROOT=Path('/srv/shared/code/icrustmem')
RESULTS=ROOT/'playground/scoped-resolution-20261022/results'
OUT=Path(__file__).parent
CONTROL=ROOT/'playground/sdk-entry-20261022/results/bulk-recovery/main-gate/artifacts/core/minima-bench-canister.manifest.json'
CANDIDATE=RESULTS/'minima-candidate/minima_bench.manifest.json'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
save=lambda p,j:p.write_text(json.dumps(j,indent=2)+'\n')
run=json.loads((RESULTS/'minima-screen-04/result.json').read_text())
assert run['status']=='PASS' and len(run['rows'])==16 and len(run['lifecycle'])==2
rows={label:{r['label']:r for r in run['rows'] if r['artifact']==label} for label in ['control','candidate']}
comparisons=[]
for label,c in rows['control'].items():
 d=rows['candidate'][label]
 raw_tied=all(a['heapAccess']==b['heapAccess'] and a['heapDirty']==b['heapDirty'] for a,b in zip(c['physicalPages'],d['physicalPages'],strict=True))
 fees_tied=c['heapFees']==d['heapFees'] and c['accessed']==d['accessed'] and c['dirty']==d['dirty']
 assert fees_tied and raw_tied
 delta=Decimal(d['instructions']['mean'])-Decimal(c['instructions']['mean'])
 comparisons.append({'row':label,'samplesPerArtifact':64,'controlInstructions':c['instructions'],'candidateInstructions':d['instructions'],'meanInstructionDelta':str(delta),'meanInstructionPercent':str(delta/Decimal(c['instructions']['mean'])*100),'heapFees':c['heapFees'],'accessedRegions':c['accessed'],'dirtyRegions':c['dirty'],'heapFeesTied':fees_tied,'everyCorrespondingHeapAccessAndDirtySetTied':raw_tied,'controlBodyCounter0':c['body'],'candidateBodyCounter0':d['body'],'controlCycles':c['cycles'],'candidateCycles':d['cycles'],'controlHostMillis':c['hostMillis'],'candidateHostMillis':d['hostMillis']})
save(OUT/'comparison.json',{'status':'REJECTED_FOR_METADATA_PAGE_ELIMINATION','rows':comparisons,'physicalExecutions':1024,'starts':run['starts'],'startsSha256':json.loads((RESULTS/'minima-screen-04/host.json').read_text())['startsSha256'],'scope':'Complete fresh physical executions. Page IDs are artifact-local; corresponding sets nevertheless match exactly here. Body counters, cycle debit and host time are separate. No no-op subtraction.'})
artifacts=[]
archived=[]
for label,p in [('control',CONTROL),('candidate',CANDIDATE)]:
 j=json.loads(p.read_text())
 for record in j['sources']+j['outputs']:assert Path(record['path']).name!='game_of_compute_and_memory.md'
 archive=Path(next(r['path'] for r in j['outputs'] if r['path'].endswith('.source-archive.json.gz')))
 content=json.loads(gzip.decompress(archive.read_bytes()))
 entries={r['path'].removeprefix('playground/scoped-resolution-20261022/worktree/'):r for r in content['files']}
 archived.append(entries)
 artifacts.append({'label':label,'manifestPath':str(p),'manifestSha256':sha(p),'wasmSha256':j['wasmSha256'],'sourceArchivePath':str(archive),'sourceArchiveSha256':sha(archive),'canonicalBuild':j['canonicalBuild'],'sourceUnchangedDuringBuild':j['sourceUnchangedDuringBuild'],'sourceFiles':len(j['sources']),'outputReceipts':j['outputs']})
changed=sorted(k for k in archived[0] if archived[0][k]['sha256']!=archived[1][k]['sha256'])
save(OUT/'source-identities.json',{'baseCommit':'b950f3e0be72f77ffaae2b8d6738e7b8511c789d','artifacts':artifacts,'frozenAppFiles':25,'frozenAppIdentical':all(archived[0][k]['sha256']==archived[1][k]['sha256'] for k in archived[0] if k.startswith('bench/minima/')),'changedRecordedSources':[{ 'path':k,'control':{p:archived[0][k][p] for p in ['bytes','sha256']},'candidate':{p:archived[1][k][p] for p in ['bytes','sha256']}} for k in changed],'sourcePatchSha256':sha(OUT/'source.patch'),'sourceVerification':'Every canonical source-archive payload decoded and checked against its bytes/SHA256 and matching manifest source record; every manifest output checked in place. Current main is not substituted for archived source.'})
trace_root=OUT/'traces';trace_root.mkdir(exist_ok=True)
traces=[]
for r in run['rows']:
 source=Path(r['tracePath']); label=r['artifact']+'-'+r['label'];dest=trace_root/label;dest.mkdir(exist_ok=True)
 for name in ['trace.json.gz','receipt.json','cycles-before.json','cycles-after.json']:
  shutil.copyfile(source.parent/name,dest/name)
 trace=json.loads(gzip.decompress((dest/'trace.json.gz').read_bytes()))
 actual=[e for e in trace['executions'] if 'inspect' not in e['api_type'].lower()]
 assert len(actual)==64 and not trace['truncated'] and int(trace['dropped_executions'])==0
 assert all(e['attempt']['status']=='completed' and e['disposition']['state']=='committed' for e in actual)
 traces.append({'row':label,'source':str(source),'path':str((dest/'trace.json.gz').relative_to(OUT)),'sha256':sha(dest/'trace.json.gz'),'physicalExecutions':len(actual),'firstSequence':actual[0]['sequence_number'],'lastSequence':actual[-1]['sequence_number']})
save(OUT/'trace-index.json',traces)
shutil.copyfile(RESULTS/'minima-screen-03/host.json',OUT/'control-host.json')
shutil.copyfile(RESULTS/'minima-screen-04/host.json',OUT/'candidate-host.json')
shutil.copyfile(RESULTS/'minima-screen-04/reused-control.json',OUT/'reused-control.json')
shutil.copyfile(RESULTS/'native-store.log',OUT/'native-store.txt')
shutil.copyfile(ROOT/'playground/scoped-resolution-20261022/review/review.md',OUT/'proof-review.md')
shutil.copyfile(RESULTS/'minima-source-comparison.json',OUT/'source-comparison.json')
save(OUT/'lifecycle.json',{'status':'PASS','artifacts':run['artifacts'],'checks':run['lifecycle'],'scope':'Same-artifact KEEP and actual trapped replacement rollback for each artifact. Control lifecycle uses a fresh population after its valid timing run ended at a host snapshot-concurrency error. Candidate lifecycle follows its measured committed mutations. No cross-SDK KEEP claim.'})
for part in ['minima-screen-03','minima-screen-04']:
 for source_name,dest_name in [('receipt.json','receipt'),('shutdown.json','shutdown')]:
  p=RESULTS/part/'session'/source_name
  shutil.copyfile(p,OUT/(part+'-'+dest_name+'.json'))
failures=[]
for n in [1,2,3]:
 part=f'minima-screen-{n:02}'
 failure=json.loads((RESULTS/part/'failure.json').read_text())
 failures.append({'attempt':part,'error':failure['error'],'validCompletedRows':len(failure['rows']),'source':str(RESULTS/part),'shutdown':json.loads((RESULTS/part/'session/shutdown.json').read_text()),'scope':'Pre-install preflight only' if n<3 else 'All eight control timing rows completed; only later parallel snapshot host call failed.'})
save(OUT/'failed-attempts.json',failures)
# Do not include SDK archives, Wasm, targets, caches, live server state or tool binaries.
print(json.dumps({'rows':len(comparisons),'executions':1024,'allHeapSetsTied':True,'changedSources':changed},indent=2))
