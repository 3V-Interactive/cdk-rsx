#!/usr/bin/env python3
"""Qualify builtin-index erasure, logical frames and exact mutation controls."""
from pathlib import Path
import datetime
import fcntl
import json
import subprocess
import sys
import uuid

import creusot
import creusot_frontend
import creusot_report
import native_witness

FIXTURE = creusot.ROOT / 'verification/proofs/toolchain/creusot/indexing.rs'
NATIVE_FIXTURE = FIXTURE.with_name('indexing_native.rs')
NATIVE_WITNESSES = ((NATIVE_FIXTURE,
    'INDEX_READ_AFTER_EFFECT; EACH_BOUNDS_CHECK_BEFORE_NEXT_INDEX; ASSIGNMENT_RHS_FIRST'),)
FUNCTIONS = ('checked_read', 'checked_write', 'checked_combine', 'checked_nested', 'checked_selected_array',
             'checked_read_after_index', 'checked_read_after_index_spelled', 'read_after_index_client',
             'checked_nested_read_effect', 'checked_nested_write_effect', 'checked_nested_compound_effect')
EXPECTED = creusot_frontend.expected_reports(FUNCTIONS)
LOGICAL_NEGATIVES = {'wrong-read-result': 'read_after_index_client/proof.json'}
TRANSLATION_MODULES = ('translation', 'order_translation', 'overload_translation')


def changed(source, old, new):
    creusot.require(source.count(old) == 1, 'Index fixture mutation anchor changed')
    return source.replace(old, new)


