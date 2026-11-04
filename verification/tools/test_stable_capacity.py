"""Fail closed on incomplete producer/client inventories and wrong controls."""
import copy
import unittest

import kani
import stable_capacity as stable


def report():
    names = sorted(stable.POSITIVE)
    return {
        'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                  'cbmc': kani.PIN['cbmc_version'] + ' (test fixture)'},
        'metadata': {'target': kani.PIN['target']},
        'verification_results': {
            'summary': {'status': 'completed', 'executed': 3, 'total_harnesses': 3,
                        'successful': 3, 'failed': 0},
            'results': [{'harness_id': name, 'status': 'Success', 'checks': [
                {'category': 'assertion', 'status': 'Success', 'description': 'checked contract'},
                {'category': 'cover', 'status': 'Satisfied', 'description': 'admitted input'},
            ]} for name in names],
        },
    }


class StableQualification(unittest.TestCase):
    def setUp(self):
        kani.EXPECTED_HARNESSES['stable-capacity'] = stable.POSITIVE

    def test_complete_producers_and_client_accepted(self):
        kani.validate_report(report(), 'stable-capacity', 0)

    def test_each_missing_producer_rejected_even_with_matching_summary(self):
        for name in ('constructor_contract', 'growth_contract'):
            value = report()
            section = value['verification_results']
            section['results'] = [r for r in section['results'] if not r['harness_id'].endswith(name)]
            section['summary'].update(executed=2, total_harnesses=2, successful=2)
            with self.assertRaises(RuntimeError):
                kani.validate_report(value, 'stable-capacity', 0)

    def test_incomplete_or_vacuous_or_failed_report_rejected(self):
        for mutation in ('incomplete', 'missing', 'cover', 'failure'):
            value = report()
            section = value['verification_results']
            if mutation == 'incomplete': section['summary']['status'] = 'incomplete'
            if mutation == 'missing': section['results'].pop()
            if mutation == 'cover': section['results'][0]['checks'][1]['status'] = 'Unsatisfied'
            if mutation == 'failure': section['results'][0]['checks'][0]['status'] = 'Failure'
            with self.assertRaises(RuntimeError):
                kani.validate_report(value, 'stable-capacity', 0)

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
