#!/usr/bin/env python3
"""Actual Tripwire source windows and initialized publication; no source laws assumed."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import subprocess
import sys
import tomllib
import uuid

import kani
import run_receipt
import native_witness
from provider_resource import complete_item

ROOT = kani.ROOT
PROOFS = ROOT / 'verification/proofs/tripwire-window'
SDK = ROOT / 'cdk-rsx/ver1/crates/cdk-rsx-tripwire/src'
MANIFEST = Path(__file__).with_suffix('.toml')
SUITES = {'windows': ('window', 'windows.rs', (
    'actual_nested_windows_keep_original_source_and_checked_extents',
    'actual_checked_arithmetic_rejects_overflow_even_for_unadmitted_internal_seed')),
    'reads': ('window', 'reads.rs', ('actual_slice_source_window_reads_have_exact_bytes_origin_and_frames',
        'actual_slice_source_initializes_exact_uninitialized_destination_and_rejoins_owner')),
    'publication': ('view', 'publication.rs', ('actual_read_in_publishes_exact_slice_source_bytes',
        'actual_read_in_rejects_partial_error_without_publishing_an_owner',
        'actual_read_in_rejects_equal_length_foreign_origin',
        'actual_read_in_rejects_same_start_short_initialized_span'))}
NEGATIVES = {
    'origin-negative': ('window', 'negative_windows.rs', 'negative_nested_absolute_loses_the_original_source_origin', 'NEGATIVE_CONTROL_TRIPWIRE_WINDOW_ORIGIN'),
    'overflow-negative': ('window', 'negative_windows.rs', 'negative_absolute_wraps_the_relative_end', 'NEGATIVE_CONTROL_TRIPWIRE_WINDOW_OVERFLOW'),
    'partial-negative': ('view', 'negative_publication.rs', 'negative_partial_source_error_publishes_the_owner', 'NEGATIVE_CONTROL_TRIPWIRE_PARTIAL_PUBLICATION'),
    'foreign-negative': ('view', 'negative_publication.rs', 'negative_foreign_equal_length_span_publishes_the_destination', 'NEGATIVE_CONTROL_TRIPWIRE_FOREIGN_PUBLICATION'),
    'short-negative': ('view', 'negative_publication.rs', 'negative_same_start_short_span_publishes_the_full_destination', 'NEGATIVE_CONTROL_TRIPWIRE_SHORT_PUBLICATION'),
}
for label, (module, file, name, _) in NEGATIVES.items():
    SUITES[label] = (module, file, (name,))
BODY_CONTROLS = {
    'new': ('window.rs', 'pub fn new(', 'range.end.checked_sub(range.start).ok_or(Error::Bounds)?', 'range.end.wrapping_sub(range.start)'),
    'slice': ('window.rs', 'pub fn slice(', '            start,', '            start: 0,'),
    'absolute': ('window.rs', 'fn absolute(', 'offset.checked_add(length).ok_or(Error::Bounds)?', 'offset.wrapping_add(length)'),
    'pointer': ('view.rs', 'pub fn read_in<A: Allocator>', 'initialized.as_mut_ptr() != expected_pointer || ', ''),
    'length': ('view.rs', 'pub fn read_in<A: Allocator>', ' || initialized.len() != self.length', ''),
    'source': ('source.rs', 'impl Source for SliceSource', 'self.bytes.get(offset..end)', 'self.bytes.get(0..end)'),
}
SCOPE = ('actual complete Tripwire SourceWindow and Source/SliceSource modules; native64 full-domain '
         'checked window arithmetic and source object identity; stable LengthSource arithmetic fixture, '
         'no physical authority or arbitrary Source content laws; internal malformed seed is arithmetic only; '
         'concrete 12-byte SliceSource with 0..4-byte reads/initialized destination frames; '
         'actual complete BytesView/read_in with Global and 8-byte source,0..4-byte owned publication; '
         'partial-error/equal-length foreign/same-start-short source rejection; '
         'standard Kani allocator/Vec/MaybeUninit semantics remain TCB; no allocation-failure or '
         'generic Source initialization/law theorem; no IC, Wasm ABI, generated message, Wire parser or UTF-8 theorem')


def require(condition, message):
    kani.require(condition, 'Tripwire window: ' + message)


def register():
    for suite, (module, _, names) in SUITES.items():
        kani.EXPECTED_HARNESSES['tripwire-window-' + suite] = {module + '::proofs::' + name for name in names}
    for suite, (_, _, _, marker) in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['tripwire-window-' + suite] = marker


def files(suite):
    module, proof, _ = SUITES[suite]
    values = {'error.rs': (SDK / 'error/mod.rs').read_bytes(),
        'source.rs': (SDK / 'source/mod.rs').read_bytes(),
        'window.rs': (SDK / 'window/mod.rs').read_bytes(),
        'view.rs': (SDK / 'view/mod.rs').read_bytes()}
    values[module + '.rs'] += ('\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / 'kani' / proof)) + '); }\n').encode()
    values['main.rs'] = b'#![feature(allocator_api)]\n#![allow(dead_code)]\nextern crate alloc;\nmod error; pub use error::Error;\nmod source; pub use source::{Source,SliceSource};\nmod window; pub use window::SourceWindow;\nmod view; pub use view::BytesView;\nfn main(){}\n'
    return values


def stage(output, suite):
    for name, data in files(suite).items():
        (output / name).write_bytes(data)
    return {name: kani.sha(output / name) for name in files(suite)}


def verify_stage(output, suite):
    require(all(run_receipt.regular(output / name) and (output / name).read_bytes() == data
        for name, data in files(suite).items()), 'exact actual source changed')


def sources():
    helpers = [path for path in (ROOT / 'verification/tools').iterdir()
        if path.is_file() and path.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([*helpers, *sorted(path for path in PROOFS.rglob('*') if path.is_file()),
        *(SDK / name for name in ('source/mod.rs', 'window/mod.rs', 'view/mod.rs', 'error/mod.rs', 'lib.rs')),
        ROOT / 'cdk-rsx/ver1/rust-toolchain.toml']))


def snapshot(paths):
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in paths}


def directory(label):
    output = kani.TEMP / ('tripwire-window-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
        + '-' + label + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def validate_report(report, suite, code, manifest):
    key = 'tripwire-window-' + suite
    summary = kani.validate_report(report, key, code, manifest=manifest)
    if suite in NEGATIVES:
        required = kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
        marker = kani.kani_obligations.normalized(json.dumps(NEGATIVES[suite][3]))
        designated = [item for rows in required.values() for item in rows if item.category == 'assertion' and item.description == marker]
        failed = [check for row in report['verification_results']['results'] for check in row['checks'] if check['status'] == 'Failure']
        require(len(designated) == 1 and len(failed) == 1 and kani.kani_obligations.check_identity(failed[0]) == designated[0],
            'negative failed away from designated source assertion')
    return summary


def run(suite):
    register()
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    raw = MANIFEST.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == before[str(MANIFEST.relative_to(ROOT))], 'manifest changed')
    manifest = tomllib.loads(raw.decode())
    key = 'tripwire-window-' + suite
    kani.kani_obligations.required(key, kani.EXPECTED_HARNESSES[key], manifest=manifest)
    identity = kani.kani_install.capture(kani.TEMP)
    output = directory(suite)
    staged = stage(output, suite)
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'tripwire-window-kani-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target', '-Z', 'unstable-options',
        '--harness-timeout', '90s', '--exact', '--export-json', output / 'result.json']
    for name in sorted(kani.EXPECTED_HARNESSES[key]):
        command += ['--harness', name]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'toolIdentity': identity,
        'scope': SCOPE, 'suite': suite, 'command': list(map(str, command)), 'manifest_sha256': kani.sha(MANIFEST),
        'environment': {name: env[name] for name in ('CARGO_HOME', 'RUSTFLAGS', 'RUSTUP_HOME', 'RUSTUP_TOOLCHAIN')}})
    print('Tripwire window', suite, output, flush=True)
    with (output / 'run.log').open('w') as log:
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    receipt.verify()
    require(snapshot(paths) == before, 'source input changed')
    verify_stage(output, suite)
    kani.kani_install.verify(identity, kani.TEMP)
    require(run_receipt.regular(output / 'result.json') and run_receipt.regular(output / 'run.log'), 'missing formal output')
    kani.validate_diagnostics((output / 'run.log').read_text())
    summary = validate_report(json.loads((output / 'result.json').read_text()), suite, result.returncode, manifest)
    print(json.dumps({'suite': suite, 'summary': summary, 'output': str(output), 'child_exit_code': result.returncode}), flush=True)
    return output


def body_control(kind):
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory(kind + '-body-control')
    staged = stage(output, 'windows')
    filename, anchor, old, new = BODY_CONTROLS[kind]
    path = output / filename
    source = path.read_text()
    method = complete_item(source, anchor)
    require(old in method, 'body control anchor changed')
    changed = method.replace(old, new, 1)
    require(changed != method, 'body control did not alter actual method')
    path.write_text(source.replace(method, changed, 1))
    staged[filename] = kani.sha(path)
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged,
        'control': 'resealed altered original method: ' + kind})
    try:
        verify_stage(output, 'windows')
    except RuntimeError as error:
        require(str(error) == 'Tripwire window: exact actual source changed', 'unrelated source rejection')
        receipt.verify()
        require(snapshot(paths) == before, 'body-control input changed')
        print('EXPECTED_TRIPWIRE_' + kind.upper() + '_BODY_REJECTION', output, flush=True)
        return output
    raise RuntimeError('altered actual method was admitted')


def native_staged():
    expected = files('windows')
    expected['main.rs'] = expected['main.rs'].replace(b'fn main(){}',
        ('include!(' + json.dumps(str(PROOFS / 'native/main.rs')) + ');').encode())
    return expected


def verify_native(ticket, paths, before):
    require(set(ticket) == {'output','record_sha256','qualification'}, 'native ticket fields differ')
    output = Path(ticket['output'])
    record = output / 'native.json'
    require(run_receipt.regular(record) and kani.sha(record) == ticket['record_sha256'], 'native original record changed')
    data = ticket['qualification']
    require(json.loads(record.read_text()) == data and set(data) == {
        'checkout','sources','compiler','files','compile_exit_code','run_exit_code'}, 'native metadata differs')
    require(all(type(data[key]) is int and data[key] == 0 for key in ('compile_exit_code','run_exit_code')), 'native execution did not succeed')
    require(data['sources'] == before == snapshot(paths), 'native original sources differ')
    require(data['checkout'] == native_witness.checkout_identity() and data['compiler'] == native_witness.compiler_identity(),
        'native checkout/compiler differs')
    expected = native_staged()
    require(set(data['files']) == set(expected) | {'inputs.json','witness','compile.stdout','compile.stderr','run.stdout','run.stderr'},
        'native artifact inventory differs')
    require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest for name,digest in data['files'].items()),
        'native original artifact changed')
    require(all((output / name).read_bytes() == value for name,value in expected.items()), 'native canonical staged source differs')
    native_witness.executable_hash(output / 'witness', data['files']['witness'])
    require((output / 'run.stdout').read_bytes() == b'TRIPWIRE_WINDOW_NATIVE_OK\n' and not (output / 'run.stderr').read_bytes(),
        'native exact output differs')
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())


def native():
    run_receipt.checkout(ROOT)
    paths = sources()
    before = snapshot(paths)
    output = directory('native')
    staged = stage(output, 'windows')
    main = output / 'main.rs'
    main.write_bytes(native_staged()['main.rs'])
    staged['main.rs'] = kani.sha(main)
    compiler = native_witness.compiler_identity()
    executable = Path(compiler['path'])
    env = native_witness.environment(executable)
    env['TRIPWIRE_PROOFS'] = str(PROOFS)
    artifact = output / 'witness'
    command = [str(executable), '--edition=2024', '--target', kani.PIN['target'], str(main), '-o', str(artifact)]
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'compiler': compiler,
        'command': command, 'environment': {'TRIPWIRE_PROOFS': str(PROOFS)},
        'scope': 'finite production-compiler native executions of actual complete source/window/view modules; no whole SDK/generated message/IC theorem'})
    sealed = {**staged, 'inputs.json': kani.sha(output / 'inputs.json')}
    def unchanged():
        receipt.verify()
        require(snapshot(paths) == before and native_witness.compiler_identity() == compiler, 'native source/compiler changed')
        require(all(run_receipt.regular(output / name) and kani.sha(output / name) == digest for name,digest in sealed.items()), 'native artifact changed')
    unchanged()
    with (output / 'compile.stdout').open('w') as stdout, (output / 'compile.stderr').open('w') as stderr:
        compiled = subprocess.run(command, cwd=output, env=env, stdout=stdout, stderr=stderr, timeout=120)
    require(compiled.returncode == 0, 'production native compile failed')
    native_witness.creusot.require_no_fatal_diagnostics((output / 'compile.stderr').read_text(), ())
    sealed.update({name: kani.sha(output / name) for name in ('witness','compile.stdout','compile.stderr')})
    native_witness.executable_hash(artifact, sealed['witness'])
    unchanged()
    with (output / 'run.stdout').open('w') as stdout, (output / 'run.stderr').open('w') as stderr:
        ran = subprocess.run([str(artifact)], cwd=output, env=env, stdout=stdout, stderr=stderr, timeout=30)
    unchanged()
    require(ran.returncode == 0 and (output / 'run.stdout').read_text() == 'TRIPWIRE_WINDOW_NATIVE_OK\n'
        and not (output / 'run.stderr').read_bytes(), 'native window/publication witness failed')
    sealed.update({name: kani.sha(output / name) for name in ('run.stdout','run.stderr')})
    record = {'checkout': native_witness.checkout_identity(), 'sources': before, 'compiler': compiler,
        'files': sealed, 'compile_exit_code': compiled.returncode, 'run_exit_code': ran.returncode}
    (output / 'native.json').write_text(json.dumps(record, indent=2) + '\n')
    ticket = {'output': str(output), 'record_sha256': kani.sha(output / 'native.json'), 'qualification': record}
    unchanged()
    verify_native(ticket, paths, before)
    (output / 'ticket.json').write_text(json.dumps(ticket, indent=2) + '\n')
    print('TRIPWIRE_NATIVE_PASS', json.dumps({'output': str(output), 'record_sha256': ticket['record_sha256']}), flush=True)
    return ticket


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', 'body-controls', *SUITES), nargs='?', default='all')
    args = parser.parse_args()
    with (kani.TEMP / '.tripwire-window.lock').open('w') as lease:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'):
            native()
        if args.suite in ('all', 'body-controls'):
            for kind in BODY_CONTROLS:
                body_control(kind)
        for suite in SUITES if args.suite == 'all' else (() if args.suite in ('native','body-controls') else (args.suite,)):
            run(suite)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError, ValueError, KeyError) as error:
        print('Tripwire window refused:', error, file=sys.stderr)
        sys.exit(1)
