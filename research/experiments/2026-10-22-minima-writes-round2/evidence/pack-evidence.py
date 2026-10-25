#!/usr/bin/env python3
"""R2 adaptation of the prior compact packet helper; explicit roots only."""
import gzip,hashlib,io,json,os,tarfile
from pathlib import Path,PurePosixPath
ROOT=Path('/srv/shared/code/icrustmem')
LOCAL=ROOT/'playground/minima-writes-r2-20261022'
OUT=Path(__file__).resolve().parent
PRIOR=ROOT/'research/experiments/2026-10-22-minima-writes/evidence'
PRIOR_SHA='742efd151ac26e43c58576dd31965dd15ec9526fe22803004b2f313b967cb1bf'
VARIANTS=['writes','writes-reject','core','core-reject','papers','papers-io','papers-reject']
LANES={'writes':('result.json',156),'slot':('result.json',8),'core':('results.json',159),'batches':('results.json',48),'operations':('results.json',37),'sketches':('results.json',150),'papers':('result.json',32)}
GROUPS=['engine','filters','sketches','papers','bench','final-native']
OMIT_ENDS=('.raw.wasm','.wasm-tool','.source-archive.json.gz','.debug-sources.json.gz','.source-before.json')
sha=lambda b:hashlib.sha256(b).hexdigest()
records=[];names=set();omissions=[];stats={};traces=executions=0

def allowed(p):
 return p.name!='game_of_compute_and_memory.md' and not any(x in {'tmp','temp','__pycache__','target','node_modules'} or x.startswith('.cdk-') for x in p.parts)
def read(p):
 p=Path(p);assert allowed(p) and p.is_file() and not p.is_symlink(),p
 a=p.stat();data=p.read_bytes();b=p.stat();assert (a.st_size,a.st_mtime_ns)==(b.st_size,b.st_mtime_ns) and len(data)==a.st_size,p
 stats[str(p)]=(b.st_size,b.st_mtime_ns);return data
def load(p):return json.loads(read(p))
def pin(p):
 b=read(p);return {'path':str(p.relative_to(ROOT)),'bytes':len(b),'sha256':sha(b)}
def walk(base):
 assert base.is_dir(),base
 for d,ds,fs in os.walk(base):
  ds[:]=sorted(x for x in ds if allowed(Path(d)/x) and not (Path(d)/x).is_symlink())
  for n in sorted(fs):
   p=Path(d)/n
   if allowed(p) and not p.is_symlink():yield p

def ended(directory):
 x=load(directory/'session/shutdown.json')
 assert x['exitCode']==0 and x.get('signal') is None and x.get('teardownError') is None and x['temporaryDirectoryRemoved'] is True,directory

def preflight(plan):
 prior=load(PRIOR/'verification.json');assert prior['sha256']==PRIOR_SHA
 packet=pin(PRIOR/prior['archive']);assert packet['sha256']==PRIOR_SHA and packet['bytes']==prior['bytes']
 sources=load(OUT/'source/source-pins.json');assert sources['baseCommit']==plan['baselineCommit']
 corrected=load(OUT/'corrected-source/source-pins.json');assert corrected['commits']['selected-main']['commit']==plan['selectedCommit']
 artifacts=[]
 for cohort in plan['cohorts']:
  base=LOCAL/'results'/cohort['path']
  builds=load(base/'builds.json');runs=load(base/'runs.json')
  assert len(builds)==len(cohort['variants']) and all(x['exitCode']==0 for x in builds)
  assert len(runs)==len(cohort['lanes']) and all(x['exitCode']==0 for x in runs)
  for variant in cohort['variants']:
   matches=list((base/variant).glob('*.manifest.json'));assert len(matches)==1
   m=load(matches[0]);assert m['commit']==cohort['commit'] and m['sourceUnchangedDuringBuild'] is True
   row=next(x for x in m['outputs'] if x['path'].endswith('.wasm') and not x['path'].endswith('.raw.wasm'))
   wasm=base/variant/Path(row['path']).name;b=read(wasm)
   assert len(b)==row['bytes'] and sha(b)==row['sha256']==m['wasmSha256']
   artifacts.append({'cohort':cohort['path'],'variant':variant,'commit':m['commit'],'manifest':pin(matches[0]),'installedWasm':pin(wasm)})
  for lane in cohort['lanes']:
   filename,count=LANES[lane];directory=base/(lane+'-run');r=load(directory/filename)
   assert r['status']=='PASS' and len(r['rows'])==count and not (directory/'failure.json').exists(),directory
   ended(directory)
 baseline=LOCAL/'results/slot-baseline-v2';r=load(baseline/'result.json');assert r['status']=='PASS' and len(r['rows'])==8;ended(baseline)
 for rel in plan['requiredPassFiles']:
  v=load(LOCAL/rel);assert v['status']=='PASS',rel
 for rel in plan['selectedCommitFiles']:
  v=load(LOCAL/rel);assert v.get('selectedCommit',v.get('candidateSource',v.get('mainCommit',v.get('sourceCommit'))))==plan['selectedCommit'],rel
 report=LOCAL/'results/papers/report';freeze=load(report/'freeze.json');assert freeze['rendererStatus']=='PASS' and freeze['selectedCommit']==plan['selectedCommit']
 for row in freeze['files']:
  data=read(report/row['name']);assert len(data)==row['bytes'] and sha(data)==row['sha256'],row['name']
 review=load(LOCAL/'results/sketches/report-review.json')
 assert review['status']=='PASS' and review['selectedCommit']==plan['selectedCommit'] and not review['remainingReportBlockers'],review['status']
 return {'priorPacket':packet,'priorVerification':pin(PRIOR/'verification.json'),'artifacts':artifacts,'finalReportFreeze':pin(report/'freeze.json'),'finalReportReview':pin(LOCAL/'results/sketches/report-review.json')}

