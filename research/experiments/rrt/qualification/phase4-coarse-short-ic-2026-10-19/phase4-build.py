from pathlib import Path
import datetime
import gzip
import hashlib
import json
import os
import subprocess
import time
import tomllib

base=Path(__file__).resolve().parent
repo=base.parents[2]
source=base/'phase4-source'
output=base/'phase4-canonical'
output.mkdir(exist_ok=True)
env=os.environ.copy()
compiler=(repo/'ver1/.rustup/toolchains/nightly-2026-10-15-x86_64-unknown-linux-gnu/bin').resolve()
env.update(CARGO_HOME=str((repo/'ver1/.cargo-home').resolve()),RUSTUP_HOME=str((repo/'ver1/.rustup').resolve()),CARGO_TARGET_DIR=str(repo/'rrt/tmp/native-fourcans-target'),CARGO_BUILD_JOBS='16',CARGO_INCREMENTAL='0',CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true',CARGO_BUILD_FINGERPRINT='content',CARGO_TERM_VERBOSE='true',RUSTC=str(compiler/'rustc'),RUSTDOC=str(compiler/'rustdoc'),PATH=str(compiler)+os.pathsep+env['PATH'])
# Both added path dependencies already exist in each frozen lockfile. Add only
# those two edges; avoid resolving/downloading unused target-specific packages.
lock_deltas={}
for workspace in ['rrt','ver1']:
    name=workspace+'/Cargo.lock'
    before=subprocess.check_output(['git','show','HEAD:'+name],cwd=source,text=True)
    after=before
    for package,dependency in [('cdk-rsx-executor','cdk-rsx-store'),('cdk-rsx-store','cdk-rsx-sys')]:
        marker='[[package]]\nname = "'+package+'"\nversion = "0.1.0"\ndependencies = [\n'
        assert after.count(marker)==1
        start=after.index(marker)+len(marker)
        end=after.index(']\n',start)
        lines=after[start:end].splitlines()
        assert ' "'+dependency+'",' not in lines
        lines=sorted(lines+[' "'+dependency+'",'])
        after=after[:start]+'\n'.join(lines)+'\n'+after[end:]
    old=tomllib.loads(before);new=tomllib.loads(after)
    assert len(old['package'])==len(new['package'])
    delta=[{'before':a,'after':b} for a,b in zip(old['package'],new['package']) if a!=b]
    assert {x['before']['name'] for x in delta}=={'cdk-rsx-executor','cdk-rsx-store'}
    (source/name).write_text(after)
    lock_deltas[name]=delta
(output/'diagnostic-lock-delta.json').write_text(json.dumps(lock_deltas,indent=2)+'\n')
for workspace in ['rrt', 'ver1']:
    metadata=[str(compiler/'cargo'),'metadata','--manifest-path',workspace+'/Cargo.toml','--format-version','1','--no-deps','--locked']
    with (output/(workspace+'-metadata.log')).open('w') as log:
        subprocess.run(metadata,cwd=source,env=env,stdout=subprocess.DEVNULL,stderr=log,check=True)

def inputs():
    rows={}
    for folder in ['ver1/crates','ver1/tools','rrt/crates','rrt/bench/fourcans']:
        for p in (source/folder).rglob('*'):
            if p.is_file() and p.suffix in {'.rs','.toml','.lock','.json','.did','.sh','.py','.md'} and not any(x in p.relative_to(source/folder).parts for x in ['target','__pycache__','tmp']):
                rows[str(p.relative_to(source))]=p.read_text()
    for name in ['ver1/Cargo.toml','ver1/Cargo.lock','ver1/rust-toolchain.toml','ver1/.cargo/config.toml','rrt/Cargo.toml','rrt/Cargo.lock']:
        rows[name]=(source/name).read_text()
    return rows

before=inputs()
snapshot=gzip.compress(json.dumps(before,sort_keys=True).encode(),mtime=0)
(output/'source.json.gz').write_bytes(snapshot)
hashes={p:hashlib.sha256(s.encode()).hexdigest() for p,s in before.items()}
(output/'source-before.json').write_text(json.dumps(hashes,indent=2)+'\n')
command=['python3','ver1/tools/build-app.py','--manifest-path','rrt/bench/fourcans/Cargo.toml','--package','rrt-fourcans-canister','--locked','--features','instruction-profile','--out-dir',str(output)]
launch={'command':command,'baselineRevision':'e44b8efd0db109258149be613454cd68f2e127ad','diagnosticPatchReceipt':'../phase4-patch-receipt.json','environment':{k:env[k] for k in ['CARGO_HOME','RUSTUP_HOME','CARGO_TARGET_DIR','CARGO_BUILD_JOBS','CARGO_INCREMENTAL','CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT','RUSTC']},'sourceFiles':len(hashes),'sourceSnapshotSha256':hashlib.sha256(snapshot).hexdigest(),'startedAt':datetime.datetime.now(datetime.timezone.utc).isoformat()}
(output/'build-launch.json').write_text(json.dumps(launch,indent=2)+'\n')
started=time.monotonic()
with (output/'build.log').open('w') as log:
    result=subprocess.run(command,cwd=source,env=env,stdout=log,stderr=subprocess.STDOUT)
after=inputs()
changed=[p for p in before.keys()|after.keys() if before.get(p)!=after.get(p)]
launch.update(returncode=result.returncode,hostBuildSeconds=time.monotonic()-started,source_unchanged_during_build=not changed,finishedAt=datetime.datetime.now(datetime.timezone.utc).isoformat())
(output/'build-launch.json').write_text(json.dumps(launch,indent=2)+'\n')
assert not changed,changed
result.check_returncode()
wasm=output/'rrt-fourcans-canister.wasm'
receipt={'source_files':hashes,'source_file_count':len(hashes),'source_unchanged_during_build':True,'source_sha256':hashlib.sha256(json.dumps(hashes,sort_keys=True,separators=(',',':')).encode()).hexdigest(),'source_snapshot_sha256':hashlib.sha256(snapshot).hexdigest(),'artifact':{'path':str(wasm),'bytes':wasm.stat().st_size,'sha256':hashlib.sha256(wasm.read_bytes()).hexdigest()},'features':['instruction-profile'],'baseline':'Exact adopted phase-four e44 production plus diagnostic-only coarse synchronous probes/query context/snapshot. No optimization candidates. Canonical current interface freshly generated.'}
(output/'source-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps({k:v for k,v in launch.items() if k!='environment'},indent=2),flush=True)
