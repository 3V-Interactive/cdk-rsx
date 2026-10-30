from pathlib import Path
import gzip,hashlib,json,shutil,tarfile
root=Path('/srv/shared/code/newstack/research/experiments/2026-10-29-tripwire-compact/methods-100')
storage=Path('/dev/shm/twm100-20261029')

def digest(path):
 raw=path.read_bytes();return {'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest()}
def copy(source,destination):
 destination.parent.mkdir(parents=True,exist_ok=True)
 shutil.copyfile(source,destination)
 return {'originalPath':str(source),'archivedPath':str(destination.relative_to(root)),**digest(destination)}
def save(name,value):(root/name).write_text(json.dumps(value,indent=2)+'\n')
# Remove only our temporary convenience links. Durable docs use relative files.
for name in ['artifacts','captures','official-sizes','WAT','build-logs']:
 path=root/name
 if path.is_symlink():
  assert str(path.resolve()).startswith(str(storage)+'/')
  path.unlink()
for name in ['native-candidates-tests.log','native-facade-tests.log','native-facade-doctests.log']:
 path=root.parent/'macro-codegen'/name
 if path.is_symlink():
  source=path.resolve();assert str(source).startswith(str(storage)+'/')
  path.unlink();shutil.copyfile(source,path)
(root/'.gitignore').write_text('__pycache__/\n*.pyc\n')

artifacts=[]
for label in ['compact-0','compact-1','compact-10','compact-100','old-100','sizing-100','cold-error-100','control-init-100','best-100']:
 directory=storage/'artifacts'/label
 files=[{'originalPath':str(path),**digest(path)} for path in sorted(directory.iterdir()) if path.is_file()]
 artifacts.append({'label':label,'originalDirectory':str(directory),'files':files})
save('artifact-locations.json',{'scope':'Original ignored local artifacts and exact hashes; no executables or Wasm are duplicated into durable evidence. Selected best source/receipt bytes are preserved separately.','cohorts':artifacts})
source_copies=[]
for suffix in ['.manifest.json','.build.json','.source-archive.json.gz','.source-before.json','.metadata.json.gz','.inspect.json','.memory.json','.policies.json','.raw.policies.json','.toolchain.txt','.SHA256SUMS']:
 name='tripwire_methods'+suffix
 source_copies.append(copy(storage/'artifacts/best-100'/name,root/'best-source'/name))
source_copies.append(copy(Path('/srv/shared/code/newstack/playground/tripwire-compact-20261029/methods/bench/protocols/tripwire-methods/build.rs'),root/'best-source/fixture-build.rs'))
for label in [row['label'] for row in artifacts]:
 source_copies.append(copy(storage/'layouts'/f'{label}.json',root/'layouts'/f'{label}.json'))
for directory in [storage/'size-report',storage/'size-report-best']:
 for path in sorted(directory.iterdir()):
  if path.name.endswith('.sections.txt'):
   source_copies.append(copy(path,root/'official-sections'/path.name))
  elif path.name.startswith(('compact-100-','best-100-')) and path.name.endswith('.wat.gz'):
   source_copies.append(copy(path,root/'representative-wat'/path.name))
save('source-archive-index.json',source_copies)

trace_index=[]
for label in ['compact-100','best-100']:
 original=storage/'smoke'/label
 archive=root/f'{label}-traces.tar.gz'
 with tarfile.open(archive,'w:gz',compresslevel=9) as packed:
  for path in sorted((original/'traces').rglob('*')):
   if path.is_file():
    assert not path.is_symlink()
    packed.add(path,arcname=str(path.relative_to(original)),recursive=False)
 for path in sorted((original/'traces').glob('*/receipt.json')):
  receipt=json.loads(path.read_text());trace=path.with_name('trace.json.gz');compressed=trace.read_bytes();raw=gzip.decompress(compressed)
  assert hashlib.sha256(compressed).hexdigest()==receipt['gzipSha256']
  assert hashlib.sha256(raw).hexdigest()==receipt['rawSha256']
  assert len(compressed)==receipt['gzipBytes'] and len(raw)==receipt['rawBytes']
  trace_index.append({'cohort':label,'archive':archive.name,'member':str(trace.relative_to(original)),'receiptMember':str(path.relative_to(original)),'originalPath':str(trace),'rawSha256':receipt['rawSha256'],'gzipSha256':receipt['gzipSha256'],'rawBytes':len(raw),'gzipBytes':len(compressed)})
 for name in ['sources.json','session/receipt.json','session/shutdown.json','session/computation-catalog.json']:
  copy(original/name,root/'sessions'/label/name)
save('trace-index.json',{'scope':'Exact compressed complete-update traces and original cycle/instruction/page receipts for baseline and selected best, without server executable copies.','archives':[{'path':f'{label}-traces.tar.gz',**digest(root/f'{label}-traces.tar.gz')} for label in ['compact-100','best-100']],'captures':trace_index})
# Keep small diagnostic logs as regular files; large live artifacts remain indexed.
for path in sorted((storage/'logs').glob('*.log')):
 if path.stat().st_size<=1024*1024:copy(path,root/'logs'/path.name)
assert not any(path.is_symlink() for path in root.rglob('*'))
print(json.dumps({'durableSourceFiles':len(source_copies),'durableTraceCaptures':len(trace_index),'traceArchives':[digest(root/f'{label}-traces.tar.gz') for label in ['compact-100','best-100']]},indent=2))
