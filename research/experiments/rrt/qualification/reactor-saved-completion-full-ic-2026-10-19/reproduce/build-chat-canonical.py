#!/usr/bin/env python3
"""Run the frozen combined canonical build with two exclusively owned targets."""
from pathlib import Path
import datetime
import gzip
import hashlib
import json
import os
import subprocess
import time

BASE = Path('/srv/shared/code/icrustmem')
ROOT = BASE / 'rrt/tmp/perf-round3/worktrees/reactor-saved-completion'
OUT = Path(__file__).resolve().parent
RUNTIME = '25a7f9266f5fdf17f9aecf9693a2ddcaed5e9795'


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


assert Path.cwd() == ROOT
assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip() == RUNTIME
assert os.environ['CARGO_TARGET_DIR'] == str(BASE / 'rrt/tmp/native-fourcans-target')
assert os.environ['CARGO_BUILD_JOBS'] == '16'
assert os.environ['CARGO_UNSTABLE_CHECKSUM_FRESHNESS'] == 'true'
assert os.environ['CARGO_BUILD_FINGERPRINT'] == 'content'
frozen = json.loads((OUT / 'frozen-inputs.json').read_text())
snapshot = {p: {'sha256': h, 'source': (ROOT / p).read_text()} for p, h in frozen['inputs'].items()}
assert all(sha(ROOT / p) == h for p, h in frozen['inputs'].items())
snapshot_bytes = gzip.compress((json.dumps(snapshot, indent=2) + '\n').encode(), mtime=0)
(OUT / 'source-before.json.gz').write_bytes(snapshot_bytes)
started_at = datetime.datetime.now(datetime.timezone.utc).isoformat()
write_json(OUT / 'source.json', {
    'snapshot': 'source-before.json.gz', 'snapshot_sha256': sha(OUT / 'source-before.json.gz'),
    'capturedAt': started_at,
    'scope': f'Exact {len(snapshot)} source/build/config inputs guarded before canonical native/raw-Wasm overlap and again before artifact publication. Source entries retain exact content and SHA256.',
    'files': [{'path': p, 'sha256': h} for p, h in frozen['inputs'].items()],
})
command = ['python3', 'ver1/research/experiments/build-parallel/build-parallel.py',
           '--manifest-path', 'rrt/examples/chat/Cargo.toml', '--package', 'rrt-chat-canister',
           '--name', 'rrt-chat-canister', '--locked', '--offline', '--out-dir', str(OUT / 'canonical'),
           '--native-target', str(BASE / 'rrt/tmp/native-chat-target'),
           '--frozen-inputs', str(OUT / 'frozen-inputs.json'), '--source-root', str(ROOT),
           '--evidence', str(OUT / 'stages')]
launch = {'command': command, 'cwd': str(ROOT), 'runtime_commit': RUNTIME,
          'started_at': started_at, 'environment': {k: os.environ.get(k) for k in [
              'CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS', 'CARGO_UNSTABLE_CHECKSUM_FRESHNESS',
              'CARGO_BUILD_FINGERPRINT', 'CARGO_HOME', 'RUSTUP_HOME']},
          'qualification': 'Frozen saved-completion1ee on selected pooled heads plus qualified constSHA base; no descriptor cache/count/fence changes. Fresh native root::candid, equal feature sets, canonical final outputs; no saved DID reuse.'}
write_json(OUT / 'launch.json', launch)
start = time.monotonic()
with (OUT / 'build.log').open('wb') as log:
    status = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT).returncode
changed = [p for p, h in frozen['inputs'].items() if sha(ROOT / p) != h]
write_json(OUT / 'process-receipt.json', {**launch, 'wall_seconds': time.monotonic() - start,
           'returncode': status, 'guarded_inputs': len(snapshot), 'changed_files': changed})
assert status == 0 and not changed
canonical = OUT / 'canonical'
artifacts = []
for line in (canonical / 'rrt-chat-canister.SHA256SUMS').read_text().splitlines():
    digest, name = line.split('  ')
    assert Path(name).name == name and sha(canonical / name) == digest
    artifacts.append({'name': name, 'sha256': digest, 'bytes': (canonical / name).stat().st_size})
assert len(artifacts) == 6
did = canonical / 'rrt-chat-canister.did'
controls = [BASE / 'rrt/tmp/perf-round1/phase4-chat/chat.did',
            BASE / 'rrt/tmp/perf-round2/phase7-native-heads-chat/chat.did']
assert all(did.read_bytes() == control.read_bytes() for control in controls)
write_json(OUT / 'canonical-equality.json', {
    'canonical_marker_files_verified': 6, 'fresh_native_did_equal_phase4_and_selected_heads': True,
    'wasm_sha256': sha(canonical / 'rrt-chat-canister.wasm'), 'did_sha256': sha(did),
    'artifacts': artifacts,
})
write_json(OUT / 'source-build-receipt.json', {
    'source_snapshot_sha256': sha(OUT / 'source-before.json.gz'), 'source_files': len(snapshot),
    'source_unchanged_during_build': True, 'wasm_sha256': sha(canonical / 'rrt-chat-canister.wasm'),
    'runtime_commit': RUNTIME,
})
print(json.dumps(json.loads((OUT / 'process-receipt.json').read_text())), flush=True)
