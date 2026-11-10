#!/usr/bin/env python3
"""Actual-source native/Wasm32 Minima target regression and scoped instruction witness."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import uuid

import equality_bridge
import kani
import minima_owner as owner
import native_witness
import run_receipt
import target_configs

ROOT = kani.ROOT
SDK = ROOT / 'cdk-rsx'
PATHS = ('crates/cdk-rsx-engine-minima/src/storage.rs',
         'crates/cdk-rsx-engine-minima/src/lib.rs',
         'crates/cdk-rsx-platform/src/memory/error.rs')
PROOF = ROOT / 'verification/proofs/minima/targets/owner.rs'
HOST = Path(__file__).with_name('minima_target.mjs')


def sdk_source(revision):
    commit = kani.git(SDK, 'rev-parse', revision + '^{commit}')
    # Read each revision at its original source path. Historical SDK commits
    # predate both the unified repository and the removal of ver1/.
    for prefix in ('cdk-rsx/', 'cdk-rsx/ver1/', 'ver1/', ''):
        found = subprocess.run(['git', '-C', str(SDK), 'cat-file', '-e',
            commit + ':' + prefix + 'Cargo.toml'], stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL).returncode == 0
        if found:
            break
    else:
        raise RuntimeError('Evaluated revision has no SDK Cargo workspace')
    tree = kani.git(SDK, 'rev-parse', commit + (':cdk-rsx'
        if prefix.startswith('cdk-rsx/') else '^{tree}'))
    blobs = {name: subprocess.check_output(['git', '-C', str(SDK), 'show', commit + ':' + prefix + name])
             for name in PATHS}
    record = {'commit': commit, 'tree': tree, 'pathPrefix': prefix,
        'blobs': {name: hashlib.sha256(value).hexdigest() for name, value in blobs.items()}}
    return record, blobs


def tree_hash(root):
    root = root.resolve(strict=True)
    digest = hashlib.sha256()
    for path in sorted(root.rglob('*')):
        if path.is_symlink():
            kani.require(path.resolve(strict=True).is_relative_to(root), 'Dependency link leaves its sealed tree')
            digest.update(path.relative_to(root).as_posix().encode() + b'\0link\0')
            digest.update(os.readlink(path).encode() + b'\0')
        if path.is_file():
            digest.update(path.relative_to(root).as_posix().encode() + b'\0')
            digest.update(bytes.fromhex(kani.sha(path)))
    return digest.hexdigest()


def execution_environment():
    env = target_configs.compiler_environment()
    for name in ('NODE_OPTIONS', 'NODE_PATH', 'NODE_COMPILE_CACHE', 'NODE_V8_COVERAGE'):
        env.pop(name, None)
    return env


def verify_dependencies(access_path, dependencies, expected_hash):
    kani.require(access_path.resolve(strict=True) == dependencies
        and tree_hash(dependencies) == expected_hash, 'Target dependency identity changed')


def validate_execution(result, mode):
    kani.require(mode in ('baseline', 'fixed') and type(result) is dict
        and set(result) == {'mode', 'directWasm', 'pocketIc', 'response', 'work'}
        and result['mode'] == mode and result['directWasm'] is True and result['pocketIc'] is True
        and result['response'] == [32, 29 if mode == 'baseline' else 31],
        'Target result inventory changed')
    work = result['work']
    kani.require(type(work) is list and len(work) == 4, 'Missing target work population')
    for item, count in zip(work, (0, 1, 1024, 4096)):
        kani.require(type(item) is dict and set(item) == {'count', 'instructions', 'completed'}
            and type(item['count']) is int and item['count'] == count
            and item['completed'] == str(count) and type(item['instructions']) is str
            and re.fullmatch(r'0|[1-9][0-9]*', item['instructions']) is not None,
            'Target work or instruction accounting changed')


def stage(output, blobs):
    context, selected = owner.source_context(blobs[PATHS[0]].decode(), blobs[PATHS[1]].decode())
    (output / 'error.rs').write_bytes(blobs[PATHS[2]])
    (output / 'runtime.rs').write_text(context + '\n'
        + (owner.PROOFS / 'support.rs').read_text() + '\n' + PROOF.read_text())
    for part in selected:
        kani.require(part in (output / 'runtime.rs').read_text(), 'Target body correspondence lost')
    return {name: kani.sha(output / name) for name in ('runtime.rs', 'error.rs')}


def run(mode, revision, pocket_ic):
    checkout = run_receipt.checkout(ROOT)
    evaluated, blobs = sdk_source(revision)
    rustc = equality_bridge.production_compiler()
    env = execution_environment()
    version = subprocess.check_output([str(rustc), '--version'], env=env, text=True).strip()
    kani.require(version == equality_bridge.VERSIONS['production'], 'Unexpected target compiler')
    compiler_hash = kani.sha(rustc)
    node_path = shutil.which('node', path=env['PATH'])
    kani.require(node_path is not None, 'Existing Node installation is required')
    node = Path(node_path).resolve(strict=True)
    node_identity = {'path': str(node), 'sha256': kani.sha(node),
        'version': subprocess.check_output([str(node), '--version'], env=env, text=True).strip()}
    pic = pocket_ic.resolve(strict=True)
    pic_hash = kani.sha(pic)
    dependencies = (ROOT / 'tests/pocketic/node_modules').resolve(strict=True)
    dependency_hash = tree_hash(dependencies)
    sources = [PROOF, HOST, owner.PROOFS / 'support.rs', Path(__file__), Path(owner.__file__),
        *run_receipt.INPUTS, Path(equality_bridge.__file__), Path(target_configs.__file__),
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        Path(__file__).with_name('platform_providers.py'),
        Path(native_witness.creusot.__file__), *native_witness.INPUTS,
        *[ROOT / 'tests/pocketic' / name for name in ('session.mjs','strict-tick.mjs','package-lock.json')]]
    before = {str(path.relative_to(ROOT)): kani.sha(path) for path in sources}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-minima-target-' + mode + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, blobs)
    launcher = output / 'pocketic-launcher'
    launcher.write_text('#!/bin/sh\nexec ' + shlex.quote(str(pic)) + ' "$@" 2>'
        + shlex.quote(str(output / 'pocketic-server.log')) + '\n')
    launcher.chmod(0o755)
    staged[launcher.name] = kani.sha(launcher)
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': staged,
        'evaluatedSdk': evaluated, 'mode': mode,
        'compiler': {'path': str(rustc), 'version': version, 'sha256': compiler_hash},
        'pocketIc': {'path': str(pic), 'sha256': pic_hash},
        'node': node_identity,
        'nodeModules': {'path': str(dependencies), 'sha256': dependency_hash},
        'scope': 'exact selected complete Root/Block bodies from evaluatedSdk; Global allocator context; '
                 'native64, actual wasm32 in Node and PocketIC; fixed raw regression and matched useful validation loop; '
                 'not full SDK startup, Nyxus allocation origin, retained restoration or application performance'})

    def verify():
        receipt.verify()
        kani.require(sdk_source(evaluated['commit'])[0] == evaluated, 'Evaluated SDK source changed')
        kani.require(before == {name: kani.sha(ROOT / name) for name in before}, 'Target source changed')
        kani.require(kani.sha(rustc) == compiler_hash and kani.sha(pic) == pic_hash
            and kani.sha(node) == node_identity['sha256'], 'Target execution input changed')
        verify_dependencies(ROOT / 'tests/pocketic/node_modules', dependencies, dependency_hash)

    with (output / 'compile.log').open('w') as log:
        for target in ('x86_64-unknown-linux-gnu', 'wasm32-unknown-unknown'):
            artifact = output / ('witness-native' if target.startswith('x86_64') else 'witness.wasm')
            args = [rustc, '--edition=2024', '-Cpanic=abort', '-Copt-level=2', '--target', target]
            if target.startswith('wasm32'): args += ['--crate-type=cdylib']
            process = target_configs.compile_command([*args, output / 'runtime.rs', '-o', artifact], log, env, output)
            kani.require(process.returncode == 0, 'Target compilation failed; inspect ' + str(output / 'compile.log'))
    kani.validate_diagnostics((output / 'compile.log').read_text())
    native_hash = native_witness.executable_hash(output / 'witness-native')
    kani.require(run_receipt.regular(output / 'witness.wasm'), 'Missing or substituted target Wasm')
    artifacts = {'witness-native': native_hash, 'witness.wasm': kani.sha(output / 'witness.wasm')}
    native = subprocess.run([str(output / 'witness-native')], env=env, cwd=output,
        text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    native_witness.executable_hash(output / 'witness-native', native_hash)
    (output / 'native.log').write_text(native.stdout)
    kani.require(native.returncode == 0 and native.stdout.strip() == '31', 'Native target witness failed')
    kani.require(run_receipt.regular(output / 'witness.wasm')
        and kani.sha(output / 'witness.wasm') == artifacts['witness.wasm'], 'Target Wasm changed before execution')
    with tempfile.TemporaryDirectory(prefix='rsx-minima-', dir='/tmp') as state:
        process = subprocess.run([str(node), str(HOST), str(launcher), str(output / 'witness.wasm'), state,
            mode, str(output / 'execution.json')], cwd=ROOT, env=env,
            text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (output / 'run.log').write_text(process.stdout)
    verify()
    kani.require(process.returncode == 0, 'Target execution failed; inspect ' + str(output / 'run.log'))
    kani.validate_diagnostics(process.stdout)
    kani.require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest
                    for name, digest in artifacts.items()), 'Target artifact changed')
    result = json.loads((output / 'execution.json').read_text())
    validate_execution(result, mode)
    (output / 'artifacts.json').write_text(json.dumps(artifacts, indent=2) + '\n')
    print('Target qualification complete: ' + str(output), flush=True)
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('baseline','fixed'))
    parser.add_argument('--sdk', default='HEAD')
    parser.add_argument('--pocket-ic', type=Path, default=Path('/home/devbox/.local/bin/pocket-ic'))
    args = parser.parse_args()
    try:
        with (kani.TEMP / '.minima-target-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run(args.mode, args.sdk, args.pocket_ic)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Target qualification refused; inspect repository output: ' + str(error), file=sys.stderr)
        sys.exit(1)
