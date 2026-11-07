#!/usr/bin/env python3
"""Qualify immediate permission dereferences and reject broader borrow changes."""
from pathlib import Path
import fcntl
import re
import subprocess
import sys

import creusot
import creusot_frontend
import creusot_index

FIXTURE = creusot.ROOT / 'verification/proofs/toolchain/creusot/perm_places.rs'
NATIVE_FIXTURE = FIXTURE.with_name('perm_callee_native.rs')
NATIVE_PLACE_FIXTURE = FIXTURE.with_name('perm_places_native.rs')
NATIVE_WITNESSES = (
    (NATIVE_FIXTURE, 'CALLEE_EFFECT_ONCE; CALLEE_BEFORE_PERMISSION_ARGUMENT; SHARED_AND_MUTABLE_VALUE_AND_PLACE'),
    (NATIVE_PLACE_FIXTURE, 'RAW_PLACE_DEFERS_BASE; FUNCTION_ARGUMENT_CAPTURES_BASE'),
)
FUNCTIONS = ('checked_read', 'checked_write', 'checked_combine', 'checked_marker',
             'checked_callee_ref_value', 'checked_callee_ref_place', 'checked_callee_mut_value',
             'checked_callee_mut_place', 'checked_alias_index', 'callee_resource_client')
ALIAS_ANCHOR = 'proof::checked_alias_index(pointer, ghost!(&mut **own))'
TRANSLATION_MODULES = ('translation', 'capture_translation', 'permission_translation',
                       'callee_translation', 'alias_translation')


def validate_alias_rejection(log, exit_code, staged):
    """Require the second permission loan's E0499, not an arbitrary compile error."""
    creusot.require(exit_code == 1, 'Alias control must fail compilation')
    creusot_frontend.require_rejection(log, 'cannot borrow')
    errors = re.findall(r'^error\[([^]]+)\]: (.+)$', log, re.M)
    creusot.require(len(errors) == 1 and errors[0][0] == 'E0499'
        and errors[0][1].endswith('as mutable more than once at a time')
        and 'first borrow later used here' in log,
        'Alias control did not reject the overlapping mutable permission loan')
    lines = [line for line, text in enumerate(staged.read_text().splitlines(), 1) if ALIAS_ANCHOR in text]
    diagnostic = log[re.search(r'^error\[E0499\]:', log, re.M).start():]
    locations = re.findall(r'^\s*--> (.+):(\d+):(\d+)\s*$', diagnostic, re.M)
    creusot.require(len(lines) == 1 and locations, 'Missing designated alias loan location')
    path = Path(locations[0][0])
    if not path.is_absolute():
        path = staged.parent.parent / path
    creusot.require(path.resolve() == staged.resolve() and int(locations[0][1]) == lines[0],
        'Alias control failed at a different source location')


