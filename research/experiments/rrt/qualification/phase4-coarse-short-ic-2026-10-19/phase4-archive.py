from pathlib import Path
import gzip
import hashlib
import io
import json
import shutil
import subprocess
import tarfile

base=Path(__file__).resolve().parent
repo=base.parents[2]
canonical=base/'phase4-canonical'
observed=base/'phase4-coarse'
results=base/'phase4-coarse-short'
packet=repo/'rrt/research/qualification/phase4-coarse-short-ic-2026-10-19'
packet.mkdir(parents=True,exist_ok=True)
source=base/'phase4-source'

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def write(name,value):(packet/name).write_text(json.dumps(value,indent=2)+'\n')
def record(path):return {'path':str(path.relative_to(packet)),'bytes':path.stat().st_size,'sha256':sha(path)}
build=json.loads((canonical/'source-receipt.json').read_text())
launch=json.loads((canonical/'build-launch.json').read_text())
assert build['source_unchanged_during_build'] and launch['source_unchanged_during_build'] and launch['returncode']==0
for name,digest in build['source_files'].items():assert sha(source/name)==digest,name
marker=canonical/'rrt-fourcans-canister.SHA256SUMS'
for line in marker.read_text().splitlines():
    digest,name=line.split(maxsplit=1)
    assert sha(canonical/name.lstrip('*'))==digest
raw=next(p for p in results.glob('*.json') if p.name!='screen-receipt.json')
document=json.loads(raw.read_text());run=document['runs'][0]
screen=json.loads((results/'screen-receipt.json').read_text())
assert screen['summary']['result']['sha256']==sha(raw)
assert run['messageInstructions']['total']=='122413184274'
snapshots=[]
for moment in ['before','after']:
    for row in run['instructionProfile'][moment]:
        d=row['snapshot']['detail']
        assert d['enabled'] and int(d['depth'])==int(d['overflows'])==0
        snapshots.append({'moment':moment,'canister':row['canister'],'depth':d['depth'],'overflows':d['overflows'],'mask':d['active_mask']})
detail=run['detailInstructions'];whole=int(run['messageInstructions']['total'])
assert sum(int(r['exclusive']) for r in detail['rows'])==int(detail['exclusive'])
assert int(detail['exclusive'])+int(detail['remainder'])==whole
baseline=repo/'rrt/tmp/perf-round1/screen-phase4/screen-receipt.json'
control=json.loads(baseline.read_text())['summary']
assert control['work']==screen['summary']['work']
assert int(control['instructions'])==109746636650
for folder in [canonical,observed]:
    shutil.copyfile(folder/'manifest.json',packet/('canonical-manifest.json' if folder==canonical else 'observer-manifest.json'))

for name in ['source-receipt.json','source-build-receipt.json','source-before.json','source.json','source.json.gz','build-launch.json','diagnostic-lock-delta.json']:
    shutil.copyfile(canonical/name,packet/name)
for name in ['phase4-prepare.py','phase4-build.py','phase4-package.py','phase4-patch-receipt.json','phase4-profiler-reuse.json','phase4-feasibility.json']:
    if (base/name).exists():shutil.copyfile(base/name,packet/name)
shutil.copyfile(base/'phase4-archive.py',packet/'phase4-archive.py')
shutil.copyfile(results/'screen-receipt.json',packet/'screen-receipt.json')
shutil.copyfile(baseline,packet/'control-screen-receipt.json')
shutil.copyfile(observed/'observer-receipt.json',packet/'observer-receipt.json')
(packet/'result.json.gz').write_bytes(gzip.compress(raw.read_bytes(),mtime=0))
(packet/'build.log.gz').write_bytes(gzip.compress((canonical/'build.log').read_bytes(),mtime=0))
for name in ['build.log','build-launch.json','offline-metadata.log']:
    old=canonical/'preflight-lock'/name
    if old.exists():(packet/('preflight-'+name+'.gz')).write_bytes(gzip.compress(old.read_bytes(),mtime=0))
(packet/'diagnostic-source.patch').write_bytes(subprocess.check_output(['git','diff','--binary','e44b8efd','--','ver1','rrt'],cwd=source))

members=[]
for name in ['wasm','did','memory.json','inspect.json','toolchain.txt','build.json','SHA256SUMS']:
    p=canonical/('rrt-fourcans-canister.'+name);members.append((p,'canonical/'+p.name))