def cases(source):
    return [
        ('logical', source, 'proof', None),
        ('wrong-read-result', changed(source, 'assert!(first_result == 1u64);',
            'assert!(first_result == 99u64);'), 'proof', None),
        ('effects', source, 'translation', None),
        ('effect-order', source, 'order_translation', None),
        ('overloaded', source, 'overload_translation', None),
        ('read-base-copy', changed(source,
            '''fn checked_read_after_index(mut words: [u64; 1]) -> u64 {
        words[{ words[0] = 1; 0usize }]
    }''',
            '''fn checked_read_after_index(mut words: [u64; 1]) -> u64 {
        let saved = words;
        saved[{ words[0] = 1; 0usize }]
    }'''), 'proof', 'proof::checked_read_after_index'),
        ('nested-read-bounds-order', changed(source,
            '''fn checked_nested_read_effect(words: &[[u64; 1]; 1], row: usize, calls: &mut usize) -> u64 {
        words[row][{ *calls += 1; 0usize }]
    }''',
            '''fn checked_nested_read_effect(words: &[[u64; 1]; 1], row: usize, calls: &mut usize) -> u64 {
        let column = { *calls += 1; 0usize };
        words[row][column]
    }'''), 'proof', 'proof::checked_nested_read_effect'),
        ('nested-write-bounds-order', changed(source,
            '''fn checked_nested_write_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
        words[row][{ *calls += 1; 0usize }] = 7;
    }''',
            '''fn checked_nested_write_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
        let column = { *calls += 1; 0usize };
        words[row][column] = 7;
    }'''), 'proof', 'proof::checked_nested_write_effect'),
        ('nested-compound-bounds-order', changed(source,
            '''fn checked_nested_compound_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
        words[row][{ *calls += 1; 0usize }] |= 7;
    }''',
            '''fn checked_nested_compound_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
        let column = { *calls += 1; 0usize };
        words[row][column] |= 7;
    }'''), 'proof', 'proof::checked_nested_compound_effect'),
        ('overloaded-read-call', changed(source,
            'fn checked_overloaded_read(words: &Indexed, index: usize) -> u64 { words[index] }',
            'fn checked_overloaded_read(words: &Indexed, index: usize) -> u64 { words.words[index] }'),
            'overload_translation', 'overload_translation::checked_overloaded_read'),
        ('overloaded-write-call', changed(source,
            'fn checked_overloaded_write(words: &mut Indexed, index: usize, value: u64) { words[index] = value; }',
            'fn checked_overloaded_write(words: &mut Indexed, index: usize, value: u64) { words.words[index] = value; }'),
            'overload_translation', 'overload_translation::checked_overloaded_write'),
        ('read-index', changed(source,
            'fn checked_read(words: &[u64; 8], index: usize) -> u64 { words[index] }',
            'fn checked_read(words: &[u64; 8], index: usize) -> u64 { words[(index + 1) % 8] }'),
            'proof', 'proof::checked_read'),
        ('store-value', changed(source,
            'fn checked_write(words: &mut [u64; 8], index: usize, value: u64) { words[index] = value; }',
            'fn checked_write(words: &mut [u64; 8], index: usize, value: u64) { words[index] = value ^ 1; }'),
            'proof', 'proof::checked_write'),
        ('rmw-operator', changed(source,
            'fn checked_combine(words: &mut [u64; 8], index: usize, value: u64) { words[index] |= value; }',
            'fn checked_combine(words: &mut [u64; 8], index: usize, value: u64) { words[index] ^= value; }'),
            'proof', 'proof::checked_combine'),
        ('nested-index', changed(source,
            'fn checked_nested(words: &[[u64; 8]; 2], row: usize, column: usize) -> u64 { words[row][column] }',
            'fn checked_nested(words: &[[u64; 8]; 2], row: usize, column: usize) -> u64 { words[0][column] }'),
            'proof', 'proof::checked_nested'),
        ('selected-array', changed(source,
            '''fn checked_selected_array(left: &mut [u64; 8], right: &mut [u64; 8], index: usize, value: u64) {
        left[index] = value;
    }''',
            '''fn checked_selected_array(left: &mut [u64; 8], right: &mut [u64; 8], index: usize, value: u64) {
        right[index] = value;
    }'''), 'proof', 'proof::checked_selected_array'),
        ('repeated-effect', changed(source,
            '''fn checked_effectful(words: &mut [u64; 8], calls: &mut usize, index: usize, value: u64) {
        words[advance(calls, index)] |= value;
    }''',
            '''fn checked_effectful(words: &mut [u64; 8], calls: &mut usize, index: usize, value: u64) {
        advance(calls, index);
        words[advance(calls, index)] |= value;
    }'''), 'translation', 'translation::checked_effectful'),
        ('reordered-effects', changed(source,
            '''fn checked_ordered(words: &[u64; 8], trace: &mut usize) -> u64 {
        words[mark(trace, 1)] + words[mark(trace, 2)]
    }''',
            '''fn checked_ordered(words: &[u64; 8], trace: &mut usize) -> u64 {
        words[mark(trace, 2)] + words[mark(trace, 1)]
    }'''), 'translation', 'translation::checked_ordered'),
        ('weakened-bounds', changed(source,
            'fn checked_unchecked(words: &[u64; 8], index: usize) -> u64 { words[index] }',
            'fn checked_unchecked(words: &[u64; 8], index: usize) -> u64 { words.get(index).copied().unwrap_or(0) }'),
            'translation', 'translation::checked_unchecked'),
        ('receiver-order', changed(source,
            'fn checked_receiver(words: &[u64; 8], trace: &mut usize) -> u64 { receiver(words, trace)[mark(trace, 2)] }',
            'fn checked_receiver(words: &[u64; 8], trace: &mut usize) -> u64 { let index = mark(trace, 2); receiver(words, trace)[index] }'),
            'order_translation', 'order_translation::checked_receiver'),
        ('assignment-order', changed(source,
            'fn checked_assignment_order(words: &mut [u64; 8], trace: &mut usize) { words[mark(trace, 1)] = mark(trace, 2) as u64; }',
            'fn checked_assignment_order(words: &mut [u64; 8], trace: &mut usize) { let index = mark(trace, 1); words[index] = mark(trace, 2) as u64; }'),
            'order_translation', 'order_translation::checked_assignment_order'),
        ('compound-order', changed(source,
            'fn checked_compound_order(words: &mut [u64; 8], trace: &mut usize) { words[mark(trace, 1)] |= mark(trace, 2) as u64; }',
            'fn checked_compound_order(words: &mut [u64; 8], trace: &mut usize) { let index = mark(trace, 1); words[index] |= mark(trace, 2) as u64; }'),
            'order_translation', 'order_translation::checked_compound_order'),
    ]


def verify_inputs(paths, before, staged, hashes, binaries, native=None, witnesses=()):
    creusot.require(hashes == {str(p): creusot.sha(p) for p in staged}, 'Index staged input changed')
    creusot.require(before == {str(p.relative_to(creusot.ROOT)): creusot.sha(p) for p in paths}, 'Index proof input changed')
    creusot.require(creusot.validate_binaries() == binaries, 'Index tool changed')
    if native is not None:
        native_witness.verify(native, witnesses, paths, before)


