#!/usr/bin/env python3
"""Solver-free omission controls for the 2026-11-04 report-admission review.

These are authored synthetic fixtures, not recorded solver results. Exit 1 means
an incomplete fixture was accepted. No verifier, installation or cache is used.
The original baseline a4548fc13f84ffecc8c75446d3dd89b211802659 accepted both
omissions. Current positive fixtures use the required source inventory; a schema
change must update the positive fixtures too.
"""
from pathlib import Path
import copy
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools'))
import creusot_report
import kani
import stable_capacity


def kani_fixture():
    # Source-derived synthetic checks include the actual semantic postconditions;
    # this is not a recorded or trusted successful verifier result.
    from test_kani import report
    kani.EXPECTED_HARNESSES['stable-direct'] = stable_capacity.SUITES['direct'][1]
    return report('stable-direct')


def main():
    accepted = []
    complete = kani_fixture()
    kani.validate_report(complete, 'stable-direct', 0)
    missing = copy.deepcopy(complete)
    for result in missing['verification_results']['results']:
        result['checks'] = [c for c in result['checks'] if c['category'] != 'cover']
    try:
        kani.validate_report(missing, 'stable-direct', 0)
        accepted.append('Kani: zero of seven declared direct-suite covers')
    except RuntimeError:
        pass

    # The existing checker tests use the same synthetic imported-goal shape.
    leaf = {'prover': 'cvc5', 'time': 0.1}
    complete = {'profile': [], 'proofs': {'Coma': {
        'vc_example': leaf, 'vc_callee_precondition': leaf}}}
    creusot_report.validate_report(complete, 'vc_example', {'vc_example', 'vc_callee_precondition'})
    missing = copy.deepcopy(complete)
    del missing['proofs']['Coma']['vc_callee_precondition']
    try:
        creusot_report.validate_report(missing, 'vc_example', {'vc_example', 'vc_callee_precondition'})
        accepted.append('Creusot: omitted non-main verification goal')
    except RuntimeError:
        pass
    for gap in accepted:
        print('INCOMPLETE_REPORT_ACCEPTED: ' + gap)
    if not accepted:
        print('OMISSION_CONTROLS_REJECTED: Kani source covers and Creusot generated goal inventory')
    return bool(accepted)


if __name__ == '__main__':
    sys.exit(main())