def add(tar,name,data):
 p=PurePosixPath(name);assert not p.is_absolute() and '..' not in p.parts and str(p)==name and name not in names,name
 info=tarfile.TarInfo(name);info.size=len(data);info.mtime=0;info.mode=0o644
 tar.addfile(info,io.BytesIO(data));names.add(name);records.append({'path':name,'bytes':len(data),'sha256':sha(data)})

def include(tar,p,name):
 global traces,executions
 if p.name=='pocket-ic':
  omissions.append({'path':str(p.relative_to(ROOT)),'reason':'PocketIC server executable excluded without opening it; server identity is in saved session receipts.'});return
 if p.name.endswith(OMIT_ENDS):
  omissions.append({'path':str(p.relative_to(ROOT)),'reason':'Raw/debug/source/build-tool wrapper excluded. Canonical manifest and build/origin/source receipts retain its original byte and SHA pins where recorded.'});return
 if p.name=='trace.json.gz':
  compressed=read(p);raw=gzip.decompress(compressed);trace=json.loads(raw);receipt=load(p.with_name('receipt.json'))
  assert (sha(compressed),sha(raw),len(compressed),len(raw))==(receipt['gzipSha256'],receipt['rawSha256'],receipt['gzipBytes'],receipt['rawBytes']),p
  modules=trace.pop('modules',None)
  payload={'format':'minima-derived-trace-v1','original':str(p),'gzipSha256':sha(compressed),'rawSha256':sha(raw),'omittedModuleKeys':sorted(modules) if isinstance(modules,dict) else [],'trace':trace}
  data=json.dumps(payload,separators=(',',':'),ensure_ascii=False,allow_nan=False).encode();assert json.loads(data)['trace']==trace
  add(tar,name.removesuffix('trace.json.gz')+'trace-without-modules.json',data)
  traces+=1;executions+=len(trace.get('executions',[]))
  omissions.append({'path':str(p.relative_to(ROOT)),'bytes':len(compressed),'sha256':sha(compressed),'rawSha256':sha(raw),'reason':'Only top-level modules omitted; every other parsed JSON value retained.'})
 else:add(tar,name,read(p))

