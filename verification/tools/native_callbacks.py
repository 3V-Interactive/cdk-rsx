#!/usr/bin/env python3
"""Bounded actual no-growth VecMemory callbacks and exact native borrow controls."""
from pathlib import Path
import argparse
import datetime
import fcntl
import hashlib
import json
import os
import re
import resource
import subprocess
import sys
import tomllib
import uuid

import kani
import native_witness
import run_receipt

ROOT = kani.ROOT
MEMORY = kani.PLATFORM / 'memory.rs'
COMPONENTS = [MEMORY, *[kani.PLATFORM / ('memory/' + name + '.rs')
                       for name in ('error', 'region', 'page_pool')]]
PROOFS = ROOT / 'verification/proofs/provider/kani'
SUPPORT = PROOFS / 'native_callbacks_support.rs'
NATIVE = ROOT / 'verification/proofs/provider/native/native_callbacks_borrows.rs'
MANIFEST = Path(__file__).with_suffix('.toml')
PREFIX = 'memory::proofs::'
FIXTURE_LOOP = '_RNvNtNtCs92CoSSnyEbs_4main6memory6proofs7fixture.0'
INITIALIZE_LOOP = '_RNvMs_NtNtCs92CoSSnyEbs_4main6memory9page_poolINtB4_4PoolNtB6_10VecBackingE10initializeB8_.0'
SUITES = {
    'initialization-research': ('native_callbacks_feasibility.rs', {PREFIX + 'actual_native_initialization_frontend'}),
    'bounds-research': ('native_callbacks_feasibility.rs', {PREFIX + 'actual_native_bounds_frontend'}),
    'dense-positive': ('native_callbacks_dense.rs', {PREFIX + name for name in (
        'actual_dense_callback_reads_owned_windows_and_returns_result',
        'actual_dense_callback_frames_loans_rejoins_owner_and_returns_error')}),
    'dense-window-negative': ('native_callbacks_dense.rs', {PREFIX + 'negative_actual_dense_callback_uses_buffer_origin_for_window'}),
    'dense-frame-negative': ('native_callbacks_dense.rs', {PREFIX + 'negative_actual_dense_callback_changes_neighbor'}),
    'rejection-positive': ('native_callbacks.rs', {PREFIX + 'wrong_sized_retained_image_rejects_without_changing_owner'}),
    'sparse-research': ('native_callbacks.rs', {PREFIX + name for name in (
        'actual_callback_root_store_windows_and_rejections',
        'actual_mutable_callback_frames_live_loans_and_rejoins_owner',
        'actual_mutable_callback_root_store_windows')}),
    'runtime-negative-research': ('native_callbacks_negative.rs', {PREFIX + 'negative_actual_callback_admits_runtime'}),
    'control-negative-research': ('native_callbacks_negative.rs', {PREFIX + 'negative_actual_callback_admits_control'}),
    'hole-negative-research': ('native_callbacks_negative.rs', {PREFIX + 'negative_actual_callback_admits_free_hole'}),
    'frame-negative-research': ('native_callbacks_negative.rs', {PREFIX + 'negative_actual_callback_changes_neighbor'}),
}
NEGATIVES = {
    'dense-window-negative': 'NEGATIVE_CONTROL_ACTUAL_DENSE_CALLBACK_WRONG_WINDOW_ORIGIN',
    'dense-frame-negative': 'NEGATIVE_CONTROL_ACTUAL_DENSE_CALLBACK_NEIGHBOR_CHANGED',
    'runtime-negative-research': 'NEGATIVE_CONTROL_NATIVE_CALLBACK_RUNTIME_ADMITTED',
    'control-negative-research': 'NEGATIVE_CONTROL_NATIVE_CALLBACK_CONTROL_ADMITTED',
    'hole-negative-research': 'NEGATIVE_CONTROL_NATIVE_CALLBACK_FREE_HOLE_ADMITTED',
    'frame-negative-research': 'NEGATIVE_CONTROL_NATIVE_CALLBACK_RUNTIME_NEIGHBOR_CHANGED',
}
CASES = {
    'dense_reborrow': ('E0502', 'cannot borrow `cap` as immutable because it is also borrowed as mutable',
        '        let admitted_again = cap.as_region();'),
    'escape': (None, 'lifetime may not live long enough',
        '    let escaped = image.with_retained_region(|region| Ok(region)).unwrap();'),
    'shared': ('E0502', 'cannot borrow `cap` as mutable because it is also borrowed as immutable',
        '        cap[PAGE] = 1;'),
    'overlap': ('E0499', 'cannot borrow `cap` as mutable more than once at a time',
        '        let second = cap.get_mut(PAGE + 8..PAGE + 24).unwrap();'),
}


