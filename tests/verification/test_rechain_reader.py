"""Rechain fragment and obligation admission tests. No solver runs here."""
import copy
import tempfile
from pathlib import Path
import unittest
from unittest.mock import patch

import kani
import rechain_reader as reader
import run_receipt
import source_kani


class ReaderTests(unittest.TestCase):
    def setUp(self):
        self.manifest = reader.audit_source()
        self.enterContext(patch.dict(kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(kani.NEGATIVE_CONTROLS))
        for suite, harnesses in reader.SUITES.items():
            key = reader.PREFIX + suite
            kani.EXPECTED_HARNESSES[key] = harnesses
            if suite in reader.NEGATIVES:
                kani.NEGATIVE_CONTROLS[key] = reader.NEGATIVES[suite]

    def test_exact_fragments_and_old_choice_only_in_negative(self):
        actual = reader.READER.read_text()
        positive = reader.staged_sources('proof')['main.rs'].decode()
        fragments = reader.fragments(actual)
        for key, fragment in fragments.items():
            with self.subTest(key=key):
                self.assertEqual(actual.count(fragment), 1)
                self.assertEqual(positive.count(fragment), 1)
        self.assertIn('if accepted as usize > actions.len()', positive)
        self.assertIn('saved.hash = verified[accepted as usize - 1].2;', positive)
        self.assertIn('if !original.initialized || original.next < source_end', positive)
        self.assertEqual(reader.staged_sources('prefix-negative')['main.rs'].decode(), positive)
        legacy = reader.staged_sources('gap-negative')['main.rs'].decode()
        self.assertIn('if poll.routes.is_empty()', legacy)
        self.assertIn('poll.end - original.next', legacy)
        self.assertEqual(legacy, positive.replace(fragments['gap'], reader.legacy_gap(fragments['gap'])))

    def test_source_drift_and_resealed_staging_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            path = output / 'main.rs'
            for old, new in (('original.next < source_end', 'poll.routes.is_empty()'),
                             ('verified[accepted as usize - 1]', 'verified[0]')):
                with self.subTest(change=new):
                    path.write_text(reader.READER.read_text().replace(old, new))
                    with patch.object(reader, 'READER', path), self.assertRaisesRegex(RuntimeError, 'fragment review'):
                        reader.audit_source()
                    path.write_text(reader.staged_sources('proof')['main.rs'].decode().replace(old, new))
                    with self.assertRaisesRegex(RuntimeError, 'Staged input changed'):
                        run_receipt.verify_staged(output, source_kani.hashes(reader.staged_sources('proof')))

    def report(self, suite):
        key = reader.PREFIX + suite
        inventory = kani.kani_obligations.required(key, reader.SUITES[suite], manifest=self.manifest)
        negative = suite in reader.NEGATIVES
        results = []
        for name, obligations in inventory.items():
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success',
                            'checks': [o.check('Failure' if negative else None) for o in obligations]})
        count = len(results)
        summary = {'status': 'completed', 'executed': count, 'total_harnesses': count,
                   'successful': 0 if negative else count, 'failed': count if negative else 0}
        return {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                          'cbmc': kani.PIN['cbmc_version'] + ' (synthetic)'},
                'metadata': {'target': kani.PIN['target']},
                'verification_results': {'summary': summary, 'results': results}}

    def validate(self, suite, report):
        return kani.validate_report(report, reader.PREFIX + suite, int(suite in reader.NEGATIVES),
                                    manifest=self.manifest)

    def test_covers_are_required_and_reachable(self):
        original = self.report('proof')
        self.validate('proof', original)
        for index, result in enumerate(original['verification_results']['results']):
            for category in ('cover', 'assertion'):
                position = next(i for i, check in enumerate(result['checks']) if check['category'] == category)
                for mutation in ('missing', 'unreachable'):
                    with self.subTest(harness=result['harness_id'], category=category, mutation=mutation):
                        altered = copy.deepcopy(original)
                        checks = altered['verification_results']['results'][index]['checks']
                        if mutation == 'missing':
                            del checks[position]
                        else:
                            checks[position]['status'] = 'Unreachable'
                        with self.assertRaises(RuntimeError):
                            self.validate('proof', altered)

    def test_control_must_fail_at_designated_assertion(self):
        for suite in reader.NEGATIVES:
            with self.subTest(suite=suite):
                report = self.report(suite)
                self.validate(suite, report)
                report['verification_results']['results'][0]['checks'][0]['location']['line'] = '999'
                with self.assertRaises(RuntimeError):
                    self.validate(suite, report)


if __name__ == '__main__':
    unittest.main()
