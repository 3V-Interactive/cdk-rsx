#!/usr/bin/env python3
"""One-time copy of newly qualified evidence; never rewrites measured inputs."""
import base64
import gzip
import hashlib
import json
from pathlib import Path

BASE=Path('/srv/shared/code/newstack')
RAW=BASE/'playground/private-proximity-20261031'
DEST=BASE/'crypto/research/experiments/2026-10-31-private-proximity'
AUDIT=RAW/'review/actual-audit.json'

def digest(data):return hashlib.sha256(data).hexdigest()
def load(path):return json.loads(path.read_text())
def need(ok,why):
    if not ok:raise ValueError(why)

need(AUDIT.exists() and load(AUDIT)['status']=='PASS','Independent actual audit PASS required')
need(not DEST.exists(),'Evidence destination already exists')
index=[]

def keep(data,name,source=None,compressed=False):
    target=DEST/name
    need(not target.exists(),'Duplicate curated target '+str(name))
    target.parent.mkdir(parents=True,exist_ok=True)
    stored=gzip.compress(data,compresslevel=9,mtime=0) if compressed else data
    target.write_bytes(stored)
    index.append({'stored':str(Path(name)),'bytes':len(stored),'sha256':digest(stored),
                  'uncompressed_bytes':len(data),'uncompressed_sha256':digest(data),
                  'source':str(source) if source else None,'encoding':'gzip' if compressed else 'identity'})

def copy(source,name,compressed=False):keep(source.read_bytes(),name,source,compressed)
def save(value,name):keep((json.dumps(value,indent=2)+'\n').encode(),name)

artifacts={}
full_sources={}
trace_index=[]
for role in ('selected-results','counter-checks'):
    run=RAW/role
    for path in sorted(run.rglob('*')):
        if not path.is_file() or 'traces' in path.relative_to(run).parts or path.name=='pocket-ic':continue
        relative=path.relative_to(run)
        compressed=path.suffix in ('.json','.csv','.jsonl') and path.stat().st_size>200000
        copy(path,Path(role)/(str(relative)+('.gz' if compressed else '')),compressed)
    artifact=load(run/'artifact.json')
    label='primary' if role=='selected-results' else 'structural'
    artifact_dir=Path(artifact['manifestPath']).parent
    manifest=load(Path(artifact['manifestPath']))
    full_sources[label]=manifest['sources']
    need(digest(Path(artifact['wasmPath']).read_bytes())==artifact['wasmSha256'],'Prepared Wasm hash differs')
    need(digest(Path(artifact['manifestPath']).read_bytes())==artifact['manifestSha256'],'Manifest hash differs')
    artifacts[label]=[{'path':str(path),'bytes':path.stat().st_size,'sha256':digest(path.read_bytes())}
                      for path in sorted(artifact_dir.iterdir()) if path.is_file()]
    copy(Path(artifact['wasmPath']),Path('artifacts')/label/'prepared.wasm.gz',True)
    for suffix in ('.manifest.json','.build.json','.origin.json','.wire.json','.wire.codec.mjs',
                   '.wire.runtime.mjs','.memory.json','.policies.json','.toolchain.txt','.SHA256SUMS'):
        path=next(p for p in artifact_dir.iterdir() if p.name.endswith(suffix))
        compressed=path.stat().st_size>200000
        copy(path,Path('artifacts')/label/(path.name+('.gz' if compressed else '')),compressed)
    for path in sorted((run/'traces').rglob('*')):
        if path.is_file():trace_index.append({'role':role,'path':str(path),'relative':str(path.relative_to(run)),
                                             'bytes':path.stat().st_size,'sha256':digest(path.read_bytes())})
    reps=({'byte-probe-0','byte-probe-48','byte-probe-63','byte-probe-64','byte-probe-79','byte-probe-80','byte-probe-95'} |
          ({f'{p}-{s}-n100-s0-body' for p in ('proximity1','proximity2','proximity4','equality8') for s in ('garble','evaluate')} |
           {'proximity1-randomness-n1-s0-body','proximity1-serialize-n1-s0-body','proximity1-parse-n1-s0-body',
            'proximity1-garble-n100-s0-body-setup','proximity1-garble-n100-s0-harness'} if label=='primary' else set()))
    for rep in sorted(reps):
        folder=run/'traces'/rep
        need(folder.is_dir(),'Missing representative '+rep)
        for path in sorted(folder.iterdir()):
            if path.is_file():copy(path,Path(role)/'traces'/rep/path.name)

