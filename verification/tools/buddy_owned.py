#!/usr/bin/env python3
"""Native owned-page seed and explicitly unqualified formal feasibility probes."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import kani
import creusot
import native_witness
import run_receipt

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/allocator/kani'
EXPECTED = {
    'buddy-owned': {'transient::proofs::' + name for name in (
        'owned_split_heap', 'owned_split_hinted', 'owned_exhaust_heap', 'owned_exhaust_hinted')},
    'buddy-owned-negative': {'transient::proofs::negative_owned_split_loses_bin'},
}
NEGATIVE = 'NEGATIVE_CONTROL_OWNED_BUDDY_LOST_FREE_BIN'


def inputs():
    return list(dict.fromkeys([kani.PLATFORM / 'allocation.rs', kani.PLATFORM / 'transient.rs',
        *[PROOFS / ('buddy_owned' + suffix + '.rs') for suffix in ('', '_negative', '_support', '_native')],
        Path(__file__), Path(run_receipt.__file__), Path(creusot.__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
        *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS, *native_witness.INPUTS]))


def stage(output, mode):
    original = (kani.PLATFORM / 'transient.rs').read_bytes()
    proof = PROOFS / ('buddy_owned_negative.rs' if mode == 'negative' else 'buddy_owned.rs')
    tail = ('\npub mod proofs { include!(' + json.dumps(str(proof)) + ');\n'
        + ('include!(' + json.dumps(str(PROOFS / 'buddy_owned_native.rs')) + ');\n' if mode != 'negative' else '')
        + '}\n').encode()
    (output / 'transient.rs').write_bytes(original + tail)
    call = ('transient::proofs::negative_owned_split_loses_bin();' if mode == 'negative'
            else 'transient::proofs::native_main();')
    (output / 'main.rs').write_text('#![allow(dead_code,unexpected_cfgs,unused_variables)]\n'
        '#[cfg(not(all(target_pointer_width="64",target_endian="little")))]\n'
        'compile_error!("owned buddy seed requires native64 little-endian");\n'
        '#[path=' + json.dumps(str(kani.PLATFORM / 'allocation.rs')) + '] mod allocation;\n'
        'mod transient;\nfn main() { #[cfg(not(kani))] { ' + call + ' } }\n')
    kani.require((output / 'transient.rs').read_bytes() == original + tail, 'Actual buddy source prefix changed')
    return {name: kani.sha(output / name) for name in ('transient.rs', 'main.rs')}


def verify(paths, before, tool, receipt):
    receipt.verify()
    kani.require(before == {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}, 'Owned buddy source changed')
    kani.kani_install.verify(tool, kani.TEMP)


def native_compiler(kind):
    if kind == 'production':
        return native_witness.compiler_identity()
    path = (kani.KANI / 'toolchain/bin/rustc').resolve()
    result = subprocess.run([str(path), '--version'], env=native_witness.environment(path),
                            text=True, capture_output=True, timeout=30)
    kani.require(result.returncode == 0 and result.stdout.strip() == kani.PIN['rustc_version'],
                 'Wrong Kani native compiler version')
    return {'path': str(path), 'sha256': kani.sha(path), 'version': result.stdout.strip()}


def validate_compile(log, code, retirement):
    if not retirement:
        kani.require(type(code) is int and code == 0, 'Owned buddy native compilation failed')
        creusot.require_no_fatal_diagnostics(log, [])
        return
    errors = [line for line in log.splitlines() if line.startswith('error')]
    expected = 'error[E0505]: cannot move out of `owned` because it is borrowed'
    kani.require(type(code) is int and code == 1 and errors == [expected,
        'error: aborting due to 1 previous error'],
        'Live owning span did not reject page retirement at its designated borrow')
    creusot.require_no_fatal_diagnostics(log, errors)


def validate_native(log, code, negative):
    kani.require(type(code) is int and code == (101 if negative else 0)
        and (log.count(NEGATIVE) == 1 and log.count('panicked at') == 1
             if negative else log == 'OWNED_BUDDY_NATIVE_PASS\n'), 'Wrong native owned-buddy result')
    expected_panic = [line.strip() for line in log.splitlines() if 'panicked at' in line] if negative else []
    creusot.require_no_fatal_diagnostics(log, expected_panic)


def run(mode, timeout=90, compiler_kind=None):
    checkout = run_receipt.checkout(ROOT)
    suite = 'buddy-owned' + ('-negative' if mode == 'negative' else '')
    kani.kani_obligations.required(suite, EXPECTED[suite])
    tool = kani.kani_install.capture(kani.TEMP)
    paths = inputs()
    before = {str(p.relative_to(ROOT)): kani.sha(p) for p in paths}
    output = kani.TEMP / 'runs' / (datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-buddy-owned-' + (compiler_kind or 'kani') + '-' + mode + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, mode)
    compiler = native_compiler(compiler_kind) if compiler_kind else None
    window = 'finite native first/last cell-byte checks' if compiler else 'first256-byte symbolic windows'
    receipt = run_receipt.write(ROOT, output, {**checkout, 'sources': before, 'staged': staged,
        'toolIdentity': tool, 'compiler': compiler, 'mode': mode,
        'scope': 'complete native single-page existing-bin acquisition, orders6/7, six pre-owned spans; '
                 'actual source, std-allocated page object and typed header, operation-specific native/opposite controls, '
                 'safe disjoint loans, ' + window + '; not provider construction, arbitrary histories, Wasm, '
                 'final release or a deductive reusable allocator contract'})
    print('Owned buddy ' + (compiler_kind or 'kani') + ' ' + mode + ': ' + str(output), flush=True)
    if compiler:
        executable = Path(compiler['path'])
        env = native_witness.environment(executable)
        command = [executable, '--edition=2024', '-Awarnings', output / 'main.rs', '-o', output / 'witness']
        if mode == 'retirement':
            command += ['--cfg', 'buddy_owned_retirement']
        with (output / 'compile.log').open('w') as log:
            result = subprocess.run([str(x) for x in command], cwd=ROOT, env=env,
                                    stdout=log, stderr=subprocess.STDOUT, timeout=90)
        verify(paths, before, tool, receipt)
        kani.require(compiler == native_compiler(compiler_kind), 'Native compiler identity changed')
        log = (output / 'compile.log').read_text()
        validate_compile(log, result.returncode, mode == 'retirement')
        if mode == 'retirement':
            print('EXPECTED_RETIREMENT_BORROW_REJECTION', flush=True)
        else:
            witness = output / 'witness'
            witness_hash = native_witness.executable_hash(witness)
            with (output / 'run.log').open('w') as log:
                result = subprocess.run([str(witness)], cwd=ROOT, env=env,
                                        stdout=log, stderr=subprocess.STDOUT, timeout=90)
            native_witness.executable_hash(witness, witness_hash)
            verify(paths, before, tool, receipt)
            kani.require(compiler == native_compiler(compiler_kind), 'Native compiler identity changed')
            log = (output / 'run.log').read_text()
            validate_native(log, result.returncode, mode == 'negative')
            (output / 'native.json').write_text(json.dumps({'witness_sha256': witness_hash,
                'compile_log_sha256': kani.sha(output / 'compile.log'),
                'run_log_sha256': kani.sha(output / 'run.log'), 'exit_code': result.returncode}, indent=2) + '\n')
            print('EXPECTED_NATIVE_REJECTION' if mode == 'negative' else 'EXECUTED_NATIVE_PASS', flush=True)
    else:
        env = kani.environment()
        env['CARGO_HOME'] = str(kani.TEMP / 'buddy-owned-cargo-home')
        env['RUSTFLAGS'] = '--edition=2024 -A dead_code -A unexpected_cfgs -A unused_variables'
        command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
            '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's', '--export-json', output / 'result.json',
            '--jobs', '2', '--output-format', 'terse']
        with (output / 'run.log').open('w') as log:
            result = subprocess.run([str(x) for x in command], cwd=ROOT, env=env,
                                    stdout=log, stderr=subprocess.STDOUT)
        verify(paths, before, tool, receipt)
        kani.EXPECTED_HARNESSES.update(EXPECTED)
        kani.NEGATIVE_CONTROLS['buddy-owned-negative'] = NEGATIVE
        summary = kani.validate_run(output, suite, result.returncode)
        print(json.dumps({'suite': suite, 'status': 'EXPERIMENTAL_UNQUALIFIED', 'summary': summary}), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=('positive', 'negative', 'native', 'all'), nargs='?', default='native')
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        # Every feasibility action retains this exact representation's native
        # true/false/borrow controls. There is no formal producer ticket yet.
        for compiler in ('production', 'kani-rust'):
            for mode in ('positive', 'negative', 'retirement'):
                run(mode, args.timeout, compiler)
        if args.action != 'native':
            for mode in ('positive', 'negative') if args.action in ('all', 'positive') else ('negative',):
                run(mode, args.timeout)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Owned buddy verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
