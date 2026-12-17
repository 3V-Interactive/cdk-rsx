"""Run source-selected Kani suites with a fresh stage and a checked receipt.

The component owns the source selection, proof inventory, bounds and controls.
Only deterministic Rust source staging belongs here. Native generation or
other external steps need their own captured inputs and execution record.
"""
import hashlib
from pathlib import Path
import tempfile

import checkpoint_seal
import kani
import recorded_process
import run_receipt
import rust_source


INPUTS = (Path(__file__), Path(kani.__file__), Path(kani.buddy_fragments.__file__),
          Path(checkpoint_seal.__file__), Path(rust_source.__file__),
          *kani.kani_install.INPUTS, *kani.kani_obligations.INPUTS,
          *recorded_process.INPUTS, *run_receipt.INPUTS)


def snapshot(paths):
    result = {}
    for path in dict.fromkeys(paths):
        kani.require(run_receipt.regular(path), f'Missing or symlinked proof input {path}')
        result[path.relative_to(kani.ROOT).as_posix()] = kani.sha(path)
    return result


def hashes(files):
    return {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}


def prepare(output, key, harnesses, files, negative=None, cbmc_args=(), seconds=90):
    kani.require(harnesses and 'main.rs' in files, 'Missing harness or entry point')
    kani.require(all(isinstance(name, str) and name.endswith('.rs') and
                     Path(name).as_posix() == name and not Path(name).is_absolute() and
                     '..' not in Path(name).parts for name in files), 'Invalid Rust stage path')
    kani.require(output.is_dir() and not output.is_symlink() and not any(output.iterdir()),
                 'Kani stage requires a fresh directory')
    kani.EXPECTED_HARNESSES[key] = set(harnesses)
    if negative is not None:
        kani.NEGATIVE_CONTROLS[key] = negative
    else:
        kani.require(key not in kani.NEGATIVE_CONTROLS, 'Positive suite has a negative control')
    (output / 'temp').mkdir()
    for name, body in files.items():
        path = output / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(body)
    command = list(map(str, [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
                             '-Z', 'unstable-options', '--harness-timeout', f'{seconds}s', '--exact',
                             '--export-json', output / 'result.json']))
    for name in sorted(harnesses):
        command.extend(['--harness', name])
    if cbmc_args:
        command.extend(['--cbmc-args', *cbmc_args])
    base = kani.environment()
    env = {name: base[name] for name in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTUP_AUTO_INSTALL',
                                         'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN', 'PYTHONDONTWRITEBYTECODE')}
    env.update(PATH=f'{kani.KANI}/toolchain/bin:/run/current-system/sw/bin:/usr/bin:/bin',
               LANG='C.UTF-8', LC_ALL='C.UTF-8', CARGO_HOME=str(output / 'cargo-home'),
               CARGO_NET_OFFLINE='true', TMPDIR=str(output / 'temp'), RUSTFLAGS='--edition=2024 -A dead_code')
    return hashes(files), command, env


def run(component, suite, harnesses, *, scope, inputs, audit, stage,
        negative=None, cbmc_args=(), seconds=90):
    key = f'{component}-{suite}'
    label = component.upper().replace('-', '_')
    checkout = run_receipt.checkout(kani.ROOT)
    before = snapshot((*INPUTS, *inputs()))
    manifest = audit()
    tools = kani.kani_install.capture(kani.TEMP)
    output = Path(tempfile.mkdtemp(prefix=key + '-', dir=kani.TEMP))
    print(label + '_RUN', suite, output, flush=True)
    staged, command, env = prepare(output, key, harnesses, stage(suite), negative, cbmc_args, seconds)
    cap = seconds * len(harnesses) + 60
    receipt = run_receipt.write(kani.ROOT, output, {
        **checkout, 'sources': before, 'staged': staged, 'binaries': tools,
        'scope': scope, 'suite': suite, 'command': command, 'environment': env,
        'cwd': str(output), 'timeout_seconds': cap,
    })
    code = recorded_process.run(output, 'run', command, env, cap, description=key)
    receipt.verify()
    kani.require(staged == hashes(stage(suite)), f'{key}: canonical source selection changed')
    kani.require(snapshot((*INPUTS, *inputs())) == before, f'{key}: proof inputs changed during execution')
    kani.kani_install.verify(tools, kani.TEMP)
    kani.require(recorded_process.verify(output, 'run', command, cap, env, description=key) == code,
                 f'{key}: recorded exit changed')
    summary = kani.validate_run(output, key, code, manifest=manifest)
    seal = checkpoint_seal.capture(output, kind=key, qualification={'summary': summary, 'exit': code})
    print(label, kani.result_status(key), suite, output, seal, flush=True)
