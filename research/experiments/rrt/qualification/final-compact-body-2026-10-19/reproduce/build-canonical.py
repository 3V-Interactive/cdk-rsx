from pathlib import Path
import datetime, gzip, hashlib, json, os, subprocess, time

root = Path.cwd()
base = Path('/srv/shared/code/icrustmem')
control = base/'rrt/tmp/perf-round3/join-results-fourcans-canonical'
out = base/'rrt/tmp/perf-round4/final-compact-body-fourcans-canonical'
out.mkdir(exist_ok=False)
control_manifest = json.loads((control/'frozen-inputs.json').read_text())
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
paths = {p for p in control_manifest['inputs'] if (root/p).is_file()}
for directory in ['ver1/crates', 'ver1/tools', 'rrt/crates', 'rrt/bench/fourcans']:
    paths.update(str(p.relative_to(root)) for p in (root/directory).rglob('*')
                 if p.is_file() and p.suffix in {'.rs','.toml','.lock','.json','.py','.sh'})
paths.update(['ver1/research/experiments/build-parallel/build-parallel.py'])
assert not subprocess.check_output(['git','status','--porcelain'],text=True), 'compiled source must be committed/frozen'

inputs = {p: sha(root/p) for p in sorted(paths)}
frozen = {**control_manifest, 'inputs': inputs}
(out/'frozen-inputs.json').write_text(json.dumps(frozen, indent=2)+'\n')
with gzip.open(out/'source-before.json.gz', 'wt') as f:
    json.dump({p: (root/p).read_text() for p in inputs}, f)
command = ['python3', 'ver1/research/experiments/build-parallel/build-parallel.py',
           '--manifest-path', 'rrt/bench/fourcans/Cargo.toml',
           '--package', 'rrt-fourcans-canister', '--name', 'rrt-fourcans-canister',
           '--locked', '--offline', '--out-dir', str(out/'canonical'),
           '--native-target', str(base/'rrt/tmp/native-chat-target'),
           '--frozen-inputs', str(out/'frozen-inputs.json'), '--source-root', str(root),
           '--evidence', str(out/'stages')]
launch = {'command': command, 'cwd': str(root),
          'source': subprocess.check_output(['git','rev-parse','HEAD'], text=True).strip(),
          'body_runtime': ['7e7f9601','584133b4','44babe7b'], 'compact_runtime': ['bb14','af0'], 'final_source': '623f8d6b9ef538bf9663b2638b386f5bee713348', 'selected_runtime_base': '8b239b71',
          'excluded_candidates': ['saved-wire e8b70cb4','native-writer','e210 descriptor prototype','held terminal layout','counted ownership'],
          'qualification': 'Fresh canonical native root::candid and raw Wasm in parallel; no cached DID or old memory image.',
          'started_at': datetime.datetime.now(datetime.timezone.utc).isoformat(),
          'environment': {k: os.environ.get(k) for k in [
              'CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS', 'CARGO_UNSTABLE_CHECKSUM_FRESHNESS',
              'CARGO_BUILD_FINGERPRINT', 'CARGO_HOME', 'RUSTUP_HOME']}}
(out/'launch.json').write_text(json.dumps(launch, indent=2)+'\n')
start = time.monotonic()
with (out/'build.log').open('wb') as log:
    status = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT).returncode
changed = [p for p,h in inputs.items() if sha(root/p) != h]
receipt = {**launch, 'wall_seconds': time.monotonic()-start, 'returncode': status,
           'guarded_inputs': len(inputs), 'changed_files': changed,
           'finished_at': datetime.datetime.now(datetime.timezone.utc).isoformat()}
(out/'process-receipt.json').write_text(json.dumps(receipt, indent=2)+'\n')
print(json.dumps(receipt), flush=True)
raise SystemExit(status or bool(changed))
