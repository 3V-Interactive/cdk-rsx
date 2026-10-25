#!/usr/bin/env python3
"""Verify the stable first-read packet offline using only Python's stdlib.

No compiler, IC executable, canister, network request or external dependency is
used. Source audit wrappers validate all selected graph paths and charge ledgers.
"""
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import subprocess
import sys
import tarfile
import tempfile

def require(x, text):
    if not x: raise ValueError(text)
def digest(data): return hashlib.sha256(data).hexdigest()
packet=Path(sys.argv[1]) if len(sys.argv)>1 else Path(__file__).with_name('evidence.tar.xz')
with tarfile.open(packet,'r:xz') as archive:
    entries={}
    for member in archive.getmembers():
        p=PurePosixPath(member.name)
        require(member.isfile() and not p.is_absolute() and '..' not in p.parts and member.name not in entries,'unsafe or duplicate archive member')
        entries[member.name]=archive.extractfile(member).read()
manifest=json.loads(entries['manifest.json'])
require(manifest['format']=='stable-first-read-evidence-v1','unsupported packet')
expected={x['path']:x for x in manifest['files']}
require(set(entries)==set(expected)|{'manifest.json'},'unlisted or missing packet member')
for name,row in expected.items():
    data=entries[name]
    require(len(data)==row['bytes'] and digest(data)==row['sha256'],'file hash/size differs: '+name)
require(not any(Path(n).name=='pocket-ic' or '/target/' in n for n in entries),'binary/build cache included')
require(digest(entries['artifacts/packed-v5/probe.wasm'])==manifest['qualifiedArtifacts']['singleTree'],'single-tree Wasm pin differs')
require(digest(entries['forest/artifacts/packed-forest-v1/probe.wasm'])==manifest['qualifiedArtifacts']['forest'],'forest Wasm pin differs')
before_v5=json.loads(entries['audit-v5.json']);before_forest=json.loads(entries['forest/audit.json'])
with tempfile.TemporaryDirectory(prefix='stable-read-offline-') as temporary:
    root=Path(temporary)
    for name,data in entries.items():
        target=root/Path(name);target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
    env=dict(os.environ,STABLE_READ_RESULTS=str(root),STABLE_FOREST_RESULTS=str(root/'forest'))
    runs=[]
    for script,arg in [('archive-tools/audit-single-tree.py','v5'),('archive-tools/audit-forest.py','ten-trees-v2')]:
        completed=subprocess.run([sys.executable,str(root/script),arg],env=env,cwd=root,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
        require(completed.returncode==0,script+' failed:\n'+completed.stdout+completed.stderr)
        runs.append(json.loads(completed.stdout.strip().splitlines()[-1]))
    after_v5=json.loads((root/'audit-v5.json').read_text())
    after_forest=json.loads((root/'forest/audit.json').read_text())
    for before,after,fields in [(before_v5,after_v5,['artifactSha256','traces','executions','profiles','treePathChecks']),
                                (before_forest,after_forest,['artifactSha256','traces','executions','profiles','lookupPathChecks','populatedNodeBytes','heapCapacityBytes'])]:
        require(before['status']==after['status']=='PASS','recorded/rerun audit failed')
        for field in fields:require(before[field]==after[field],'offline audit differs: '+field)
    # Preserve the valid first capture that failed only in host reporting.
    import gzip
    failed=json.loads(gzip.decompress(entries['forest/ten-trees-v1/traces/ten-distant-profile/trace.json.gz']))
    row=failed['executions'][0];ledger=row['instruction_profile']['ledger']
    require(row['module_hash']==manifest['qualifiedArtifacts']['forest'] and int(row['instructions'])==321710,'first host-assertion capture differs')
    require(int(ledger['heap_page_instructions'])==160000 and int(ledger['stable_page_instructions'])==0 and ledger['reconciled'],'first capture ledger differs')
    require((321710-160000)//10==16171,'primary arithmetic differs')
report={'status':'PASS','packetSha256':digest(packet.read_bytes()),'files':len(expected),
        'qualifiedTraces':before_v5['traces']+before_forest['traces'],
        'qualifiedExecutions':before_v5['executions']+before_forest['executions'],
        'qualifiedProfiles':before_v5['profiles']+before_forest['profiles'],
        'singleTreePathChecks':before_v5['treePathChecks'],'forestLookupPathChecks':before_forest['lookupPathChecks'],
        'primaryTotalInstructions':321710,'primaryMeasuredHeapFee':160000,'primaryAMORTIZEDPerLookup':16171,
        'serverBinaryVerification':'Executable intentionally omitted. Archive checks exact trace/receipt SHA256 pins; original live audits verified executable bytes.',
        'scope':'Offline integrity, source/graph/path/result and complete charge-ledger audit. No independent IC/compiler build.'}
print(json.dumps(report,indent=2))
