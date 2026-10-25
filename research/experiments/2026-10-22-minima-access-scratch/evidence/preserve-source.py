#!/usr/bin/env python3
"""Freeze only changed current-round source files and selectable patches; no checkout."""
from pathlib import Path
import json,hashlib,subprocess
ROOT=Path('/srv/shared/code/icrustmem');OUT=Path(__file__).resolve().parent/'source';OUT.mkdir(exist_ok=True)
BASE='93b6d77850525397e86e87f163867580cfe948a9'
COMMITS={'combined':'8f8ea9d8d919ca0337fffc9d7efccd0c5a58ad5e','selected-main':'614c714fa372e48132ecf85006ccd43f056f3110','workspace-inline':'5a094713fe4a85cfc6c0fa4caedc15edb30e9e5e','workspace-stack':'dbc487d1b6e4a478f6353d0a5f65b6358090999f'}
def git(*args):return subprocess.check_output(['git',*args],cwd=ROOT)
records={}
for label,commit in COMMITS.items():
 assert git('rev-parse',commit).decode().strip()==commit
 patch=git('diff','--binary',BASE,commit,'--','ver1','bench');(OUT/(label+'.patch')).write_bytes(patch);files=[]
 for name in git('diff','--name-only',BASE,commit,'--','ver1','bench').decode().splitlines():
  p=Path(name);assert p.parts[0] in ['ver1','bench'] and p.name!='game_of_compute_and_memory.md'
  saved=subprocess.run(['git','show',commit+':'+name],cwd=ROOT,capture_output=True)
  if saved.returncode:files.append({'path':name,'deleted':True});continue
  data=saved.stdout;target=OUT/label/p;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
  files.append({'path':name,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()})
 records[label]={'commit':commit,'patchSha256':hashlib.sha256(patch).hexdigest(),'patchBytes':len(patch),'files':files}
report={'format':'minima-access-changed-source-v1','baseCommit':BASE,'compiledBaselineCommit':'6ad75439e82e4ccddcc25c35adce5fc56fc77bae','commits':records,'scope':'Changed source files and binary-safe patches against93b6d778 only. No historical baseline source/archive, full research checkout, compiler cache or worktree copy. Base code is unchanged from compiled6ad75439; prior packet is separately hash-referenced.'}
(OUT/'source-pins.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({'status':'PASS','commits':len(records),'files':sum(len(v['files']) for v in records.values()),'patchBytes':sum(v['patchBytes'] for v in records.values())}))
