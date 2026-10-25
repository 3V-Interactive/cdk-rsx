#!/usr/bin/env python3
"""Guard and canonically build an ordinary heavy16 candidate using leased caches."""
import argparse
from datetime import datetime, timezone
import gzip
from hashlib import sha256
import json
import os
from pathlib import Path
import shlex
import subprocess
from time import monotonic

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent


def digest(path):
    return sha256(Path(path).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, required=True)
    parser.add_argument('--label', required=True)
    parser.add_argument('--native-target', type=Path, required=True)
    parser.add_argument('--wasm-target', type=Path, required=True)
    parser.add_argument('--pocket-ic', type=Path, required=True, help='Immutable pinned server binary for artifact metadata')
    parser.add_argument('--block-verifier', type=Path, required=True, help='Typed verifier built from the selected Wire contract')
    args = parser.parse_args()
    source = args.source.resolve(strict=True)
    server = args.pocket_ic.resolve(strict=True)
    verifier = args.block_verifier.resolve(strict=True)
    server_hash = digest(server)
    output = ROOT / 'rrt/tmp/perf-round9' / args.label
    output.mkdir(parents=True, exist_ok=False)
    prefixes = ['ver1/crates/', 'ver1/tools/', 'ver1/.cargo/', 'rrt/crates/', 'rrt/.cargo/',
                'rrt/bench/fourcans/', 'rrt/tools/']
    exact = {'ver1/Cargo.toml', 'ver1/Cargo.lock', 'ver1/rust-toolchain.toml',
             'rrt/Cargo.toml', 'rrt/Cargo.lock',
             'ver1/research/experiments/build-parallel/build-parallel.py'}
    tracked = subprocess.check_output(['git', 'ls-files'], cwd=source, text=True).splitlines()
    files = sorted(p for p in tracked if (p in exact or any(p.startswith(x) for x in prefixes))
                   and (source / p).is_file())
    contents = {p: (source / p).read_text() for p in files}
    guard = {p: digest(source / p) for p in files}
    snapshot = gzip.compress(json.dumps(contents, sort_keys=True).encode(), mtime=0)
    (output / 'source-before.json.gz').write_bytes(snapshot)
    source_hash = sha256(snapshot).hexdigest()
    now = datetime.now(timezone.utc).isoformat()
    (output / 'source.json').write_text(json.dumps({'snapshot': 'source-before.json.gz',
        'snapshot_sha256': source_hash, 'files': files, 'capturedAt': now,
        'commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=source, text=True).strip(),
        'scope': 'Ordinary RRT heavy16 candidate. Complete SDK and RRT library/app/tool source closure; no page profiler or observer.'}, indent=2) + '\n')
    frozen = {'format': 1, 'package': 'rrt-fourcans-canister', 'library': 'rrt_fourcans_canister',
              'feature_options': [], 'page_profile': False, 'inputs': guard}
    (output / 'frozen-inputs.json').write_text(json.dumps(frozen, indent=2) + '\n')
    command = ['python3', 'ver1/research/experiments/build-parallel/build-parallel.py',
        '--manifest-path', 'rrt/bench/fourcans/Cargo.toml', '--package', 'rrt-fourcans-canister',
        '--name', 'rrt-fourcans-canister', '--locked', '--offline',
        '--out-dir', str(output / 'canonical'), '--native-target', str(args.native_target.resolve()),
        '--frozen-inputs', str(output / 'frozen-inputs.json'), '--source-root', str(source),
        '--evidence', str(output / 'stages')]
    environment = {**os.environ, 'CARGO_TARGET_DIR': str(args.wasm_target.resolve()),
        'CARGO_HOME': str(ROOT / 'ver1/.cargo-home'), 'CARGO_BUILD_JOBS': '16'}
    shell = 'source ' + shlex.quote(str(ROOT / 'ver1/tools/env.sh')) + '\nexec ' + shlex.join(command)
    launch = {'command': command, 'cwd': str(source), 'environment': {k: environment[k] for k in
        ['CARGO_TARGET_DIR', 'CARGO_HOME', 'CARGO_BUILD_JOBS']}, 'started_utc': now,
        'driver_sha256': digest(source / command[1]), 'coordinator_sha256': digest(__file__),
        'snapshot_sha256': source_hash, 'source_files': len(files),
        'server_path': str(server), 'server_sha256': server_hash}
    (output / 'launch.json').write_text(json.dumps(launch, indent=2) + '\n')
    print(json.dumps(launch), flush=True)
    start = monotonic()
    with (output / 'build.log').open('xb') as log:
        result = subprocess.run(['bash', '-c', shell], cwd=source, env=environment, stdout=log, stderr=subprocess.STDOUT)
    changed = [p for p, value in guard.items() if digest(source / p) != value]
    receipt = {'returncode': result.returncode, 'wall_seconds': monotonic() - start,
        'source_unchanged_during_build': not changed, 'changed_inputs': changed,
        'source_snapshot_sha256': source_hash, 'source_files': len(files),
        'server_sha256': server_hash, 'server_unchanged': digest(server) == server_hash}
    wasm = output / 'canonical/rrt-fourcans-canister.wasm'
    if wasm.exists(): receipt['wasm_sha256'] = digest(wasm)
    (output / 'source-build-receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps(receipt), flush=True)
    if result.returncode or changed or not receipt['server_unchanged']: return result.returncode or 1
    package = ['bun', str(ROOT / 'rrt/bench/fourcans-rsx/scripts/package-artifact.mjs'),
        str(wasm.with_suffix('')), str(output / 'fourcans'), str(server),
        f'--block-verifier={verifier}', str(output / 'source.json')]
    subprocess.run(package, cwd=ROOT, check=True)
    subprocess.run(['bun', str(ROOT / 'rrt/bench/chat-rsx/scripts/verify-build.mjs'),
                    str(output / 'fourcans/manifest.json')], cwd=ROOT, check=True)
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
