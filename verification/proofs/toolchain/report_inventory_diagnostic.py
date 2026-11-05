#!/usr/bin/env python3
"""Solver-free omission controls for the 2026-11-04 report-admission review.

These are authored synthetic fixtures, not recorded solver results. Exit 1 means
an incomplete fixture was accepted. No verifier, installation or cache is used.
The fixture schema follows the reviewed a4548fc13f84ffecc8c75446d3dd89b211802659
runner; a future schema change must update the positive fixtures too.
"""
from pathlib import Path
import copy
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools'))
import creusot_report
import kani
import stable_capacity


def kani_fixture():
    covers = {
        'actual_constructor_full_domain': ('direct maximum cache', 'direct full u64 overflow'),
        'actual_growth_full_domain': (
            'direct no redundant growth', 'direct maximum page delta',
            'direct overflow before callback', 'direct exhaustion', 'direct full u64 lease mismatch'),
    }
    names = stable_capacity.SUITES['direct'][1]
    kani.EXPECTED_HARNESSES['review-stable-direct'] = names
    return {
        'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                  'cbmc': kani.PIN['cbmc_version'] + ' (synthetic fixture)'},
        'metadata': {'target': kani.PIN['target']},
        'verification_results': {
            'summary': {'status': 'completed', 'executed': len(names),
                        'total_harnesses': len(names), 'successful': len(names), 'failed': 0},
            'results': [{'harness_id': name, 'status': 'Success', 'checks': [
                {'category': 'assertion', 'status': 'Success',
                 'description': 'unrelated reachable assertion'},
                *({'category': 'cover', 'status': 'Satisfied', 'description': label}
                  for label in covers[name.rsplit('::', 1)[1]]),
            ]} for name in sorted(names)],
        },
    }


def main():
    accepted = []
    complete = kani_fixture()
    kani.validate_report(complete, 'review-stable-direct', 0)
    missing = copy.deepcopy(complete)
    for result in missing['verification_results']['results']:
        result['checks'] = [c for c in result['checks'] if c['category'] != 'cover']
    try:
        kani.validate_report(missing, 'review-stable-direct', 0)
        accepted.append('Kani: zero of seven declared direct-suite covers')
    except RuntimeError:
        pass

    # The existing checker tests use the same synthetic imported-goal shape.
    leaf = {'prover': 'cvc5', 'time': 0.1}
    complete = {'profile': [], 'proofs': {'Coma': {
        'vc_example': leaf, 'vc_callee_precondition': leaf}}}
    creusot_report.validate_report(complete, 'vc_example')
    missing = copy.deepcopy(complete)
    del missing['proofs']['Coma']['vc_callee_precondition']
    try:
        creusot_report.validate_report(missing, 'vc_example')
        accepted.append('Creusot: omitted non-main verification goal')
    except RuntimeError:
        pass
    for gap in accepted:
        print('INCOMPLETE_REPORT_ACCEPTED: ' + gap)
    return bool(accepted)


if __name__ == '__main__':
    sys.exit(main())
