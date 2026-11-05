"""The quarantined discrepancy must never accept a different failure or proof."""
import unittest

import kani
import slab_release_representation as subject


def report():
    clauses = kani.kani_obligations.required(subject.SUITE, subject.EXPECTED)
    results = []
    for name, obligations in clauses.items():
        disputed = name in subject.EXPECTED_FAILURES
        checks = [o.check('Failure' if disputed and o.category == 'assertion' else None)
                  for o in obligations]
        results.append({'harness_id': name, 'status': 'Failure' if disputed else 'Success', 'checks': checks})
    return {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                     'cbmc': kani.PIN['cbmc_version'] + ' pinned'},
            'metadata': {'target': kani.PIN['target']},
            'verification_results': {'summary': {'status': 'completed', 'executed': 6,
                'total_harnesses': 6, 'successful': 3, 'failed': 3}, 'results': results}}


class RepresentationGateTests(unittest.TestCase):
    def test_exact_diagnostic_pattern_is_recognized_without_a_proof_ticket(self):
        self.assertIsNone(subject.validate(report(), 1))

    def test_green_or_incomplete_runs_need_reassessment(self):
        for mutation in ('green', 'omitted', 'exit', 'version'):
            data = report()
            code = 1
            if mutation == 'green':
                data['verification_results']['summary'].update(successful=6, failed=0)
            elif mutation == 'omitted':
                data['verification_results']['results'].pop()
            elif mutation == 'exit':
                code = 2
            else:
                data['tools']['rustc'] = 'different compiler'
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                subject.validate(data, code)

    def test_other_memory_failure_is_refused(self):
        data = report()
        bad = next(r for r in data['verification_results']['results'] if r['harness_id'] == subject.DISPUTED)
        bad['checks'].append({'category': 'safety_check', 'description': 'pointer outside live object', 'status': 'Failure'})
        with self.assertRaises(RuntimeError):
            subject.validate(data, 1)

    def test_missing_assertion_or_unreachable_cover_is_refused(self):
        for mutation in ('assertion', 'cover'):
            data = report()
            first = data['verification_results']['results'][0]
            if mutation == 'assertion':
                first['checks'] = [c for c in first['checks'] if c['category'] != 'assertion']
            else:
                next(c for c in first['checks'] if c['category'] == 'cover')['status'] = 'Unsatisfiable'
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                subject.validate(data, 1)

    def test_unrelated_counterexample_is_refused(self):
        data = report()
        bad = next(r for r in data['verification_results']['results'] if r['harness_id'] == subject.DISPUTED)
        next(c for c in bad['checks'] if c['category'] == 'assertion')['description'] = 'unrelated assertion'
        with self.assertRaises(RuntimeError):
            subject.validate(data, 1)


if __name__ == '__main__':
    unittest.main()
