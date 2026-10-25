#!/usr/bin/env python3
"""Canonical existing coarse profiler on the frozen admission-time control."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

MAIN = Path(__file__).resolve().parents[3]
SOURCE = MAIN / 'rrt/tmp/perf-round11/worktrees/admission-time'
OUT = MAIN / 'rrt/tmp/perf-round12/profile'
CONTROL = MAIN / 'rrt/tmp/perf-round11/rsx-admission'
TARGET = MAIN / 'rrt/tmp/perf-round2/targets/const-sha'
SERVER = MAIN / 'rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic'
VERIFIER = MAIN / 'rrt/tmp/perf-round9/packed-ingress-combined-tools/rrt-fourcans-wire-verify'
sha = lambda p: hashlib.sha256(Path(p).read_bytes()).hexdigest()


def package(receipt):
    assert receipt['returncode'] == 0 and not receipt['changed_inputs']
    source = json.loads((CONTROL / 'source.json').read_text())
    source['snapshot'] = os.path.relpath(CONTROL / 'source-before.json.gz', OUT)
    source['scope'] += ' Reused exact unchanged source; this artifact enables instruction-profile.'
    (OUT / 'source.json').write_text(json.dumps(source, indent=2) + '\n')
    guard = {**receipt, 'source_snapshot_sha256': source['snapshot_sha256'],
             'source_unchanged_during_build': True,
             'wasm_sha256': sha(OUT / 'canonical/rrt-fourcans-canister.wasm')}
    (OUT / 'source-build-receipt.json').write_text(json.dumps(guard, indent=2) + '\n')
    reuse = json.loads((CONTROL / 'verifier-reuse.json').read_text())
    assert sha(VERIFIER) == reuse['executable_sha256']
    assert all(sha(SOURCE / p) == h for p, h in reuse['inputs'].items())
    with (OUT / 'package.log').open('xb') as log:
        subprocess.run(['node', 'rrt/bench/fourcans-rsx/scripts/package-artifact.mjs',
                        str(OUT / 'canonical/rrt-fourcans-canister'), str(OUT / 'fourcans'),
                        str(SERVER), str(OUT / 'source.json'), '--block-verifier=' + str(VERIFIER)],
                       cwd=SOURCE, stdout=log, stderr=subprocess.STDOUT, check=True)
    print(json.dumps({**guard, 'artifact': str(OUT / 'fourcans')}), flush=True)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    assert Path(os.environ['CARGO_TARGET_DIR']).resolve() == TARGET
    assert os.environ['CARGO_BUILD_FINGERPRINT'] == 'content'
    assert os.environ['CARGO_UNSTABLE_CHECKSUM_FRESHNESS'] == 'true'
    before = json.loads((CONTROL / 'frozen-inputs.json').read_text())['inputs']
    assert all(sha(SOURCE / p) == h for p, h in before.items())
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=SOURCE, text=True).strip() == 'f95f065138bb4cbecb6191f958a0b16e83a7d470'
    assert not (OUT / 'canonical').exists()
    command = ['python3', 'ver1/tools/build-app.py', '--manifest-path', 'rrt/bench/fourcans/Cargo.toml',
               '--package', 'rrt-fourcans-canister', '--name', 'rrt-fourcans-canister',
               '--features', 'instruction-profile', '--locked', '--offline', '--out-dir', str(OUT / 'canonical')]
    launch = {'command': command, 'cwd': str(SOURCE), 'source_snapshot': str(CONTROL / 'source-before.json.gz'),
              'source_snapshot_sha256': sha(CONTROL / 'source-before.json.gz'), 'inputs': before,
              'environment': {key: os.environ.get(key) for key in ['CARGO_TARGET_DIR', 'CARGO_BUILD_JOBS', 'CARGO_BUILD_FINGERPRINT', 'CARGO_UNSTABLE_CHECKSUM_FRESHNESS']},
              'scope': 'Existing diagnostic feature only; unchanged source. No optimization or unbiased phase-cost claim.'}
    (OUT / 'launch.json').write_text(json.dumps(launch, indent=2) + '\n')
    started = time.monotonic()
    with (OUT / 'build.log').open('xb') as log:
        result = subprocess.run(command, cwd=SOURCE, stdout=log, stderr=subprocess.STDOUT)
    changed = [p for p, h in before.items() if sha(SOURCE / p) != h]
    receipt = {'returncode': result.returncode, 'wall_seconds': time.monotonic() - started, 'changed_inputs': changed}
    (OUT / 'build-receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    assert result.returncode == 0 and not changed, receipt
    package(receipt)


if __name__ == '__main__':
    main()
