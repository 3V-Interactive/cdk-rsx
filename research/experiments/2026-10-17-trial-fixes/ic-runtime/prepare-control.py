#!/usr/bin/env python3
"""Run only after root's source freeze. Never copy caches/targets/toolchains."""
from pathlib import Path
import subprocess,hashlib,json,shutil
repo=Path('/srv/shared/code/icrustmem')
lane=Path(__file__).resolve().parent
snapshot=repo/'research/artifacts/2026-10-17-trial-fixes/ic-control/source-snapshot'
assert not snapshot.exists(),'preserve any existing source snapshot rather than overwrite it'
paths=subprocess.check_output(['git','ls-files','-co','--exclude-standard','ver1'],cwd=repo,text=True).splitlines()
records=[]
for rel in sorted(set(paths)):
    src=repo/rel
    if not src.is_file():continue
    p=Path(rel)
    if p.suffix not in {'.rs','.toml','.lock','.md','.sh','.py','.wat','.did'}:continue
    if len(p.parts)>1 and p.parts[1]=='design':continue
    dst=snapshot/rel;dst.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(src,dst)
    records.append({'path':rel,'sha256':hashlib.sha256(src.read_bytes()).hexdigest(),'bytes':src.stat().st_size})
old=subprocess.check_output(['git','show','976a31e317b35953af70900d293b7ef6d938d47f:ver1/crates/cdk-rsx-store/src/object.rs'],cwd=repo)
object_rel='ver1/crates/cdk-rsx-store/src/object.rs'
current=(repo/object_rel).read_bytes();(snapshot/object_rel).write_bytes(old)
(lane/'old-object.rs').write_bytes(old)
(lane/'object-only.patch').write_text(subprocess.check_output(['git','diff','976a31e317b35953af70900d293b7ef6d938d47f','--',object_rel],cwd=repo,text=True))
other=[]
for r in records:
    if r['path']!=object_rel and (snapshot/r['path']).read_bytes()!=(repo/r['path']).read_bytes():other.append(r['path'])
assert not other
manifest={'sdk_head':subprocess.check_output(['git','rev-parse','HEAD'],cwd=repo,text=True).strip(),'current_source_files':records,'snapshot':str(snapshot),'only_source_delta':object_rel,'old_object_sha256':hashlib.sha256(old).hexdigest(),'current_object_sha256':hashlib.sha256(current).hexdigest(),'non_object_source_differences':other}
(lane/'sdk-source-freeze.json').write_text(json.dumps(manifest,indent=2)+'\n')
# Same package/library and identical Rust source; only dependency addresses change.
control=lane/'control-probe';assert not control.exists()
shutil.copytree(lane/'probe',control)
text=(control/'Cargo.toml').read_text()
for name in ['cdk-rsx','cdk-rsx-store','cdk-rsx-collections']:
    text=text.replace(f'../../../../../ver1/crates/{name}',str(snapshot/'ver1/crates'/name))
(control/'Cargo.toml').write_text(text)
print(json.dumps({'files':len(records),'bytes':sum(v['bytes'] for v in records),'only_delta':object_rel,'control_probe':str(control)},indent=2))
