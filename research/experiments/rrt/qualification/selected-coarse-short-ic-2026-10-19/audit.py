#!/usr/bin/env python3
from pathlib import Path
import gzip,hashlib,io,json,tarfile
HERE=Path(__file__).resolve().parent
sha=lambda b:hashlib.sha256(b).hexdigest()
r=json.loads((HERE/'receipt.json').read_text());blob=(HERE/r['archive']['path']).read_bytes();assert sha(blob)==r['archive']['sha256']
with tarfile.open(fileobj=io.BytesIO(blob),mode='r:gz') as ar:files={m.name:ar.extractfile(m).read() for m in ar.getmembers()}
assert set(files)==set(r['archive']['members'])
for n,b in files.items():assert sha(b)==r['archive']['members'][n]['sha256']
src=json.loads(gzip.decompress(files['build/source-before.json.gz']));frozen=json.loads(files['build/frozen-inputs.json'])['inputs'];assert len(src)==len(frozen)==566
for n,text in src.items():assert sha(text.encode())==frozen[n]
assert sha(src['ver1/crates/cdk-rsx-store/src/instruction_profile.rs'].encode())==r['qualified_profiler_sha256']
d=json.loads(gzip.decompress(files['result.json.gz']));run=d['runs'][0];assert all(run[k]==v for k,v in r['exact_work'].items());m=run['messageInstructions'];assert sum(int(e['instructions']) for e in m['entries'])==int(m['total'])==r['whole_instructions'];assert sum(int(e['count']) for e in m['entries'])==int(m['calls'])==r['returning_entries']
for moment in ['before','after']:
 for c in run['instructionProfile'][moment]:assert int(c['snapshot']['detail']['depth'])==int(c['snapshot']['detail']['overflows'])==0
assert sum(int(c['exclusive']) for c in r['categories'])==r['exclusive_instructions'];assert r['exclusive_instructions']+r['unattributed_instructions']==r['whole_instructions']
for n,h in r['canonical_markers'].items():assert sha(files['canonical/'+n])==h
print(f'PASS {len(files)} archive members, 566 inputs, 16 clean snapshots, exact work/counter closure')
