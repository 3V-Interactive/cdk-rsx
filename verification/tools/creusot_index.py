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

FIXTURE = creusot.ROOT / 'verification/proofs/toolchain/creusot/indexing.rs'
FUNCTIONS = ('checked_read', 'checked_write', 'checked_combine', 'checked_nested', 'checked_selected_array')
EXPECTED = creusot_frontend.expected_reports(FUNCTIONS)


def changed(source, old, new):
    creusot.require(source.count(old) == 1, 'Index fixture mutation anchor changed')
    return source.replace(old, new)


def cases(source):
    return [
        ('logical', source, 'proof', None),
        ('effects', source, 'translation', None),
        ('effect-order', source, 'order_translation', None),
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


def verify_inputs(paths, before, staged, hashes, binaries):
    creusot.require(hashes == {str(p): creusot.sha(p) for p in staged}, 'Index staged input changed')
    creusot.require(before == {str(p.relative_to(creusot.ROOT)): creusot.sha(p) for p in paths}, 'Index proof input changed')
    creusot.require(creusot.validate_binaries() == binaries, 'Index tool changed')


def qualify(fixture, functions, build_cases, *, extra_inputs=(), prefix='index'):
    creusot.validate_source()
    binaries = creusot.validate_binaries()
    paths = [fixture, Path(__file__), *extra_inputs, Path(creusot.__file__), Path(creusot_report.__file__),
             Path(creusot_frontend.__file__), Path(creusot.__file__).with_suffix('.toml'),
             *creusot.FRONTEND_PATCHES,
             *[creusot.PROOF_DIR / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
    before = {str(p.relative_to(creusot.ROOT)): creusot.sha(p) for p in paths}
    output = creusot.TEMP / ('creusot-' + prefix + '-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + uuid.uuid4().hex[:8])
    output.mkdir()
    (output / 'inputs.json').write_text(json.dumps({
        'factory': creusot.git(creusot.ROOT, 'rev-parse', 'HEAD'),
        'sdk': creusot.git(creusot.ROOT / 'cdk-rsx', 'rev-parse', 'HEAD'),
        'sources': before, 'tool': str(creusot.TOOL.resolve()),
    }, indent=2) + '\n')
    print('Index qualification: ' + str(output), flush=True)
    expected = creusot_frontend.expected_reports(functions)
    for label, source, selected, rejection in build_cases(fixture.read_text()):
        directory = output / label
        creusot_frontend.stage(directory, source)
        staged = [directory / 'src/lib.rs', *[directory / n for n in ('Cargo.toml', 'Cargo.lock', 'why3find.json')]]
        hashes = {str(p): creusot.sha(p) for p in staged}
        env = creusot.environment(directory)
        argv = [str(creusot.TOOL / 'bin/cargo-creusot'), 'creusot', '--erasure-check=error',
                selected, '--only=coma', '--', '--locked', '--offline']
        with (directory / 'run.log').open('w') as log:
            result = subprocess.run(argv, cwd=directory, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=240)
        verify_inputs(paths, before, staged, hashes, binaries)
        if rejection:
            creusot.require(result.returncode != 0, 'Altered builtin indexing accepted: ' + label)
            creusot_frontend.require_rejection((directory / 'run.log').read_text(),
                'failed #[erasure] check for ' + rejection)
            print('EXPECTED_REJECTION ' + label, flush=True)
        elif label == 'logical':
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
            verify_inputs(paths, before, staged, hashes, binaries)
            creusot.require(result.returncode == 0, 'Index logical proof failed: ' + str(directory))
            print('PASS logical: ' + str(creusot_report.validate_directory(root, inventory, expected=expected)), flush=True)
        else:
            creusot.require(result.returncode == 0, 'Index translation-only fixture failed: ' + str(directory))
            print('PASS ' + label + ': strict erasure translated (not logically proved)', flush=True)


def run():
    qualify(FIXTURE, FUNCTIONS, cases)


if __name__ == '__main__':
    try:
        with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run()
    except (RuntimeError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError) as error:
        print('Index qualification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
