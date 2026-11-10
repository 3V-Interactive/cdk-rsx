"""Whole-source, callback inventory and exact native diagnostic admission checks."""
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kani
import retained_regions as regions
from test_kani import report


class RetainedRegionTests(unittest.TestCase):
    def setUp(self):
        regions.register()

    def test_complete_region_and_error_sources_are_staged_verbatim(self):
        for suite in regions.SUITES:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                hashes = regions.stage(output, suite)
                original = regions.REGION.read_bytes()
                staged = (output / 'region.rs').read_bytes()
                self.assertEqual(staged[:len(original)], original)
                self.assertTrue(staged[len(original):].startswith(b'\n#[cfg(kani)] mod proofs {'))
                self.assertIn(str(regions.PROOFS / regions.SUITES[suite][0]), staged.decode())
                self.assertEqual((output / 'error.rs').read_bytes(),
                                 (kani.PLATFORM / 'memory/error.rs').read_bytes())
                self.assertEqual(hashes, {name: kani.sha(output / name) for name in hashes})

    def test_native_context_retains_whole_region_and_actual_memory_trait(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            hashes = regions.stage_native(output)
            self.assertEqual((output / 'case.rs').read_bytes(), regions.NATIVE.read_bytes())
            self.assertEqual((output / 'region.rs').read_bytes(), regions.REGION.read_bytes())
            trait = regions.complete_item(regions.MEMORY.read_text(), 'pub unsafe trait Memory {')
            self.assertIn(trait, (output / 'memory.rs').read_text())
            for name in ('error.rs', 'region.rs'):
                self.assertIn('#[path=' + json.dumps(str(output / name)) + ']',
                              (output / 'memory.rs').read_text())
            self.assertEqual(hashes, {name: kani.sha(output / name) for name in hashes})

    def test_ambiguous_or_missing_memory_trait_rejected(self):
        original = regions.MEMORY.read_text()
        trait = regions.complete_item(original, 'pub unsafe trait Memory {')
        for changed in (original.replace('pub unsafe trait Memory {', 'pub unsafe trait Other {', 1),
                        original + '\n' + trait):
            with tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                product = output / 'product.rs'
                product.write_text(changed)
                staged = output / 'out'
                staged.mkdir()
                with patch.object(regions, 'MEMORY', product), self.assertRaises(RuntimeError):
                    regions.stage_native(staged)

    def test_missing_assertions_covers_and_callback_guards_rejected(self):
        for suite in regions.SUITES:
            key = 'retained-regions-' + suite
            original = report(key)
            for result_index, result in enumerate(original['verification_results']['results']):
                for check_index in range(len(result['checks'])):
                    with self.subTest(suite=suite, harness=result['harness_id'], check=check_index):
                        changed = copy.deepcopy(original)
                        changed['verification_results']['results'][result_index]['checks'].pop(check_index)
                        with self.assertRaises(RuntimeError):
                            kani.validate_report(changed, key, int(suite in regions.NEGATIVES))

    def test_unreachable_callback_protocol_assertion_rejected(self):
        key = 'retained-regions-positive'
        original = report(key)
        for result_index, result in enumerate(original['verification_results']['results']):
            checks = result['checks']
            indices = [index for index, check in enumerate(checks)
                       if check['location']['file'].endswith('retained_regions_support.rs')]
            for index in indices:
                changed = copy.deepcopy(original)
                changed['verification_results']['results'][result_index]['checks'][index]['status'] = 'Unreachable'
                with self.assertRaises(RuntimeError):
                    kani.validate_report(changed, key, 0)

    def test_each_negative_requires_only_its_designated_fault(self):
        for suite in regions.NEGATIVES:
            key = 'retained-regions-' + suite
            original = report(key)
            kani.validate_report(original, key, 1)
            changed = copy.deepcopy(original)
            failed = next(check for result in changed['verification_results']['results']
                          for check in result['checks'] if check['status'] == 'Failure')
            failed['description'] = 'unrelated failure'
            with self.assertRaises(RuntimeError):
                kani.validate_report(changed, key, 1)

    def native_error(self, case, staged):
        code, message, anchor = regions.NATIVE_CASES[case]
        text = regions.NATIVE.read_text()
        return {'level': 'error', 'message': message, 'code': {'code': code} if code else None,
                'spans': [{'file_name': str(staged), 'is_primary': True,
                           'line_start': text.count('\n', 0, text.index(anchor)) + 1}]}

    def test_exact_lifetime_diagnostics_accepted(self):
        staged = Path('/tmp/authored-region-case.rs')
        for case in regions.NATIVE_CASES:
            with self.subTest(case=case):
                error = self.native_error(case, staged)
                regions.validate_compile_rejection(json.dumps(error), 1, case, staged)
                summary = {'level': 'error', 'message': 'aborting due to 1 previous error'}
                regions.validate_compile_rejection(json.dumps(error) + '\n' + json.dumps(summary),
                                                   1, case, staged)

    def test_unrelated_lifetime_failures_or_locations_rejected(self):
        staged = Path('/tmp/authored-region-case.rs')
        for case in regions.NATIVE_CASES:
            original = self.native_error(case, staged)
            for field in ('code', 'message', 'file', 'line', 'primary', 'extra', 'exit'):
                changed = copy.deepcopy(original)
                if field == 'code': changed['code'] = {'code': 'E9999'}
                if field == 'message': changed['message'] += '-other'
                if field == 'file': changed['spans'][0]['file_name'] += '-other'
                if field == 'line': changed['spans'][0]['line_start'] += 1
                if field == 'primary': changed['spans'][0]['is_primary'] = False
                text = json.dumps(changed)
                if field == 'extra': text += '\n' + json.dumps(changed)
                with self.subTest(case=case, mutation=field), self.assertRaises(RuntimeError):
                    regions.validate_compile_rejection(text, 0 if field == 'exit' else 1, case, staged)

    def test_changed_input_checkout_or_staging_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            path = output / 'region.rs'
            path.write_text('authored fixture')
            staged = {'region.rs': kani.sha(path)}
            identity, before = {'factory': 'factory', 'sdk': 'sdk'}, {'source': 'digest'}
            with patch.object(regions, 'checkout', return_value=identity), patch.object(regions, 'snapshot', return_value=before):
                regions.unchanged(identity, before, output, staged)
                path.write_text('changed fixture')
                with self.assertRaises(RuntimeError):
                    regions.unchanged(identity, before, output, staged)
            with patch.object(regions, 'checkout', return_value={'changed': 'checkout'}), self.assertRaises(RuntimeError):
                regions.unchanged(identity, before, output, staged)
            with patch.object(regions, 'checkout', return_value=identity), patch.object(regions, 'snapshot', return_value={'changed': 'input'}), self.assertRaises(RuntimeError):
                regions.unchanged(identity, before, output, staged)


if __name__ == '__main__':
    unittest.main()
