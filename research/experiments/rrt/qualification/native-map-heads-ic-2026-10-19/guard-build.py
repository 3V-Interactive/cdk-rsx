from pathlib import Path
import datetime,hashlib,json,os,subprocess,time
root=Path.cwd();out=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round2/native-map-ic-clear-build')
metadata=json.loads((out/'source.json').read_text())
command=['python3','ver1/tools/build-app.py','--manifest-path','ver1/canisters/native-map-screen/Cargo.toml','--package','native-map-screen-canister','--name','native-map-screen-canister','--locked','--offline','--out-dir',str(out)]
launch={'command':command,'cwd':str(root),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'environment':{k:os.environ.get(k) for k in ['CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT','CARGO_TARGET_DIR','CARGO_BUILD_JOBS','CARGO_TERM_VERBOSE']}}
(out/'build-launch.json').write_text(json.dumps(launch,indent=2)+'\n');start=time.monotonic()
with (out/'build.log').open('wb') as log: status=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT).returncode
changed=[x['path'] for x in metadata['files'] if hashlib.sha256((root/x['path']).read_bytes()).hexdigest()!=x['sha256']]
wasm=out/'native-map-screen-canister.wasm'
receipt={'source_snapshot_sha256':metadata['snapshot_sha256'],'source_unchanged_during_build':not changed,'source_files':len(metadata['files']),'changed_files':changed,'compiled_source':metadata['git'],'wasm_sha256':hashlib.sha256(wasm.read_bytes()).hexdigest() if wasm.exists() else None,'wall_seconds':time.monotonic()-start,'returncode':status,'finished_at':datetime.datetime.now(datetime.timezone.utc).isoformat()}
(out/'source-build-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt));raise SystemExit(status or bool(changed))
