#!/usr/bin/env python3
"""Check complete actual retained-region source, sparse loans and compiler lifetime controls."""
from pathlib import Path
import argparse
import datetime
import fcntl
import json
import os
import re
import subprocess
import sys
import uuid

import kani
import native_witness
from provider_resource import complete_item

ROOT = kani.ROOT
REGION = kani.PLATFORM / 'memory/region.rs'
MEMORY = kani.PLATFORM / 'memory.rs'
PROOFS = ROOT / 'verification/proofs/regions/kani'
NATIVE = ROOT / 'verification/proofs/regions/native/retained_regions_borrows.rs'
SUITES = {
    'positive': ('retained_regions.rs', {'region::proofs::' + name for name in (
        'address_extent_full_domain', 'dense_constructor_and_read_projection',
        'sparse_read_checks_exact_callback_and_copy', 'dense_mutable_range_has_exact_effect_and_frame',
        'sparse_mutation_preserves_shared_hole_and_owner', 'safe_index_projections_keep_sparse_authority',
        'empty_region_constructors_and_projections')}),
    'address-negative': ('retained_regions_negative.rs', {
        'region::proofs::negative_wrapped_address_extent_is_admitted'}),
    'hole-negative': ('retained_regions_negative.rs', {
        'region::proofs::negative_readable_reborrow_admits_hole'}),
    'frame-negative': ('retained_regions_negative.rs', {
        'region::proofs::negative_mutation_changes_excluded_hole'}),
}
NEGATIVES = {
    'address-negative': 'NEGATIVE_CONTROL_REGION_ADDRESS_WRAP_ACCEPTED',
    'hole-negative': 'NEGATIVE_CONTROL_REGION_SPARSE_HOLE_ADMITTED',
    'frame-negative': 'NEGATIVE_CONTROL_REGION_HOLE_CHANGED',
}

def register():
    for name, (_, harnesses) in SUITES.items():
        kani.EXPECTED_HARNESSES['retained-regions-' + name] = harnesses
    for name, description in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['retained-regions-' + name] = description


def stage(output, suite):
    original = REGION.read_bytes()
    tail = ('\n#[cfg(kani)] mod proofs { use super::*; include!('
        + json.dumps(str(PROOFS / 'retained_regions_support.rs')) + '); include!('
        + json.dumps(str(PROOFS / SUITES[suite][0])) + '); }\n').encode()
    (output / 'region.rs').write_bytes(original + tail)
    (output / 'error.rs').write_bytes((kani.PLATFORM / 'memory/error.rs').read_bytes())
    (output / 'main.rs').write_text('mod error;\nuse error::{MemoryError as Error, MemoryResult as Result};\n'
                                   'mod region;\nfn main() {}\n')
    return {name: kani.sha(output / name) for name in ('main.rs', 'region.rs', 'error.rs')}


def sources():
    return [REGION, MEMORY, kani.PLATFORM / 'memory/error.rs', NATIVE,
            *[PROOFS / name for name in ('retained_regions_support.rs', 'retained_regions.rs',
                                        'retained_regions_negative.rs')],
            Path(__file__), Path(kani.__file__), Path(kani.__file__).with_suffix('.toml'),
            Path(__file__).with_name('provider_resource.py'), Path(native_witness.creusot.__file__),
            *native_witness.INPUTS,
            *kani.kani_obligations.INPUTS, *kani.kani_install.INPUTS]


def snapshot():
    return {str(path.relative_to(ROOT)): kani.sha(path) for path in dict.fromkeys(sources())}


