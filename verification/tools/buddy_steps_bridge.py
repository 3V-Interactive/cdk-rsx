"""Fresh source/model-bound native geometry and per-cell footprint imports."""
from pathlib import Path
import fcntl
import re

import buddy_numeric
import buddy_clear_bridge
import buddy_induction
import kani

ROOT = kani.ROOT
IMPORT = ROOT / 'verification/proofs/allocator/creusot/steps.rs'
COVERAGE = ROOT / 'verification/proofs/allocator/shared/coverage.rs'
NATIVE = ROOT / 'verification/proofs/allocator/kani/buddy_iteration.rs'
SUITES = ('buddy', 'buddy-negative', 'buddy-iteration', 'buddy-iteration-negative')
IMPORT_SHA256 = 'e8beaf759a9bfc4c04e19457a353002d3d65fb2829839276e19064070fc988a8'
COVERAGE_SHA256 = '7c0f0d95a3803c699b10abe90bc1300972a9c531c76912c6537187ff8c08023b'
NATIVE_SHA256 = '49dde5be7deb1528c1099817bdda9443d7ad962f61c6aa4bdabe8a7715adb52c'
INPUTS = [Path(__file__), IMPORT, COVERAGE, NATIVE,
          ROOT / 'verification/proofs/allocator/kani/buddy_iteration_negative.rs',
          Path(buddy_induction.__file__), Path(__file__).with_name('buddy_fragments.py'),
          *buddy_clear_bridge.INPUTS]


def audit():
    buddy_clear_bridge.audit()
    kani.require(kani.sha(IMPORT) == IMPORT_SHA256, 'Unreviewed native footprint import contracts')
    kani.require(kani.sha(COVERAGE) == COVERAGE_SHA256, 'Native/Creusot coverage body changed')
    kani.require(kani.sha(NATIVE) == NATIVE_SHA256, 'Native footprint oracle/harness changed')
    text = IMPORT.read_text()
    names = tuple(re.findall(r'^pub\(super\) fn (\w+)\(', text, re.M))
    kani.require(names == ('merge_geometry', 'merge_coverage', 'insertion_coverage', 'set_summaries')
                 and text.count('#[trusted]') == 4, 'Footprint import inventory changed')
    kani.EXPECTED_HARNESSES.update(buddy_induction.EXPECTED)
    kani.NEGATIVE_CONTROLS['buddy-iteration-negative'] = 'NEGATIVE_CONTROL_COALESCE_BUDDY_REMAINS_FREE'


def qualify(output, extra, bitmap_ticket, bitmap_paths):
    buddy_clear_bridge.verify(bitmap_ticket, output, bitmap_paths)
    def producer(suite):
        if suite in bitmap_ticket['producers']:
            return bitmap_ticket['producers'][suite]
        with (kani.TEMP / '.buddy-induction.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            path = buddy_induction.run(suite, 90)
        return {'output': str(path), 'exit_code': int(suite.endswith('-negative')),
                'result_sha256': kani.sha(path / 'result.json'), 'log_sha256': kani.sha(path / 'run.log')}
    return buddy_numeric.qualify(output, extra, inputs=INPUTS, suites=SUITES,
        auditor=audit, filename='footprint-bridge.json', producer=producer)


def verify(ticket, output, paths):
    return buddy_numeric.verify(ticket, output, paths, suites=SUITES, auditor=audit)