def qualify(fixture, functions, build_cases, *, extra_inputs=(), prefix='index', logical_negatives=None,
            compiler_controls=None, translation_modules=(), native_witnesses=()):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = [fixture, Path(__file__), *extra_inputs, Path(creusot.__file__), Path(creusot_report.__file__),
             Path(creusot_frontend.__file__), Path(creusot.__file__).with_suffix('.toml'),
             *native_witness.INPUTS, *[source for source, _ in native_witnesses],
             *creusot.FRONTEND_PATCHES,
             *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    before = {str(p.relative_to(creusot.ROOT)): creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('creusot-' + prefix + '-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    native = native_witness.qualify(output / 'native', native_witnesses, paths, before) if native_witnesses else None
    (output / 'inputs.json').write_text(json.dumps({
        'factory': creusot.git(creusot.ROOT, 'rev-parse', 'HEAD'),
        'sdk': creusot.git(creusot.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sources': before, 'tool': str(creusot.TOOL.resolve()), 'native_witnesses': native,
    }, indent=2) + '\n')
    print('Index qualification: ' + str(output), flush=True)
    expected = creusot_frontend.expected_reports(functions)
    logical_negatives = dict(logical_negatives or {})
    compiler_controls = dict(compiler_controls or {})
    rows = build_cases(fixture.read_text())
    creusot.require(set(logical_negatives) <= {row[0] for row in rows}
        and all(name in expected for name in logical_negatives.values()),
        'Missing designated index logical control')
    creusot.require(set(compiler_controls) <= {row[0] for row in rows}
        and not set(compiler_controls).intersection(logical_negatives),
        'Missing or ambiguous compiler control')
    for label, source, selected, rejection in rows:
        negative_file = logical_negatives.get(label)
        compiler_control = compiler_controls.get(label)
        creusot.require(not (rejection and (negative_file or compiler_control)), 'Ambiguous index rejection control')
        directory = output / label
        source = creusot_frontend.fixture_role(source, translation_modules, selected)
        creusot_frontend.stage(directory, source)
        staged = [directory / 'src/lib.rs', *[directory / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
        hashes = {str(p): creusot.sha(p) for p in staged}
        env = creusot.environment(directory)
        argv = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
                selected, '--only=coma', '--', '--locked', '--offline']
        with (directory / 'run.log').open('w') as log:
            result = subprocess.run(argv, cwd=directory, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=240)
        verify_inputs(paths, before, staged, hashes, binaries, native, native_witnesses)
        if compiler_control:
            compiler_control((directory / 'run.log').read_text(), result.returncode, staged[0])
            print('EXPECTED_COMPILER_REJECTION ' + label, flush=True)
        elif rejection:
            creusot.require(result.returncode != 0, 'Altered builtin indexing accepted: ' + label)
            creusot_frontend.require_rejection((directory / 'run.log').read_text(),
                'failed #[erasure] check for ' + rejection)
            print('EXPECTED_REJECTION ' + label, flush=True)
        elif label == 'logical' or negative_file:
            creusot.require(result.returncode == 0, 'Index logical translation failed: ' + str(directory))
            root = directory / 'verif/page_pool_creusot_rlib/proof'
            inventory = creusot_report.goal_inventory(root, expected, creusot.TOOL / 'bin/why3',
                translation_root=directory / 'verif/page_pool_creusot_rlib',
                load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
                config=creusot.TOOL / 'creusot_why3.conf', cwd=directory, env=env,
                output_dir=directory / 'goal-inventory')
            with (directory / 'run.log').open('a') as log:
                result = subprocess.run([str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--only=prove',
                    '-j', '4', selected, '--', '--locked', '--offline'],
                    cwd=directory, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=240)
            verify_inputs(paths, before, staged, hashes, binaries, native, native_witnesses)
            if negative_file:
                log = (directory / 'run.log').read_text()
                creusot.require(result.returncode != 0
                    and 'Goal Coma.' + expected[negative_file] + ':' in log
                    and 'Error: 1 unproved file' in log,
                    'Index logical control did not reject its designated goal')
                summary = creusot_report.validate_negative_directory(root, inventory, expected, negative_file)
                print('EXPECTED_LOGICAL_REJECTION ' + label + ': ' + str(summary), flush=True)
            else:
                creusot.require(result.returncode == 0, 'Index logical proof failed: ' + str(directory))
                print('PASS logical: ' + str(creusot_report.validate_directory(root, inventory, expected=expected)), flush=True)
        else:
            creusot.require(result.returncode == 0, 'Index translation-only fixture failed: ' + str(directory))
            print('PASS ' + label + ': strict erasure translated (not logically proved)', flush=True)


def run():
    qualify(FIXTURE, FUNCTIONS, cases, logical_negatives=LOGICAL_NEGATIVES,
            translation_modules=TRANSLATION_MODULES, native_witnesses=NATIVE_WITNESSES)


if __name__ == '__main__':
    try:
        with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run()
    except (RuntimeError, OSError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError) as error:
        print('Index qualification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