def checkout():
    kani.require(not kani.git(ROOT, 'status', '--porcelain'), 'Commit retained-region source before qualification')
    kani.require(not kani.git(ROOT / 'cdk-rsx', 'status', '--porcelain'), 'Retained-region SDK is dirty')
    return {'factory': kani.git(ROOT, 'rev-parse', 'HEAD'),
            'sdk': kani.git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD')}


def unchanged(identity, before, output, staged):
    kani.require(checkout() == identity, 'Retained-region checkout changed')
    kani.require(snapshot() == before, 'Retained-region input changed')
    kani.require(staged == {name: kani.sha(output / name) for name in staged},
                 'Retained-region staging changed')


def run(suite, timeout):
    register()
    key = 'retained-regions-' + suite
    kani.kani_obligations.required(key, SUITES[suite][1])
    identity = checkout()
    before = snapshot()
    tools = kani.kani_install.capture(kani.TEMP)
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / 'runs' / (stamp + '-' + key + '-' + uuid.uuid4().hex[:8])
    output.mkdir(parents=True)
    staged = stage(output, suite)
    (output / 'inputs.json').write_text(json.dumps({
        **identity, 'sources': before, 'staged': staged, 'toolIdentity': tools,
        'scope': 'native64; whole actual region.rs with proof child; full u64 address arithmetic; '
                 'full native start/end values over initialized owned 32-byte dense/sparse objects; '
                 'not generic physical provider admission, Rust alias-model proof or Wasm execution',
    }, indent=2) + '\n')
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'retained-regions-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
               '-Z', 'unstable-options', '--harness-timeout', str(timeout) + 's',
               '--export-json', output / 'result.json']
    if suite in NEGATIVES:
        command += ['--harness', next(iter(SUITES[suite][1]))]
    print('Retained regions ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(arg) for arg in command], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    unchanged(identity, before, output, staged)
    kani.kani_install.verify(tools, kani.TEMP)
    summary = kani.validate_run(output, key, process.returncode)
    print(json.dumps({'suite': key, 'status': kani.result_status(key), 'summary': summary,
                      'output': str(output)}, indent=2), flush=True)
    return output


NATIVE_CASES = {
    'escape': (None, 'lifetime may not live long enough',
               '    let escaped = image.with_retained_region(|region| Ok(region)).unwrap();'),
    'shared': ('E0502', 'cannot borrow `cap` as mutable because it is also borrowed as immutable',
               '    cap[0] = 1;'),
    'overlap': ('E0499', 'cannot borrow `cap` as mutable more than once at a time',
                '    let second = cap.get_mut(8..24).unwrap();'),
}


def stage_native(output):
    (output / 'case.rs').write_bytes(NATIVE.read_bytes())
    (output / 'region.rs').write_bytes(REGION.read_bytes())
    (output / 'error.rs').write_bytes((kani.PLATFORM / 'memory/error.rs').read_bytes())
    (output / 'memory.rs').write_text('#[path=' + json.dumps(str(output / 'error.rs')) + '] mod error;\n'
        'pub use error::{MemoryError, MemoryResult};\n'
        'use error::{MemoryError as Error, MemoryResult as Result};\n'
        '#[path=' + json.dumps(str(output / 'region.rs')) + '] mod region;\n'
        'pub use region::{RetainedBounds, RetainedRegion, RetainedRegionMut};\n'
        + complete_item(MEMORY.read_text(), 'pub unsafe trait Memory {') + '\n')
    return {name: kani.sha(output / name) for name in ('case.rs', 'region.rs', 'error.rs', 'memory.rs')}


def validate_compile_rejection(stderr, code, case, staged):
    expected_code, expected_message, anchor = NATIVE_CASES[case]
    text = NATIVE.read_text()
    kani.require(text.count(anchor) == 1, 'Native lifetime source anchor changed')
    line = text.count('\n', 0, text.index(anchor)) + 1
    diagnostics = [json.loads(raw) for raw in stderr.splitlines() if raw.strip()]
    errors = [item for item in diagnostics if item.get('level') == 'error']
    substantive = [item for item in errors if not re.fullmatch(
        r'aborting due to 1 previous error(?:; [0-9]+ warnings? emitted)?', item.get('message', ''))]
    kani.require(code == 1 and len(substantive) == 1 and len(errors) in (1, 2),
                 'Native lifetime control must fail only its designated error')
    error = substantive[0]
    actual_code = error.get('code')
    actual_code = actual_code.get('code') if isinstance(actual_code, dict) else actual_code
    kani.require(actual_code == expected_code and error.get('message') == expected_message,
                 'Native lifetime control failed for an unrelated diagnostic')
    primaries = [span for span in error.get('spans', []) if span.get('is_primary')]
    kani.require(primaries and any(Path(span.get('file_name', '')).resolve() == staged.resolve()
                 and span.get('line_start') == line for span in primaries),
                 'Native lifetime control failed at an unrelated source location')


def native():
    identity, before = checkout(), snapshot()
    compiler = native_witness.compiler_identity()
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / ('retained-regions-native-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    env = native_witness.environment(Path(compiler['path']))
    records = {}
    for case in ('positive', *NATIVE_CASES):
        folder = output / case
        folder.mkdir()
        staged = stage_native(folder)
        executable = folder / 'witness'
        command = [compiler['path'], '--edition=2024', '--target', kani.PIN['target'],
                   '--error-format=json', '-Cpanic=unwind', '--cfg=case_' + case,
                   str(folder / 'case.rs'), '-o', str(executable)]
        if case != 'positive':
            command += ['--emit=metadata']
        with (folder / 'compile.stdout').open('wb') as stdout, (folder / 'compile.stderr').open('wb') as stderr:
            process = subprocess.run(command, cwd=folder, env=env, stdout=stdout, stderr=stderr, timeout=120)
        unchanged(identity, before, folder, staged)
        kani.require(native_witness.compiler_identity() == compiler, 'Production compiler changed')
        files = {**staged, **{name: kani.sha(folder / name) for name in ('compile.stdout', 'compile.stderr')}}
        if case == 'positive':
            kani.require(process.returncode == 0 and native_witness.regular(executable)
                         and os.access(executable, os.X_OK), 'Valid native callback context did not compile')
            files['witness'] = kani.sha(executable)
            with (folder / 'run.stdout').open('wb') as stdout, (folder / 'run.stderr').open('wb') as stderr:
                ran = subprocess.run([str(executable)], cwd=folder, env=env, stdout=stdout, stderr=stderr, timeout=30)
            kani.require(ran.returncode == 0 and (folder / 'run.stdout').read_bytes()
                         == b'retained_regions_borrow_context_ok\n', 'Valid native callback execution failed')
            files.update({name: kani.sha(folder / name) for name in ('run.stdout', 'run.stderr')})
        else:
            validate_compile_rejection((folder / 'compile.stderr').read_text(),
                                       process.returncode, case, folder / 'case.rs')
        unchanged(identity, before, folder, staged)
        kani.require(native_witness.compiler_identity() == compiler, 'Production compiler changed')
        kani.require(all(native_witness.regular(folder / name) and kani.sha(folder / name) == digest
                         for name, digest in files.items()), 'Native lifetime artifact changed')
        records[case] = {'compileExit': process.returncode, 'files': files}
        if case == 'positive':
            records[case]['runExit'] = ran.returncode
    (output / 'native.json').write_text(json.dumps({**identity, 'sources': before, 'compiler': compiler,
        'target': kani.PIN['target'],
        'cases': records, 'scope': 'actual Memory trait and region source; valid callback execution and '
        'exact Rust lifetime diagnostics; not a formal Rust alias/lifetime theorem'}, indent=2) + '\n')
    print(json.dumps({'suite': 'retained-regions-native', 'status': 'PASS',
                      'validExecution': 1, 'designatedCompileRejections': len(NATIVE_CASES),
                      'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', *SUITES), nargs='?', default='all')
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    kani.TEMP.mkdir(exist_ok=True)
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        for suite in SUITES if args.suite == 'all' else (() if args.suite == 'native' else (args.suite,)):
            run(suite, args.timeout)
        if args.suite in ('all', 'native'):
            native()


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Retained-region proof refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