primary=load(RAW/'selected-results/artifact.json')
manifest_path=Path(primary['manifestPath'])
source_archive=manifest_path.with_name(manifest_path.name.removesuffix('.manifest.json')+'.source-archive.json.gz')
archive=json.loads(gzip.decompress(source_archive.read_bytes()))
for record in archive['files']:
    path=record['path']
    if not (path.startswith(('crypto/algo/private-los/','crypto/bench/private-los/','crypto/bench/private-proximity/')) or path in ('crypto/Cargo.toml','crypto/Cargo.lock')):continue
    data=base64.b64decode(record['contents_base64'])
    need(len(data)==record['bytes'] and digest(data)==record['sha256'],'Corrupt archived source '+path)
    keep(data,Path('source/measured')/path,source_archive)
del archive
archive_path=manifest_path.with_name(manifest_path.name.removesuffix('.manifest.json')+'.debug-sources.json.gz')
archive=json.loads(gzip.decompress(archive_path.read_bytes()))
for record in archive['files']:
    if record['path'].endswith('/out/programs.rs') and '/cdk-rsx-crypto-private-los/' in record['path']:
        data=base64.b64decode(record['contents_base64'])
        need(len(data)==record['bytes'] and digest(data)==record['sha256'],'Corrupt generated program')
        keep(data,'source/generated/programs.rs',archive_path)
del archive
for record in load(RAW/'selected-results/host-receipt.json')['source']['files']:
    path=Path(record['path'])
    need(digest(path.read_bytes())==record['sha256'],'Measured host source changed '+str(path))
    copy(path,Path('source/host')/path.relative_to(BASE))
for path in sorted((RAW/'review').rglob('*')):
    if path.is_file() and '__pycache__' not in path.parts:copy(path,Path('review')/path.relative_to(RAW/'review'))
for path in sorted(RAW.iterdir()):
    if path.is_file() and (path.suffix=='.log' or path.name in ('source-parent.json','plan.json','native-reference-receipt.json')):
        copy(path,path.name)
copy(RAW/'native-reference.json','native-reference.json.gz',True)
receipt=load(RAW/'native-reference-receipt.json')
binary=Path(receipt['binary'])
need(digest(binary.read_bytes())==receipt['binary_sha256'],'Native reference binary no longer matches fresh receipt')
copy(binary,'native/reference-binary.gz',True)
save({'declared_path':str(binary),'sha256':receipt['binary_sha256'],'stored':'native/reference-binary.gz',
      'reference_sha256':receipt['reference_sha256']},'native/binary-mapping.json')
copy(RAW/'report/cost-summary.json','cost-summary.json')
copy(RAW/'report/costs.csv','costs.csv.gz',True)
copy(Path(__file__),'curate_evidence.py')
keep((json.dumps(full_sources,indent=2)+'\n').encode(),'all-source-hashes.json.gz',compressed=True)
save(artifacts,'all-artifact-hashes.json')
keep((json.dumps(trace_index,indent=2)+'\n').encode(),'all-trace-hashes.json.gz',compressed=True)
(DEST/'file-index.json').write_text(json.dumps({'schema':'private-proximity-curated-evidence-v1',
 'raw_root':str(RAW),'scope':'Partial repository snapshot: full measured results/probe bytes, selected source, prepared images and receipts; original full SDK/debug/source archives and most traces remain at recorded raw paths.',
 'files':index},indent=2)+'\n')
print(json.dumps({'status':'PASS','files':len(index),'trace_files_indexed':len(trace_index),'destination':str(DEST)}))
