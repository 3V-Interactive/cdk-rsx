#!/usr/bin/env python3
"""Preserve lowering stages of the unqualified six-client LINK comparison."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
import native_witness
import run_receipt
import slab_release
import slab_release_representation as comparison


def files(directory):
    kani.require(directory.is_dir() and not directory.is_symlink(), 'Invalid lowering directory')
    result = {}
    for path in sorted(directory.rglob('*')):
        kani.require(not path.is_symlink(), 'Changed lowering artifact: symlink ' + str(path))
        if path.is_file():
            result[str(path.relative_to(directory))] = kani.sha(path)
    return result


def verify_files(directory, expected):
    kani.require(files(directory) == expected, 'Changed lowering artifact inventory or content')


def source_paths():
    return list(dict.fromkeys([
        Path(__file__), Path(run_receipt.__file__), Path(comparison.__file__),
        comparison.PROOF, Path(slab_release.__file__),
        Path(slab_release.slab_release_fragment.__file__),
        kani.PLATFORM / 'transient.rs', kani.PLATFORM / 'allocation.rs',
        Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        Path(native_witness.creusot.__file__), *native_witness.INPUTS,
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]))


def arguments(output, timeout):
    # All normal safety/reachability checks remain enabled. These flags only
    # retain code-generation/debug stages; no alternate memory model is used.
    return [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
            '--export-json', output / 'result.json', '--output-format', 'terse',
            '--keep-temps', '--gen-c', '--verbose', '--jobs', '1']


def run(timeout):
    checkout = run_receipt.checkout(kani.ROOT)
    tool = kani.kani_install.capture(kani.TEMP)
    kani.kani_obligations.required(comparison.SUITE, comparison.EXPECTED)
    paths = source_paths()
    before = {str(p.relative_to(kani.ROOT)): kani.sha(p) for p in paths}
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / ('kani-representation-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    (output / 'mir').mkdir()
    original, tail, fragment, staged = slab_release.stage(output, comparison.PROOF.name)
    argv = arguments(output, timeout)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'representation-cargo-home')
    env['RUSTFLAGS'] = ('--edition=2024 -A dead_code --check-cfg=cfg(test) '
                        '-Zdump-mir=link_slab -Zdump-mir-dir=' + str(output / 'mir'))
    metadata = {**checkout, 'sources': before, 'staged': staged, 'toolIdentity': tool,
                'status': 'EXPERIMENTAL_UNQUALIFIED', 'sourceFragment': fragment,
                'argv': [str(x) for x in argv], 'rustflags': env['RUSTFLAGS']}
    receipt = run_receipt.write(kani.ROOT, output, metadata)

    def verify():
        receipt.verify()
        kani.require(before == {str(p.relative_to(kani.ROOT)): kani.sha(p) for p in paths},
                     'Representation triage source changed')
        kani.require((output / 'transient.rs').read_bytes() == original + tail,
                     'Representation production prefix or fixture changed')
        kani.kani_install.verify(tool, kani.TEMP)

    print('UNQUALIFIED lowering triage: ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run([str(x) for x in argv], cwd=kani.ROOT, env=env,
                                stdout=log, stderr=subprocess.STDOUT)
    verify()
    for name in ('run.log', 'result.json'):
        kani.require((output / name).is_file() and not (output / name).is_symlink(),
                     'Missing lowering matrix report/log')
    kani.validate_diagnostics((output / 'run.log').read_text())
    comparison.validate(json.loads((output / 'result.json').read_text()), result.returncode)
    lowered = files(output / 'target')
    mir = files(output / 'mir')
    kani.require(mir and lowered, 'No retained lowering stages')
    sealed = {'target': lowered, 'mir': mir,
              'result.json': kani.sha(output / 'result.json'), 'run.log': kani.sha(output / 'run.log')}
    native = comparison.native(output)
    verify()
    verify_files(output / 'target', lowered)
    verify_files(output / 'mir', mir)
    for name in ('result.json', 'run.log'):
        kani.require(kani.sha(output / name) == sealed[name], 'Changed matrix evidence')
    (output / 'lowering.json').write_text(json.dumps({
        'status': 'EXPERIMENTAL_UNQUALIFIED', 'artifacts': sealed, 'native': native,
        'rustflags': env['RUSTFLAGS'], 'exit': result.returncode}, indent=2) + '\n')
    print('EXPERIMENTAL_UNQUALIFIED: preserved exact six-client matrix and MIR/GOTO/C stages; '
          'both native compiler comparisons pass; no producer ticket', flush=True)
    return output


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    try:
        with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run(args.timeout)
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Representation triage refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