for name in ['reactor_cell.wasm','reactor_cell.did','reactor_cell.idl.mjs','observer-receipt.json','inspect.json','check-candid.txt','manifest.json']:
    members.append((observed/name,'observer/'+name))
data=io.BytesIO()
with tarfile.open(fileobj=data,mode='w') as tar:
    for path,name in members:
        content=path.read_bytes();entry=tarfile.TarInfo(name);entry.size=len(content);entry.mode=0o644;entry.mtime=0
        tar.addfile(entry,io.BytesIO(content))
(packet/'artifacts.tar.gz').write_bytes(gzip.compress(data.getvalue(),mtime=0))
rows=[r for r in detail['rows'] if int(r['count'])]
receipt={
 'scope':'Fresh adopted phase-four synchronous coarse attribution on exact short1920 workload only; diagnostic artifact, not runtime candidate or full-heavy profile. Instrumented shares include probe bookkeeping; no fixed overhead subtraction.',
 'baselineRevision':'e44b8efd0db109258149be613454cd68f2e127ad',
 'source':{'files':build['source_file_count'],'unchanged':True,'sourceSha256':build['source_sha256'],'snapshotSha256':sha(packet/'source.json.gz'),'patchReceipt':'phase4-patch-receipt.json','snapshot':'source.json.gz','profilerReuse':'phase4-profiler-reuse.json'},
 'build':{'hostSeconds':launch['hostBuildSeconds'],'jobs':16,'target':launch['environment']['CARGO_TARGET_DIR'],'contentFreshness':True,'canonicalWasmSha256':sha(canonical/'rrt-fourcans-canister.wasm'),'canonicalWasmBytes':(canonical/'rrt-fourcans-canister.wasm').stat().st_size,'observerWasmSha256':sha(observed/'reactor_cell.wasm'),'observerWasmBytes':(observed/'reactor_cell.wasm').stat().st_size,'cargoStageTimes':['0.16s','4m26s','5m55s'],'packageCacheWaitMessages':sum('Blocking waiting for file lock on package cache' in l for l in (canonical/'build.log').read_text().splitlines()),'targetCacheWaitMessages':sum('Blocking waiting for file lock on build directory' in l for l in (canonical/'build.log').read_text().splitlines()),'preflight':'Initial locked build rejected diagnostic dependency additions before compiling. Full offline metadata then requested unused r-efi. Final bounded lock edits add only executor→Store and Store→sys per workspace; no resolved package/checksum changes. Failures archived.'},
 'workAndCallbacks':screen['summary'],
 'diagnosticVersusWholeOnlyControl':{'controlInstructions':int(control['instructions']),'diagnosticInstructions':whole,'overheadPercent':(whole/int(control['instructions'])-1)*100,'controlRounds':control['rounds'],'diagnosticRounds':run['rounds'],'controlBatches':control['batches'],'diagnosticBatches':run['physicalCalls'],'controlLatency':control['latencyMillis'],'diagnosticLatency':run['latencyMillis'],'scope':'Same work/settings/drain; observed instruction and placement delta includes all probe/code-generation effects, not a constant per-call cost.'},
 'attribution':{'exclusiveInstructions':int(detail['exclusive']),'unattributedInstructions':int(detail['remainder']),'unattributedPercent':int(detail['remainder'])/whole*100,'rows':rows,'definition':'MetadataRead now includes descriptor_field plus public meta, ReferenceCollect replace/add/remove; same-category spans can nest. Cell categories include unprobed Native lift/lower. All physical slot units are zero by design. Zero rows for unselected categories mean uninstrumented, not free. Do not compare shares directly to historical fine profile with different source/workload/hook boundaries.'},
 'snapshots':snapshots,
 'artifacts':{'archive':'artifacts.tar.gz','sha256':sha(packet/'artifacts.tar.gz'),'members':[{'path':name,'sha256':sha(path),'bytes':path.stat().st_size} for path,name in members]},
 'files':[record(p) for p in sorted(packet.rglob('*')) if p.is_file() and p.name not in ['receipt.json','README.md']]
}
write('receipt.json',receipt)
print(json.dumps({'packet':str(packet),'wholeInstructions':whole,'overheadPercent':receipt['diagnosticVersusWholeOnlyControl']['overheadPercent'],'snapshots':len(snapshots),'nonzeroCategories':len(rows),'archiveBytes':(packet/'artifacts.tar.gz').stat().st_size},indent=2))
