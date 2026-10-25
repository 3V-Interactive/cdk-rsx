#!/usr/bin/env python3
"""Focused canonical compact-ABI negatives and the existing owning lifecycle gate."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[4]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def sources(root):
    paths = set()
    for folder in ('ver1/crates', 'ver1/tools', 'ver1/research/experiments/build-parallel',
                   'ver1/research/experiments/value-slot-abi-ic',
                   'ver1/research/experiments/value-slot-ic/canister'):
        paths.update(p for p in (root / folder).rglob('*') if p.is_file()
                     and p.suffix in {'.rs', '.toml', '.lock', '.py', '.sh'}
                     and not {'target', '__pycache__'}.intersection(p.relative_to(root).parts))
    paths.update(root / 'ver1' / name for name in ('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml'))
    return {str(p.relative_to(root)): sha(p) for p in sorted(paths)}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--control-root', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--wasm-target', type=Path, required=True)
    parser.add_argument('--native-target', type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve(); out.mkdir(parents=True, exist_ok=True)
    control = args.control_root.resolve()
    roots = {'candidate': ROOT, 'control': control}
    before = {name: sources(root) for name, root in roots.items()}
    for name, pins in before.items():
        (out / f'{name}-source-before.json').write_text(json.dumps(pins, indent=2) + '\n')
    cases = [('old-small', 'control', 'value-slot-abi', []),
             ('old-medium', 'control', 'value-slot-abi', ['medium-error']),
             ('new-small', 'candidate', 'value-slot-abi', []),
             ('new-medium', 'candidate', 'value-slot-abi', ['medium-error']),
             ('v1', 'candidate', 'value-slot-lifecycle', []),
             ('replacement', 'candidate', 'value-slot-lifecycle', ['replacement-binary']),
             ('incompatible', 'candidate', 'value-slot-lifecycle', ['incompatible'])]
    receipt = {'scope': 'Canonical compact ValueSlot ABI1 rejection and ABI2 lifecycle; no migration or old-layout reader',
               'sources': {name: {'root': str(root), 'commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip(),
                                  'guard': f'{name}-source-before.json', 'files': len(before[name])} for name, root in roots.items()},
               'status': 'building', 'source_unchanged': False, 'artifacts': []}
    env = dict(os.environ, CARGO_TARGET_DIR=str(args.wasm_target.resolve()), CARGO_BUILD_JOBS='16', CARGO_INCREMENTAL='0',
               CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true', CARGO_BUILD_FINGERPRINT='content')
    start_all = time.monotonic()
    try:
        for name, arm, package, features in cases:
            root = roots[arm]
            fixture = 'value-slot-abi-ic' if package == 'value-slot-abi' else 'value-slot-ic'
            manifest = root / f'ver1/research/experiments/{fixture}/canister/Cargo.toml'
            options = ['--features', ','.join(features)] if features else []
            frozen = out / f'{name}-inputs.json'
            frozen.write_text(json.dumps({'format': 1, 'package': package, 'library': package.replace('-', '_'),
                                         'feature_options': options, 'inputs': before[arm]}, indent=2) + '\n')
            artifact = out / name
            command = ['python3', str(root / 'ver1/research/experiments/build-parallel/build-parallel.py'),
                       '--manifest-path', str(manifest), '--package', package, *options,
                       '--out-dir', str(artifact), '--name', package, '--locked', '--offline',
                       '--native-target', str(args.native_target.resolve()), '--frozen-inputs', str(frozen),
                       '--source-root', str(root), '--evidence', str(out / 'stages' / name)]
            start = time.monotonic()
            with (out / f'{name}.log').open('w') as log:
                subprocess.run(command, cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
            did = artifact / f'{package}.did'
            (artifact / 'bindings.mjs').write_bytes(subprocess.check_output(['didc', 'bind', str(did), '--target', 'js']))
            wasm = artifact / f'{package}.wasm'
            row = {'revision': name, 'arm': arm, 'package': package, 'features': features, 'command': command,
                   'wall_seconds': time.monotonic() - start, 'wasm_sha256': sha(wasm),
                   'wasm_bytes': wasm.stat().st_size, 'did_sha256': sha(did)}
            receipt['artifacts'].append(row); print(json.dumps(row), flush=True)
            assert all(sources(root) == before[arm] for arm, root in roots.items()), 'build input changed'
        assert len({row['did_sha256'] for row in receipt['artifacts'][:4]}) == 1
        assert len({row['did_sha256'] for row in receipt['artifacts'][4:]}) == 1
        assert len({row['wasm_sha256'] for row in receipt['artifacts'][4:]}) == 3
        receipt.update(status='built_with_unchanged_sources', source_unchanged=True)
    except BaseException as error:
        receipt.update(status='failed', error=str(error)); raise
    finally:
        receipt['wall_seconds'] = time.monotonic() - start_all
        for name, root in roots.items():
            (out / f'{name}-source-after.json').write_text(json.dumps(sources(root), indent=2) + '\n')
        (out / 'build-receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')

if __name__ == '__main__':
    main()
