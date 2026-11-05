"""Compile and execute the finite standalone native frontend witnesses."""
from pathlib import Path
import json
import os
import re
import subprocess

import creusot
import equality_bridge

INPUTS = (Path(__file__), Path(equality_bridge.__file__), Path(equality_bridge.kani.__file__),
          Path(equality_bridge.kani.__file__).with_suffix('.toml'),
          creusot.ROOT / 'cdk-rsx/ver1/rust-toolchain.toml')
FILES = ('witness.rs', 'witness', 'compile.stdout', 'compile.stderr', 'run.stdout', 'run.stderr')


def environment(compiler):
    env = dict(os.environ)
    for key in ('RUSTC_WRAPPER', 'RUSTC_WORKSPACE_WRAPPER', 'RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS',
                'LD_LIBRARY_PATH', 'LD_PRELOAD', 'LD_AUDIT'):
        env.pop(key, None)
    env.update(RUSTC=str(compiler), RUSTUP_AUTO_INSTALL='0',
               PATH=str(compiler.parent) + ':' + env['PATH'])
    return env


def snapshot(paths):
    return {str(path.relative_to(creusot.ROOT)): creusot.sha(path) for path in paths}


def checkout_identity():
    creusot.require(not creusot.git(creusot.ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Native witness SDK is dirty')
    return {'factory': creusot.git(creusot.ROOT, 'rev-parse', 'HEAD'),
            'sdk': creusot.git(creusot.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')}


def compiler_identity():
    compiler = equality_bridge.production_compiler().resolve()
    creusot.require(compiler.is_file() and os.access(compiler, os.X_OK), 'Missing preprovisioned production compiler')
    digest = creusot.sha(compiler)
    result = subprocess.run([str(compiler), '--version'], env=environment(compiler),
                            capture_output=True, text=True, timeout=30)
    creusot.require(result.returncode == 0 and result.stdout.strip() == equality_bridge.VERSIONS['production'],
                    'Wrong production compiler version')
    creusot.require(compiler == equality_bridge.production_compiler().resolve() and creusot.sha(compiler) == digest,
                    'Native compiler changed during identity capture')
    return {'path': str(compiler), 'sha256': digest, 'version': result.stdout.strip()}


def regular(path):
    return path.is_file() and not path.is_symlink()


def executable_hash(path, expected=None):
    creusot.require(regular(path) and os.access(path, os.X_OK), 'Missing or substituted native executable')
    digest = creusot.sha(path)
    creusot.require(expected is None or digest == expected, 'Native executable changed')
    return digest


def verify(ticket, witnesses, paths, before):
    output = Path(ticket['output'])
    receipt = output / 'native.json'
    creusot.require(regular(receipt) and type(ticket['record_sha256']) is str
                    and re.fullmatch(r'[0-9a-f]{64}', ticket['record_sha256'])
                    and creusot.sha(receipt) == ticket['record_sha256'], 'Native witness record changed')
    data = ticket['qualification']
    creusot.require(json.loads(receipt.read_text()) == data, 'Native witness metadata differs')
    creusot.require(data['sources'] == before == snapshot(paths), 'Native witness sources changed')
    creusot.require(data['checkout'] == checkout_identity(), 'Native witness checkout changed')
    creusot.require(data['compiler'] == compiler_identity(), 'Native witness compiler changed')
    expected = {str(source.relative_to(creusot.ROOT)): sentinel for source, sentinel in witnesses}
    creusot.require(set(data['witnesses']) == set(expected), 'Missing native witness')
    for source, sentinel in witnesses:
        record = data['witnesses'][str(source.relative_to(creusot.ROOT))]
        directory = output / source.stem
        creusot.require(set(record) == {'sentinel', 'files', 'compile_exit_code', 'run_exit_code'}
                        and all(type(record[key]) is int and record[key] == 0
                                for key in ('compile_exit_code', 'run_exit_code'))
                        and record['sentinel'] == sentinel and set(record['files']) == set(FILES)
                        and all(type(value) is str and re.fullmatch(r'[0-9a-f]{64}', value)
                                for value in record['files'].values()), 'Invalid native witness identities')
        creusot.require(all(regular(directory / name) and creusot.sha(directory / name) == digest
                            for name, digest in record['files'].items()), 'Native witness artifacts changed')
        creusot.require(os.access(directory / 'witness', os.X_OK), 'Native witness artifact is not executable')
        creusot.require((directory / 'witness.rs').read_bytes() == source.read_bytes(), 'Native staged source differs')
        creusot.require((directory / 'run.stdout').read_bytes() == (sentinel + '\n').encode(), 'Wrong native witness sentinel')


def qualify(output, witnesses, paths, before):
    output.mkdir()
    compiler = compiler_identity()
    data = {'checkout': checkout_identity(), 'compiler': compiler, 'sources': before, 'witnesses': {}}
    executable = Path(compiler['path'])
    env = environment(executable)
    for source, sentinel in witnesses:
        directory = output / source.stem
        directory.mkdir()
        staged, artifact = directory / 'witness.rs', directory / 'witness'
        staged.write_bytes(source.read_bytes())
        sealed = {'witness.rs': creusot.sha(staged)}

        def unchanged():
            creusot.require(snapshot(paths) == before, 'Native witness sources changed')
            creusot.require(compiler_identity() == compiler, 'Native witness compiler changed')
            creusot.require(checkout_identity() == data['checkout'], 'Native witness checkout changed')
            creusot.require(all(regular(directory / name) and creusot.sha(directory / name) == digest
                                for name, digest in sealed.items()), 'Native staged source/artifact changed')

        unchanged()
        with (directory / 'compile.stdout').open('wb') as stdout, (directory / 'compile.stderr').open('wb') as stderr:
            compiled = subprocess.run([str(executable), '--edition=2024', '--target', equality_bridge.TARGET,
                '-Cpanic=unwind', str(staged), '-o', str(artifact)], cwd=directory, env=env,
                stdout=stdout, stderr=stderr, timeout=120)
        creusot.require(compiled.returncode == 0 and regular(artifact) and os.access(artifact, os.X_OK),
                        'Native witness compilation failed')
        sealed.update({name: creusot.sha(directory / name) for name in ('witness', 'compile.stdout', 'compile.stderr')})
        unchanged()
        with (directory / 'run.stdout').open('wb') as stdout, (directory / 'run.stderr').open('wb') as stderr:
            ran = subprocess.run([str(artifact)], cwd=directory, env=env, stdout=stdout, stderr=stderr, timeout=30)
        creusot.require(ran.returncode == 0 and (directory / 'run.stdout').read_bytes() == (sentinel + '\n').encode(),
                        'Native witness failed or returned wrong sentinel')
        sealed.update({name: creusot.sha(directory / name) for name in ('run.stdout', 'run.stderr')})
        unchanged()
        data['witnesses'][str(source.relative_to(creusot.ROOT))] = {'sentinel': sentinel, 'files': sealed,
            'compile_exit_code': compiled.returncode, 'run_exit_code': ran.returncode}
    receipt = output / 'native.json'
    receipt.write_text(json.dumps(data, indent=2) + '\n')
    ticket = {'output': str(output), 'qualification': data, 'record_sha256': creusot.sha(receipt)}
    verify(ticket, witnesses, paths, before)
    return ticket