def cases(source):
    edit = creusot_index.changed
    read = 'unsafe { (*Perm::as_ref(pointer, own)).words[index] }'
    marker = 'unsafe { (*Perm::as_ref(pointer, own)).marker }'
    write = 'unsafe { (*Perm::as_mut(pointer, own)).words[index] = value; }'
    combine = 'unsafe { (*Perm::as_mut(pointer, own)).words[index] |= value; }'
    return [
        ('logical', source, 'proof', None),
        ('effects', source, 'translation', None),
        ('base-capture', source, 'capture_translation', None),
        ('permission-effect', source, 'permission_translation', None),
        ('callee-effects', source, 'callee_translation', None),
        ('alias-sequential', source, 'alias_translation', None),
        ('added-callee-ref', edit(source,
            'unsafe { (*Perm::as_ref(pointer, own)).words[0] }',
            'unsafe { (*({ *calls += 1; Perm::as_ref })(pointer, own)).words[0] }'),
            'callee_translation', 'callee_translation::checked_quiet_ref'),
        ('added-callee-mut', edit(source,
            'unsafe { (*Perm::as_mut(pointer, own)).words[0] = value; }',
            'unsafe { (*({ *calls += 1; Perm::as_mut })(pointer, own)).words[0] = value; }'),
            'callee_translation', 'callee_translation::checked_quiet_mut'),
        ('callee-ref-order', edit(source,
            'unsafe { (*({ trace_tag(trace, 1); Perm::as_ref })(pointer, { trace_tag(trace, 2); own })).marker }',
            '''let returned = { trace_tag(trace, 2); own };
        unsafe { (*({ trace_tag(trace, 1); Perm::as_ref })(pointer, returned)).marker }'''),
            'callee_translation', 'callee_translation::checked_callee_ref_order'),
        ('callee-mut-order', edit(source,
            'unsafe { (*({ trace_tag(trace, 1); Perm::as_mut })(pointer, { trace_tag(trace, 2); own })).words[0] = value; }',
            '''let returned = { trace_tag(trace, 2); own };
        unsafe { (*({ trace_tag(trace, 1); Perm::as_mut })(pointer, returned)).words[0] = value; }'''),
            'callee_translation', 'callee_translation::checked_callee_mut_order'),
        ('alias-reuse', edit(source,
            '''let index = proof::checked_alias_index(pointer, ghost!(&mut **own));
            (*Perm::as_mut(pointer, ghost!(&mut **own))).words[index] = 7;''',
            '''(*Perm::as_mut(pointer, ghost!(&mut **own))).words[
                proof::checked_alias_index(pointer, ghost!(&mut **own))
            ] = 7;'''), 'alias_translation', None),
        ('pointer', edit(source, read, read.replace('pointer, own', 'core::ptr::null(), own')), 'proof', 'proof::checked_read'),
        ('field', edit(source, marker, marker.replace('.marker', '.words[0]')), 'proof', 'proof::checked_marker'),
        ('index', edit(source, read, read.replace('[index]', '[(index + 1) % 8]')), 'proof', 'proof::checked_read'),
        ('operator', edit(source, combine, combine.replace('|=', '^=')), 'proof', 'proof::checked_combine'),
        ('value', edit(source, write, write.replace('= value;', '= value ^ 1;')), 'proof', 'proof::checked_write'),
        ('extra-broad-borrow', edit(source, read, 'unsafe { let header = Perm::as_ref(pointer, own); (*header).words[index] }'),
            'proof', 'proof::checked_read'),
        ('unrelated-helper', edit(source, read, 'unsafe { (*bogus_as_ref(pointer)).words[index] }'),
            'proof', 'proof::checked_read'),
        ('computed-pointer', edit(source,
            '''let observed = effect(pointer, calls);
        unsafe { (*Perm::as_ref(observed, own)).words[0] }''',
            'unsafe { (*Perm::as_ref(effect(pointer, calls), own)).words[0] }'),
            'translation', 'translation::checked_effect'),
        ('repeat-pointer-effect', edit(source,
            '''let observed = effect(pointer, calls);
        unsafe { (*Perm::as_ref(observed, own)).words[0] }''',
            '''effect(pointer, calls);
        let observed = effect(pointer, calls);
        unsafe { (*Perm::as_ref(observed, own)).words[0] }'''),
            'translation', 'translation::checked_effect'),
        ('index-mutates-base', edit(source,
            'unsafe { (*Perm::as_mut(pointer, own)).words[switch(&mut cursor, replacement, trace)] = value; }',
            'unsafe { let index = switch(&mut cursor, replacement, trace); (*Perm::as_mut(cursor, own)).words[index] = value; }'),
            'capture_translation', 'capture_translation::checked_immutable_index'),
        ('permission-mutates-base', edit(source,
            '''let returned = { pointer = replacement; own };
        let selected = pointer;
        unsafe { (*Perm::as_mut(selected, returned)).words[index] = value; }''',
            'unsafe { (*Perm::as_mut(pointer, { pointer = replacement; own })).words[index] = value; }'),
            'capture_translation', 'capture_translation::checked_permission_after'),
        ('repeat-permission-effect', edit(source,
            '(*Perm::as_ref(pointer, { *calls += 1; own })).words[0]',
            '(*Perm::as_ref(pointer, { *calls += 1; *calls += 1; own })).words[0]'),
            'permission_translation', 'permission_translation::checked_permission_counter'),
        ('escaped-pointer', edit(source,
            'unsafe { Perm::as_ref(pointer, own) }',
            'unsafe { (*Perm::as_ref(pointer, own)).words.as_ptr().cast::<Header>().as_ref().unwrap() }'),
            'translation', 'translation::checked_escaping'),
    ] + [
        (change + '-callee-' + label, edit(source, expression,
            expression.replace('({ *calls += 1; Perm::' + intrinsic + ' })', replacement)),
            'proof', 'proof::checked_callee_' + label.replace('-', '_'))
        for label, intrinsic, expression in (
            ('ref-value', 'as_ref', 'unsafe { (*({ *calls += 1; Perm::as_ref })(pointer, own)).marker }'),
            ('ref-place', 'as_ref', 'unsafe { (*({ *calls += 1; Perm::as_ref })(pointer, own)).words[index] }'),
            ('mut-value', 'as_mut', 'unsafe { (*({ *calls += 1; Perm::as_mut })(pointer, own)).marker }'),
            ('mut-place', 'as_mut', 'unsafe { (*({ *calls += 1; Perm::as_mut })(pointer, own)).words[index] = value; }'),
        )
        for change, replacement in (
            ('dropped', 'Perm::' + intrinsic),
            ('repeated', '({ *calls += 1; *calls += 1; Perm::' + intrinsic + ' })'),
        )
    ]


def run():
    creusot_index.qualify(FIXTURE, FUNCTIONS, cases,
        extra_inputs=[Path(__file__)], prefix='perm-place', native_witnesses=NATIVE_WITNESSES,
        compiler_controls={'alias-reuse': validate_alias_rejection}, translation_modules=TRANSLATION_MODULES)


if __name__ == '__main__':
    try:
        with creusot.cache_lease():
            with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                run()
    except (RuntimeError, OSError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError) as error:
        print('Permission-place qualification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
