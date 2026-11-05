"""Fail closed on incomplete producer/client inventories and wrong controls."""
import copy
import unittest

import kani
import stable_capacity as stable


def report():
    from test_kani import report as source_report
    return source_report('stable-direct')


class StableQualification(unittest.TestCase):
    def setUp(self):
        kani.EXPECTED_HARNESSES['stable-direct'] = stable.SUITES['direct'][1]

    def test_complete_direct_contracts_accepted(self):
        kani.validate_report(report(), 'stable-direct', 0)

    def test_each_missing_producer_rejected_even_with_matching_summary(self):
        for name in ('actual_constructor_full_domain', 'actual_growth_full_domain'):
            value = report()
            section = value['verification_results']
            section['results'] = [r for r in section['results'] if not r['harness_id'].endswith(name)]
            section['summary'].update(executed=1, total_harnesses=1, successful=1)
            with self.assertRaises(RuntimeError):
                kani.validate_report(value, 'stable-direct', 0)

    def test_incomplete_or_vacuous_or_failed_report_rejected(self):
        for mutation in ('incomplete', 'missing', 'cover', 'failure'):
            value = report()
            section = value['verification_results']
            if mutation == 'incomplete': section['summary']['status'] = 'incomplete'
            if mutation == 'missing': section['results'].pop()
            if mutation == 'cover': section['results'][0]['checks'][1]['status'] = 'Unsatisfied'
            if mutation == 'failure': section['results'][0]['checks'][0]['status'] = 'Failure'
            with self.assertRaises(RuntimeError):
                kani.validate_report(value, 'stable-direct', 0)

    def test_bad_producer_requires_exact_clause_function_and_source(self):
        proof = stable.PROOFS / 'bad_producer.rs'
        clause = '#[kani::ensures(' + stable.BAD_PRODUCER_DESCRIPTION + ')]'
        failed = {'category': 'assertion', 'description': stable.BAD_PRODUCER_DESCRIPTION,
                  'function': 'stable_capacity::proofs::wrong_growth::{closure#2}',
                  'location': {'file': str(proof), 'line': str(proof.read_text().splitlines().index(clause) + 1)}}
        stable.check_bad_producer([failed])
        for field in ('description', 'function', 'file', 'line'):
            wrong = copy.deepcopy(failed)
            if field in ('file', 'line'): wrong['location'][field] += '-wrong'
            else: wrong[field] += '-wrong'
            with self.assertRaises(RuntimeError): stable.check_bad_producer([wrong])
        with self.assertRaises(RuntimeError): stable.check_bad_producer([failed, failed])


if __name__ == '__main__':
    unittest.main()
