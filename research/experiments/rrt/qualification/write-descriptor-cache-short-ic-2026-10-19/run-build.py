from pathlib import Path
import datetime,hashlib,json,os,subprocess,time
root=Path.cwd()
out=Path('/srv/shared/code/icrustmem/rrt/tmp/perf-round2/phase7-fourcans-descriptor-cache')
command=['python3','ver1/research/experiments/provisional-interface/build-screen.py','--manifest-path','rrt/bench/fourcans/Cargo.toml','--package','rrt-fourcans-canister','--name','rrt-fourcans-canister','--locked','--offline','--out-dir',str(out),'--frozen-interface',str(out/'frozen-interface.json'),'--source-root',str(root)]
launch={'cwd':str(root),'command':command,'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'environment':{k:os.environ.get(k) for k in ['CARGO_UNSTABLE_CHECKSUM_FRESHNESS','CARGO_BUILD_FINGERPRINT','CARGO_BUILD_JOBS','CARGO_TARGET_DIR','CARGO_TERM_VERBOSE','RUSTUP_HOME','CARGO_HOME']}}
(out/'build-launch.json').write_text(json.dumps(launch,indent=2)+'\n')
start=time.monotonic()
with (out/'build.log').open('wb') as log:
    status=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT).returncode
review=json.loads((out/'interface-review.json').read_text())
changed=[p for p,h in review['all_candidate_source_sha256'].items() if hashlib.sha256((root/p).read_bytes()).hexdigest()!=h]
receipt={'wall_seconds':time.monotonic()-start,'returncode':status,'source_unchanged':not changed,'changed_files':changed,'finished_at':datetime.datetime.now(datetime.timezone.utc).isoformat()}
(out/'build-wall-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps(receipt))
raise SystemExit(status or bool(changed))
