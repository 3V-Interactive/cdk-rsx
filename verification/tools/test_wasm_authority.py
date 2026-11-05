"""Source correspondence, independently declared obligations and input rechecks."""
from pathlib import Path
import json
import tempfile
import unittest
from unittest.mock import patch

import kani
import wasm_authority as authority


class WasmAuthority(unittest.TestCase):
    def test_complete_actual_wrappers_in_both_profiles(self):
        product = (kani.PLATFORM / 'wasm.rs').read_text()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            staged = authority.stage(root, 'wasm-authority')
            self.assertEqual(set(staged), {'small.rs', 'large.rs', 'lib.rs', 'Cargo.toml'})
            for profile in ('small', 'large'):
                text = (root / (profile + '.rs')).read_text()
                for signature in authority.ITEMS:
                    self.assertIn(authority.platform_providers.item(product, signature), text)
                self.assertNotIn('fn ensure_pool(', text)

    def test_registered_sources_and_all_reachable_covers(self):
        for suite, expected in authority.EXPECTED.items():
            with self.subTest(suite=suite):
                obligations = kani.kani_obligations.required(suite, expected)
                self.assertEqual(set(obligations), expected)
                for items in obligations.values():
                    if suite == 'wasm-authority':
                        self.assertEqual(sum(x.category == 'cover' for x in items), 10)
                    self.assertTrue(any(x.category == 'assertion' for x in items))

    def report(self, suite):
        obligations = kani.kani_obligations.required(suite, authority.EXPECTED[suite])
        negative = suite in authority.NEGATIVES
        results = []
        for name, items in obligations.items():
            checks = [item.check() for item in items]
            if negative:
                faults = [check for check in checks if check['description'].strip('"') == authority.NEGATIVES[suite]]
                self.assertEqual(len(faults), 1)
                faults[0]['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success',
                            'checks': checks})
        count = len(results)
        return {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                          'cbmc': kani.PIN['cbmc_version'] + ' test-fixture'},
                'metadata': {'target': kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': count,
                    'total_harnesses': count, 'successful': 0 if negative else count,
                    'failed': count if negative else 0}, 'results': results}}

    def validate(self, report, suite):
        with patch.dict(kani.EXPECTED_HARNESSES, authority.EXPECTED), \
             patch.dict(kani.NEGATIVE_CONTROLS, authority.NEGATIVES):
            return kani.validate_report(report, suite, int(suite in authority.NEGATIVES))

    def test_complete_positive_and_exact_negatives(self):
        for suite in authority.EXPECTED:
            with self.subTest(suite=suite):
                self.validate(self.report(suite), suite)

    def test_missing_model_or_history_assertion_rejected(self):
        suite = 'wasm-authority'
        for model in (True, False):
            with self.subTest(model=model):
                report = self.report(suite)
                checks = report['verification_results']['results'][0]['checks']
                index = next(i for i, x in enumerate(checks)
                             if ('wasm_authority_model.rs' in x['location']['file']) == model)
                del checks[index]
                with self.assertRaises(RuntimeError):
                    self.validate(report, suite)

    def test_missing_or_unreachable_cover_rejected(self):
        for remove in (True, False):
            with self.subTest(remove=remove):
                report = self.report('wasm-authority')
                checks = report['verification_results']['results'][0]['checks']
                index = next(i for i, x in enumerate(checks) if x['category'] == 'cover')
                if remove:
                    del checks[index]
                else:
                    checks[index]['status'] = 'Unsatisfied'
                with self.assertRaises(RuntimeError):
                    self.validate(report, 'wasm-authority')

    def test_unrelated_failure_cannot_qualify_negative(self):
        for suite in authority.NEGATIVES:
            with self.subTest(suite=suite):
                report = self.report(suite)
                checks = report['verification_results']['results'][0]['checks']
                next(x for x in checks if x['status'] == 'Success')['status'] = 'Failure'
                with self.assertRaises(RuntimeError):
                    self.validate(report, suite)

    def test_changed_input_or_staged_source_refused(self):
        for staged_change in (True, False):
            with self.subTest(staged_change=staged_change), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                source = root / 'source.rs'
                source.write_text('original')
                output = root / 'run'
                output.mkdir()
                staged = output / 'lib.rs'
                staged.write_text('staged')
                before, hashes = {'source.rs': kani.sha(source)}, {'lib.rs': kani.sha(staged)}
                (staged if staged_change else source).write_text('changed')
                with patch.object(authority, 'ROOT', root), self.assertRaises(RuntimeError):
                    authority.verify_inputs(output, [source], before, hashes, {})

    def test_dirty_sdk_and_changed_tool_refused(self):
        for changed_tool in (False, True):
            with self.subTest(changed_tool=changed_tool), tempfile.TemporaryDirectory() as directory:
                with patch.object(kani, 'git', return_value='' if changed_tool else 'dirty'), \
                     patch.object(kani.kani_install, 'verify', side_effect=RuntimeError('tool changed') if changed_tool else None), \
                     self.assertRaises(RuntimeError):
                    authority.verify_inputs(Path(directory), [], {}, {}, {})


if __name__ == '__main__':
    unittest.main()
