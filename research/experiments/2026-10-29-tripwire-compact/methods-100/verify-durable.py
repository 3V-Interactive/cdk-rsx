"""Verify preserved source and complete-update traces without live artifacts."""
from pathlib import Path
import base64,gzip,hashlib,json,tarfile
root=Path(__file__).resolve().parent
sha=lambda raw:hashlib.sha256(raw).hexdigest()
load=lambda name:json.loads((root/name).read_text())
for line in (root/'SHA256SUMS').read_text().splitlines():
 expected_hash,name=line.split('  ',1)
 assert sha((root/name).read_bytes())==expected_hash,name
assert not any(path.is_symlink() for path in root.rglob('*'))
manifest=load('best-source/tripwire_methods.manifest.json')
assert manifest['sourceUnchangedDuringBuild'] is True
archive=json.loads(gzip.decompress((root/'best-source/tripwire_methods.source-archive.json.gz').read_bytes()))
assert archive['commit']==manifest['commit']
expected={str(Path(row['path']).relative_to(archive['recorded_build_root'])):row for row in manifest['sources']}
assert len(archive['files'])==len(expected)
for row in archive['files']:
 original=expected[row['path']];raw=base64.b64decode(row['contents_base64'],validate=True)
 assert len(raw)==row['bytes']==original['bytes']
 assert sha(raw)==row['sha256']==original['sha256']
generator=load('summary.json')['generator']
assert sha((root/'best-source/fixture-build.rs').read_bytes())==generator['sha256']
for row in load('source-archive-index.json'):
 raw=(root/row['archivedPath']).read_bytes();assert len(raw)==row['bytes'] and sha(raw)==row['sha256']
trace_index=load('trace-index.json')
for record in trace_index['archives']:
 raw=(root/record['path']).read_bytes();assert len(raw)==record['bytes'] and sha(raw)==record['sha256']
for cohort in ['compact-100','best-100']:
 smoke=load(cohort+'-smoke.json');rows={(row['method'],row['repetition']):row for row in smoke['rows']}
 captures=[row for row in trace_index['captures'] if row['cohort']==cohort];assert len(captures)==56
 with tarfile.open(root/(cohort+'-traces.tar.gz'),'r:gz') as packed:
  for item in captures:
   compressed=packed.extractfile(item['member']).read();raw=gzip.decompress(compressed)
   receipt=json.loads(packed.extractfile(item['receiptMember']).read())
   assert len(raw)==item['rawBytes']==receipt['rawBytes']
   assert len(compressed)==item['gzipBytes']==receipt['gzipBytes']
   assert sha(raw)==item['rawSha256']==receipt['rawSha256']
   assert sha(compressed)==item['gzipSha256']==receipt['gzipSha256']
   method,repetition=receipt['label'].rsplit('-r',1);row=rows[(method,int(repetition))]
   summary=receipt['summary'];replicated=summary['groups']['replicated']
   assert summary['instructionTotalsComplete'] is True and summary['memoryDetailsComplete'] is True
   assert summary['observedExecutions']==1 and replicated['executions']==1
   assert replicated['instructions']==row['instructions']
   assert replicated['pageAccessInstructions']==row['heapPageFees']
   expected_module=next(r['prepared']['sha256'] for r in load('sizes.json')['rows'] if r['label']==cohort)
   assert summary['rows'][0]['moduleHash']==expected_module
print(json.dumps({'status':'PASS','sourceFiles':len(expected),'completeUpdateTraces':112,'generatorSha256':generator['sha256']},indent=2))