def register():
    # A component-local reviewed manifest avoids changing the common inventory
    # while independent workers add their suites. The same validator is used.
    for name, (_, harnesses) in SUITES.items():
        kani.EXPECTED_HARNESSES['native-callbacks-' + name] = harnesses
    for name, description in NEGATIVES.items():
        kani.NEGATIVE_CONTROLS['native-callbacks-' + name] = description


def sources():
    # Complete imported runner closure is captured conservatively. This also
    # captures the production-compiler bridge and all recursive helper changes.
    helpers = [p for p in (ROOT / 'verification/tools').iterdir()
               if p.is_file() and p.suffix in ('.py', '.toml', '.nix', '.patch')]
    return list(dict.fromkeys([*COMPONENTS, SUPPORT, PROOFS / 'native_callbacks.rs',
        PROOFS / 'native_callbacks_negative.rs', PROOFS / 'native_callbacks_feasibility.rs', PROOFS / 'native_callbacks_dense.rs', NATIVE, MANIFEST, *helpers,
        ROOT / 'cdk-rsx/ver1/rust-toolchain.toml']))


def snapshot():
    return {str(p.relative_to(ROOT)): kani.sha(p) for p in sources()}


def local_manifest(before):
    source = MANIFEST.read_bytes()
    kani.require(hashlib.sha256(source).hexdigest() == before[str(MANIFEST.relative_to(ROOT))],
                 'Actual callback manifest changed after source capture')
    return tomllib.loads(source.decode())


def stage(output, suite=None):
    (output / 'memory').mkdir()
    for source in COMPONENTS[1:]:
        (output / 'memory' / source.name).write_bytes(source.read_bytes())
    if suite is None:
        tail = '\n#[path="memory/native_fixture.rs"] pub mod native_fixture;\n'
        (output / 'memory/native_fixture.rs').write_bytes(SUPPORT.read_bytes())
        (output / 'main.rs').write_bytes(NATIVE.read_bytes())
    else:
        tail = ('\n#[cfg(kani)] mod proofs { include!(' + json.dumps(str(SUPPORT)) + '); include!('
                + json.dumps(str(PROOFS / SUITES[suite][0])) + '); }\n')
        (output / 'main.rs').write_text('#![allow(dead_code,unexpected_cfgs)]\nmod memory;\nfn main() {}\n')
    (output / 'memory.rs').write_bytes(MEMORY.read_bytes() + tail.encode())
    return {str(p.relative_to(output)): kani.sha(p) for p in output.rglob('*') if p.is_file()}


def unchanged(before, receipt, tools=None):
    receipt.verify()
    kani.require(snapshot() == before, 'Actual callback inputs changed')
    if tools is not None:
        kani.kani_install.verify(tools, kani.TEMP)