def main():
 plan=load(OUT/'plan.json');assert plan['freezeAuthorized'] is True
 checked=preflight(plan)
 readme=('Minima write round two compact evidence packet\n\n'+plan['scope']+'\n\nSelected source: '+plan['selectedCommit']+'\nPrior qualified baseline: '+plan['baselineCommit']+'\nPrior dependency/raw-control packet SHA256: '+PRIOR_SHA+'\n\nStored members preserve exact bytes except derived trace JSON, which omits only top-level repeated modules. The original gzip/raw trace hashes and receipts remain. Installed Wasm is included; raw/debug Wasm, source/debug wrappers, compiler/dependency caches, server binaries and temporary servers are excluded. This packet is raw measurements/artifacts/review evidence with prior-packet references; it is not a self-contained compiler/server environment. Verification streams stored members without extracting files to disk or executing payloads.\n').encode()
 archive=OUT/'minima-writes-round2-2026-10-22.tar.xz'
 assert not archive.exists()
 with tarfile.open(archive,'w:xz',preset=6) as tar:
  add(tar,'README.txt',readme)
  add(tar,'references/prior-packet.json',json.dumps(checked,indent=2).encode()+b'\n')
  for cohort in plan['cohorts']:
   base=LOCAL/'results'/cohort['path']
   # Explicit cohort roots include only selected artifact and completed run directories.
   for sub in cohort['variants']+[x+'-run' for x in cohort['lanes']]:
    for p in walk(base/sub):include(tar,p,'results/'+cohort['path']+'/'+str(p.relative_to(base)))
   for p in sorted(base.iterdir()):
    if p.is_file() and allowed(p):include(tar,p,'results/'+cohort['path']+'/'+p.name)
  for p in walk(LOCAL/'results/slot-baseline-v2'):include(tar,p,'results/slot-baseline-v2/'+str(p.relative_to(LOCAL/'results/slot-baseline-v2')))
  for group in GROUPS+plan.get('extraResultGroups',[]):
   base=LOCAL/'results'/group
   for p in walk(base):include(tar,p,'local/results/'+group+'/'+str(p.relative_to(base)))
  for p in walk(OUT/'source'):include(tar,p,'source/'+str(p.relative_to(OUT/'source')))
  for rel in plan.get('extraResultFiles',[]):
   include(tar,LOCAL/rel,'local/'+rel)
  for rel in ['run-final.py']+plan.get('extraLocalTools',[]):
   include(tar,LOCAL/rel,'local/'+rel)
  for name in ['pack-evidence.py','preserve-source.py','preserve-corrected-source.py','verify-evidence.py','plan.json']:
   include(tar,OUT/name,'tools/packaging/'+name)
  if (OUT/'corrected-source').exists():
   for p in walk(OUT/'corrected-source'):include(tar,p,'corrected-source/'+str(p.relative_to(OUT/'corrected-source')))
 for filename,signature in stats.items():
  st=Path(filename).stat();assert (st.st_size,st.st_mtime_ns)==signature,filename
 expected={r['path']:r for r in records};seen=set()
 with tarfile.open(archive,'r:xz') as tar:
  for member in tar:
   assert member.isfile() and member.name in expected and member.name not in seen
   data=tar.extractfile(member).read();row=expected[member.name]
   assert len(data)==row['bytes'] and sha(data)==row['sha256'];seen.add(member.name)
 assert seen==set(expected)
 (OUT/'members.json').write_text(json.dumps(records,indent=2)+'\n')
 (OUT/'omissions.json').write_text(json.dumps(omissions,indent=2)+'\n')
 receipt={'status':'PASS_STORED_MEMBER_HASHES','archive':archive.name,'bytes':archive.stat().st_size,'sha256':sha(archive.read_bytes()),'members':len(records),'derivedTraces':traces,'executionRecords':executions,'selectedCommit':plan['selectedCommit'],'baselineCommit':plan['baselineCommit'],'cohorts':plan['cohorts'],'priorPacket':checked['priorPacket'],'scope':plan['scope'],'verification':'Every stored member streamed and SHA256 checked; no extraction to disk or payload execution. Inputs stable by size/mtime around reads and through packing. Exclusions explicit in omissions.json.'}
 receipt['membersManifest']={'bytes':(OUT/'members.json').stat().st_size,'sha256':sha((OUT/'members.json').read_bytes())}
 receipt['omissionsManifest']={'bytes':(OUT/'omissions.json').stat().st_size,'sha256':sha((OUT/'omissions.json').read_bytes())}
 (OUT/'verification.json').write_text(json.dumps(receipt,indent=2)+'\n')
 (OUT/'SHA256SUMS').write_text(''.join(sha(p.read_bytes())+'  '+p.name+'\n' for p in [archive,OUT/'members.json',OUT/'omissions.json',OUT/'verification.json',OUT/'pack-evidence.py',OUT/'verify-evidence.py',OUT/'preserve-source.py',OUT/'preserve-corrected-source.py',OUT/'plan.json']))
 print(json.dumps(receipt),flush=True)
if __name__=='__main__':main()
