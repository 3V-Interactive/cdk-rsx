#!/usr/bin/env python3
"""Qualify immediate permission dereferences and reject broader borrow changes."""
from pathlib import Path
import fcntl
import subprocess
import sys

import creusot
import creusot_index

FIXTURE = creusot.ROOT / 'verification/proofs/toolchain/creusot/perm_places.rs'
FUNCTIONS = ('checked_read', 'checked_write', 'checked_combine', 'checked_marker')


def cases(source):
    edit = creusot_index.changed
    read = 'unsafe { (*Perm::as_ref(pointer, own)).words[index] }'
    marker = 'unsafe { (*Perm::as_ref(pointer, own)).marker }'
    write = 'unsafe { (*Perm::as_mut(pointer, own)).words[index] = value; }'
    combine = 'unsafe { (*Perm::as_mut(pointer, own)).words[index] |= value; }'
    return [
        ('logical', source, 'proof', None),
        ('effects', source, 'translation', None),
        ('pointer', edit(source, read, read.replace('pointer, own', 'core::ptr::null(), own')), 'proof', 'proof::checked_read'),
        ('field', edit(source, marker, marker.replace('.marker', '.words[0]')), 'proof', 'proof::checked_marker'),
        ('index', edit(source, read, read.replace('[index]', '[(index + 1) % 8]')), 'proof', 'proof::checked_read'),
        ('operator', edit(source, combine, combine.replace('|=', '^=')), 'proof', 'proof::checked_combine'),
        ('value', edit(source, write, write.replace('= value;', '= value ^ 1;')), 'proof', 'proof::checked_write'),
        ('extra-broad-borrow', edit(source, read, 'unsafe { let header = Perm::as_ref(pointer, own); (*header).words[index] }'),
            'proof', 'proof::checked_read'),
        ('unrelated-helper', edit(source, read, 'unsafe { (*bogus_as_ref(pointer)).words[index] }'),
            'proof', 'proof::checked_read'),
        ('repeat-pointer-effect', edit(source,
            'unsafe { (*Perm::as_ref(effect(pointer, calls), own)).words[0] }',
            'unsafe { effect(pointer, calls); (*Perm::as_ref(effect(pointer, calls), own)).words[0] }'),
            'translation', 'translation::checked_effect'),
        ('escaped-pointer', edit(source,
            'unsafe { Perm::as_ref(pointer, own) }',
            'unsafe { (*Perm::as_ref(pointer, own)).words.as_ptr().cast::<Header>().as_ref().unwrap() }'),
            'translation', 'translation::checked_escaping'),
    ]


def run():
    creusot_index.qualify(FIXTURE, FUNCTIONS, cases,
        extra_inputs=[Path(__file__)], prefix='perm-place')


if __name__ == '__main__':
    try:
        with (creusot.TEMP / '.creusot-runner.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run()
    except (RuntimeError, subprocess.CalledProcessError, subprocess.TimeoutExpired, BlockingIOError) as error:
        print('Permission-place qualification refused: ' + str(error), file=sys.stderr)
        sys.exit(1)