def output_dir(label):
    stamp = datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
    output = kani.TEMP / ('native-callbacks-' + label + '-' + stamp + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    return output


def run(suite, timeout):
    key = 'native-callbacks-' + suite
    run_receipt.checkout(ROOT)
    before = snapshot()
    manifest = local_manifest(before)
    kani.kani_obligations.required(key, SUITES[suite][1], manifest=manifest)
    tools = kani.kani_install.capture(kani.TEMP)
    output = output_dir(suite)
    staged = stage(output, suite)
    if suite.startswith('dense-'):
        scope = ('native64 actual dense VecMemory callback; arbitrary initialized 32-byte Vec, safe '
                 'disjoint subloans split inside admitted whole-buffer capability, eight mutation '
                 'offsets, full native read range arithmetic and exact window values; exact native '
                 'Ok/Err passthrough and byte frames; not sparse VecBounds admission')
        representation = 'ordinary Vec<u8> with 32 initialized bytes'
    elif suite == 'rejection-positive':
        scope = ('native64 actual initialization/reopen rejection of a 65537-byte partial-page '
                 'Vec; full native query index over that object; unchanged owner and bytes')
        representation = 'ordinary Vec<u8> with 65537 initialized bytes'
    else:
        scope = ('native64 actual provider/region source, five preallocated pages; callback research '
                 'assumes explicit reviewed saved-image fields; native exact image/reopen evidence '
                 'is complementary, not a formal history bridge; no growth/release/arbitrary histories')
        representation = ('ordinary Vec<u8> for actual initialization' if suite == 'initialization-research'
                          else 'safe Vec<[u8;8]>::into_flattened; not arbitrary allocation histories')
    receipt = run_receipt.write(ROOT, output, {'sources': before, 'staged': staged, 'toolIdentity': tools,
        'hostStackBytes': list(resource.getrlimit(resource.RLIMIT_STACK)),
        'loopUnwind': {'default': 10, INITIALIZE_LOOP: 50, FIXTURE_LOOP: 50},
        'objectRepresentation': representation,
        'scope': scope + '; concrete native byte/access checks under Kani model, not a generic Rust '
                         'provenance, Wasm RuntimePages or allocator-growth theorem'})
    env = kani.environment()
    env['CARGO_HOME'] = str(kani.TEMP / 'native-callbacks-cargo-home')
    env['RUSTFLAGS'] = '--edition=2024 -A dead_code --check-cfg=cfg(test)'
    command = [kani.LAUNCHER / 'kani', output / 'main.rs', '--target-dir', output / 'target',
               '-Z', 'unstable-options', '--exact', '--harness-timeout', str(timeout) + 's',
               '--export-json', output / 'result.json']
    for harness in sorted(SUITES[suite][1]):
        command += ['--harness', harness]
    # Keep all unwinding assertions: 50 only for the real 48-word free-summary
    # initializer; every other loop retains the smaller checked bound.
    if suite.endswith('-research'):
        command += ['--cbmc-args', '--unwindset', INITIALIZE_LOOP + ':50,' + FIXTURE_LOOP + ':50']
    else:
        command += ['--default-unwind', '10']
    print('Actual native callbacks ' + suite + ': ' + str(output), flush=True)
    with (output / 'run.log').open('w') as log:
        process = subprocess.run([str(x) for x in command], cwd=ROOT, env=env,
                                 stdout=log, stderr=subprocess.STDOUT)
    unchanged(before, receipt, tools)
    summary = kani.validate_run(output, key, process.returncode, manifest=manifest)
    print(json.dumps({'suite': key, 'status': kani.result_status(key), 'summary': summary,
                      'output': str(output)}, indent=2), flush=True)
    return output


def validate_rejection(stderr, code, case, staged):
    expected_code, expected_message, anchor = CASES[case]
    source = NATIVE.read_text()
    kani.require(source.count(anchor) == 1, 'Native callback source anchor changed')
    line = source.count('\n', 0, source.index(anchor)) + 1
    diagnostics = [json.loads(raw) for raw in stderr.splitlines() if raw.strip()]
    errors = [item for item in diagnostics if item.get('level') == 'error']
    substantive = [item for item in errors if not re.fullmatch(
        r'aborting due to 1 previous error(?:; [0-9]+ warnings? emitted)?', item.get('message', ''))]
    kani.require(code == 1 and len(substantive) == 1 and len(errors) in (1, 2),
                 'Native callback control must fail only its designated diagnostic')
    error = substantive[0]
    actual_code = error.get('code')
    actual_code = actual_code.get('code') if isinstance(actual_code, dict) else actual_code
    kani.require(actual_code == expected_code and error.get('message') == expected_message,
                 'Native callback control failed for an unrelated error')
    kani.require(any(span.get('is_primary') and Path(span.get('file_name', '')).resolve() == staged.resolve()
        and span.get('line_start') == line for span in error.get('spans', [])),
        'Native callback control failed at unrelated source')


def native():
    run_receipt.checkout(ROOT)
    before, compiler = snapshot(), native_witness.compiler_identity()
    output = output_dir('native')
    env = native_witness.environment(Path(compiler['path']))
    records = {}
    for case in ('positive', *CASES):
        folder = output / case
        folder.mkdir()
        staged = stage(folder)
        receipt = run_receipt.write(ROOT, folder, {'sources': before, 'staged': staged, 'compiler': compiler,
            'scope': 'complete unchanged actual Memory/VecMemory/VecBounds/Region/Pool native '
                     'compile and finite execution; exact borrow rejections, not formal alias theorem'})
        executable = folder / 'witness'
        command = [compiler['path'], '--edition=2024', '--target', kani.PIN['target'], '--error-format=json',
                   '-Cpanic=unwind', '--cfg=case_' + case, folder / 'main.rs', '-o', executable]
        if case != 'positive':
            command += ['--emit=metadata']
        with (folder / 'compile.stdout').open('wb') as stdout, (folder / 'compile.stderr').open('wb') as stderr:
            result = subprocess.run([str(x) for x in command], cwd=folder, env=env,
                                    stdout=stdout, stderr=stderr, timeout=120)
        unchanged(before, receipt)
        kani.require(native_witness.compiler_identity() == compiler, 'Native compiler changed')
        files = {**staged, **{name: kani.sha(folder / name) for name in ('compile.stdout', 'compile.stderr')}}
        if case == 'positive':
            kani.require(result.returncode == 0 and native_witness.regular(executable)
                         and os.access(executable, os.X_OK), 'Valid actual callback context did not compile')
            files['witness'] = kani.sha(executable)
            with (folder / 'run.stdout').open('wb') as stdout, (folder / 'run.stderr').open('wb') as stderr:
                ran = subprocess.run([str(executable)], cwd=folder, env=env,
                                     stdout=stdout, stderr=stderr, timeout=30)
            kani.require(ran.returncode == 0 and (folder / 'run.stdout').read_bytes()
                         == b'actual_native_callback_context_ok\n', 'Valid actual callback execution failed')
            files.update({name: kani.sha(folder / name) for name in ('run.stdout', 'run.stderr')})
        else:
            validate_rejection((folder / 'compile.stderr').read_text(), result.returncode, case, folder / 'main.rs')
        unchanged(before, receipt)
        kani.require(native_witness.compiler_identity() == compiler, 'Native compiler changed')
        kani.require(all(native_witness.regular(folder / name) and kani.sha(folder / name) == digest
                         for name, digest in files.items()), 'Actual callback artifact changed')
        records[case] = {'compileExit': result.returncode, 'files': files}
    (output / 'native.json').write_text(json.dumps({'sources': before, 'compiler': compiler,
        'cases': records, 'target': kani.PIN['target']}, indent=2) + '\n')
    print(json.dumps({'suite': 'native-callbacks-native', 'status': 'PASS', 'validExecution': 1,
        'designatedCompileRejections': len(CASES), 'output': str(output)}, indent=2), flush=True)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('suite', choices=('all', 'native', *SUITES), nargs='?', default='all')
    parser.add_argument('--timeout', type=int, default=90)
    args = parser.parse_args()
    register()
    with (kani.TEMP / '.kani-runner.lock').open('w') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        if args.suite in ('all', 'native'):
            native()
        for suite in [key for key in SUITES if not key.endswith('-research')] if args.suite == 'all' else (() if args.suite == 'native' else (args.suite,)):
            run(suite, args.timeout)


if __name__ == '__main__':
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, BlockingIOError) as error:
        print('Verification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
