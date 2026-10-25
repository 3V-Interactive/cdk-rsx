#!/usr/bin/env python3
"""Small R2 adaptation of the prior packet's exact changed-source capsule."""
import hashlib,json,subprocess
from pathlib import Path
ROOT=Path('/srv/shared/code/icrustmem')
OUT=Path(__file__).resolve().parent/'source'
BASE='2512e70ea26cf466d612e3302151fc38eafeec0d'
COMMITS={'final-main':'5f53f02f101d74ec966917430b11f71dc2406dad','candidate':'14c503b244b062eb16d2497cd852af9b393aa663'}
SCOPES=['ver1/crates/cdk-rsx-engine-minima','ver1/crates/cdk-rsx-collections-minima','bench/minima','bench/minima-papers','bench/minima-writes','docs/minima.md']
sha=lambda b:hashlib.sha256(b).hexdigest()
def git(*args):return subprocess.check_output(['git',*args],cwd=ROOT)
def main():
 OUT.mkdir(exist_ok=False)
 proof={'status':'PASS_PINNED_GIT_SOURCE_CAPSULE','baseCommit':BASE,'commits':{},'scope':'Git objects only: exact patches for scoped code/fixtures/docs, changed-file bytes, SHA256/Git-blob pins for every scoped tracked file. Unchanged source is pinned to the prior V3 commit and referenced prior packet. No protected draft or current uncommitted documentation read; no compiler/server/dependency reconstruction.'}
 for label,commit in COMMITS.items():
  changed=git('diff','--name-only',BASE,commit,'--',*SCOPES).decode().splitlines()
  names=git('ls-tree','-r','--name-only',commit,'--',*SCOPES).decode().splitlines()
  records=[];patch=git('diff','--binary','--full-index',BASE,commit,'--',*SCOPES)
  target=OUT/(label+'-vs-v3.patch');target.write_bytes(patch)
  for path in names:
   assert Path(path).name!='game_of_compute_and_memory.md'
   data=git('show',commit+':'+path);blob=git('rev-parse',commit+':'+path).decode().strip()
   row={'path':path,'bytes':len(data),'sha256':sha(data),'gitBlob':blob,'changedFromV3':path in changed}
   if path in changed:
    stored=OUT/label/path;stored.parent.mkdir(parents=True,exist_ok=True);stored.write_bytes(data);row['storedPath']=str(stored.relative_to(OUT))
   else:
    assert blob==git('rev-parse',BASE+':'+path).decode().strip()
   records.append(row)
  proof['commits'][label]={'commit':commit,'patch':{'path':target.name,'bytes':len(patch),'sha256':sha(patch)},'scopedTrees':{s:git('rev-parse',commit+':'+s).decode().strip() for s in SCOPES},'changedFiles':len(changed),'files':records}
 (OUT/'source-pins.json').write_text(json.dumps(proof,indent=2)+'\n')
 print(json.dumps({'status':proof['status'],'files':{k:len(v['files']) for k,v in proof['commits'].items()},'changedFiles':{k:v['changedFiles'] for k,v in proof['commits'].items()}}))
if __name__=='__main__':main()
