"""Actual callback source admission, inventories and exact diagnostic controls."""
import copy
import json
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import kani
import native_callbacks as callback
import native_callback_frontend as frontend
from test_kani import report
from test_compile_diagnostics import FATAL


class NativeCallbacks(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(kani.kani_obligations, 'MANIFEST', callback.MANIFEST))
        self.enterContext(patch.dict(kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(kani.NEGATIVE_CONTROLS))
        callback.register()

    def test_actual_complete_product_files_staged_without_body_replacement(self):
        for suite in (*callback.SUITES, None):
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                staged = callback.stage(output, suite)
                original = callback.MEMORY.read_bytes()
                self.assertEqual((output / 'memory.rs').read_bytes()[:len(original)], original)
                for path in callback.COMPONENTS[1:]:
                    self.assertEqual((output / 'memory' / path.name).read_bytes(), path.read_bytes())
                self.assertEqual(staged, {name: kani.sha(output / name) for name in staged})
                if suite is None:
                    self.assertEqual((output / 'main.rs').read_bytes(), callback.NATIVE.read_bytes())
                    self.assertEqual((output / 'memory/native_fixture.rs').read_bytes(), callback.SUPPORT.read_bytes())

    def test_every_required_semantic_check_and_cover_is_mandatory(self):
        for suite in callback.SUITES:
            key = 'native-callbacks-' + suite
            original = report(key)
            code = int(suite in callback.NEGATIVES)
            kani.validate_report(original, key, code)
            for result_index, result in enumerate(original['verification_results']['results']):
                for index in range(len(result['checks'])):
                    value = copy.deepcopy(original)
                    value['verification_results']['results'][result_index]['checks'].pop(index)
                    with self.subTest(suite=suite, check=index), self.assertRaises(RuntimeError):
                        kani.validate_report(value, key, code)

    def test_each_negative_requires_its_exact_independent_fault(self):
        for suite in callback.NEGATIVES:
            key = 'native-callbacks-' + suite
            original = report(key)
            for mutation in ('unrelated', 'extra', 'absent'):
                changed = copy.deepcopy(original)
                checks = changed['verification_results']['results'][0]['checks']
                failed = next(check for check in checks if check['status'] == 'Failure')
                if mutation == 'unrelated': failed['description'] = 'unrelated failure'
                elif mutation == 'extra': checks.append({**failed, 'description': 'extra safety failure'})
                else: failed['status'] = 'Success'
                with self.subTest(suite=suite, mutation=mutation), self.assertRaises(RuntimeError):
                    kani.validate_report(changed, key, 1)

    def test_dense_client_does_not_construct_unsafe_external_aliases(self):
        source = (callback.PROOFS / 'native_callbacks_dense.rs').read_text()
        body = kani.kani_obligations.function_tokens(
            source, 'actual_dense_callback_frames_loans_rejoins_owner_and_returns_error')
        words = {token.text for token in body}
        self.assertNotIn('unsafe', words)
        self.assertNotIn('from_raw_parts', words)
        self.assertNotIn('from_raw_parts_mut', words)

    def test_local_manifest_is_source_bound_without_global_registration_mutation(self):
        sentinel = Path('/not-the-callback-manifest')
        with patch.object(kani.kani_obligations, 'MANIFEST', sentinel):
            callback.register()
            self.assertEqual(kani.kani_obligations.MANIFEST, sentinel)
        before = callback.snapshot()
        self.assertEqual(callback.local_manifest(before), tomllib.loads(callback.MANIFEST.read_text()))
        before[str(callback.MANIFEST.relative_to(callback.ROOT))] = '0' * 64
        with self.assertRaisesRegex(RuntimeError, 'manifest changed'):
            callback.local_manifest(before)

    def test_scope_boundaries_keep_sparse_experiments_unqualified(self):
        for suite in callback.SUITES:
            status = kani.result_status('native-callbacks-' + suite)
            if suite.endswith('-research'): self.assertEqual(status, 'EXPERIMENTAL_UNQUALIFIED')
            else: self.assertIn(status, ('PASS', 'EXPECTED_COUNTEREXAMPLE'))
        self.assertTrue(callback.SUPPORT in callback.sources())
        self.assertTrue(callback.MANIFEST in callback.sources())
        self.assertTrue(Path(frontend.__file__) in callback.sources())

    def test_dirty_factory_is_refused_before_tool_capture(self):
        with patch.object(callback.run_receipt, 'checkout', side_effect=RuntimeError('dirty factory')), \
             patch.object(kani.kani_install, 'capture') as invoked:
            with self.assertRaisesRegex(RuntimeError, 'dirty factory'):
                callback.run('dense-positive', 90)
            invoked.assert_not_called()
        with patch.object(callback.run_receipt, 'checkout', side_effect=RuntimeError('dirty factory')), \
             patch.object(callback.native_witness, 'compiler_identity') as invoked:
            with self.assertRaisesRegex(RuntimeError, 'dirty factory'): callback.native()
            invoked.assert_not_called()

    def native_error(self, case, staged):
        code, message, anchor = callback.CASES[case]
        source = callback.NATIVE.read_text()
        return {'level': 'error', 'message': message, 'code': {'code': code} if code else None,
                'spans': [{'file_name': str(staged), 'is_primary': True,
                           'line_start': source.count('\n', 0, source.index(anchor)) + 1}]}

    def test_native_controls_require_exact_code_anchor_and_only_one_fault(self):
        for case in callback.CASES:
            with tempfile.TemporaryDirectory() as temporary:
                staged = Path(temporary) / 'main.rs'
                error = self.native_error(case, staged)
                callback.validate_rejection(json.dumps(error), 1, case, staged)
                for mutation in ('code', 'message', 'line', 'file', 'duplicate', 'exit'):
                    changed = copy.deepcopy(error)
                    code, errors = 1, [changed]
                    if mutation == 'code': changed['code'] = {'code': 'E9999'}
                    elif mutation == 'message': changed['message'] = 'unrelated error'
                    elif mutation == 'line': changed['spans'][0]['line_start'] += 1
                    elif mutation == 'file': changed['spans'][0]['file_name'] += '.other'
                    elif mutation == 'duplicate': errors.append(copy.deepcopy(changed))
                    else: code = 0
                    with self.subTest(case=case, mutation=mutation), self.assertRaises(RuntimeError):
                        callback.validate_rejection('\n'.join(map(json.dumps, errors)), code, case, staged)

    def test_frontend_preserves_actual_sdk_bytes_after_erased_annotations(self):
        for path in (frontend.MEMORY, frontend.REGION, frontend.ERROR, frontend.POOL):
            staged = frontend.annotate(path.read_text())
            self.assertIn('#[creusot_std::prelude::trusted]', staged)
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            staged = frontend.stage(output)
            self.assertEqual((output / 'src/native_callback_frontend.rs').read_bytes(), frontend.PROOF.read_bytes())
            self.assertEqual(staged, {name: kani.sha(output / name) for name in staged})

    def test_frontend_requires_exact_dyn_rejection_and_no_backend_fatal(self):
        log = ('error: forbidden dyn type: dyn memory::region::RetainedBounds '
               '(dyn support is currently minimal, please open an issue to improve this feature)\n'
               'error: could not compile `page-pool-creusot` (lib) due to 1 previous error\n'
               'Error: Compilation failed\n')
        frontend.validate_rejection(log, 1)
        for suffix in (*FATAL, 'error: unrelated compiler failure\n'):
            with self.subTest(suffix=suffix), self.assertRaises(RuntimeError):
                frontend.validate_rejection(log + suffix, 1)
        for code in (0, 2, -11, True):
            with self.assertRaises(RuntimeError): frontend.validate_rejection(log, code)
        with self.assertRaises(RuntimeError): frontend.validate_rejection(log.replace('RetainedBounds', 'Other'), 1)


if __name__ == '__main__': unittest.main()
