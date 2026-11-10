"""Exact stable I/O bodies and complete symbolic-copy obligation admission."""
import copy
from pathlib import Path
import tempfile
import unittest

import kani
import stable_io as stable
from test_kani import report


class StableIoTests(unittest.TestCase):
    def setUp(self):
        stable.register()

    def test_actual_adapter_and_entire_capacity_source_preserved(self):
        original = (kani.PLATFORM / 'wasm.rs').read_text()
        selected = stable.source_parts(original)
        for anchor in ('fn checked(offset: u64, size: usize, limit: u64)',
                       'pub struct StableMemory {', 'impl StableMemory {',
                       'unsafe impl Memory for StableMemory {'):
            self.assertIn(stable.item(original, anchor), selected)
        for suite in stable.SUITES:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as folder:
                output = Path(folder)
                hashes = stable.stage(output, suite)
                self.assertEqual((output / 'stable_capacity.rs').read_bytes(),
                                 (kani.PLATFORM / 'stable_capacity.rs').read_bytes())
                self.assertIn(selected, (output / 'adapter.rs').read_text())
                self.assertIn(str(stable.PROOFS / stable.SUITES[suite][0]),
                              (output / 'adapter.rs').read_text())
                self.assertEqual(hashes, {name: kani.sha(output / name) for name in hashes})

    def test_no_call_primitive_mode_only_for_rejection_suites(self):
        for suite in stable.SUITES:
            with self.subTest(suite=suite):
                self.assertEqual(' --cfg=stable_io_reject' in stable.rustflags(suite),
                                 suite in ('rejected', 'bounds-negative'))
                self.assertIn('--check-cfg=cfg(stable_io_reject)', stable.rustflags(suite))

    def test_default_runs_every_admitted_fragment_and_all_fault_controls(self):
        self.assertEqual(set(stable.CORE), {'writer', 'reader', 'rejected', *stable.NEGATIVES})
        self.assertTrue(all(suite.endswith('-research') for suite in set(stable.SUITES) - set(stable.CORE)))

    def test_each_proof_role_matches_its_declared_compile_selection(self):
        source = (stable.PROOFS / 'stable_io.rs').read_text()
        for suite, (_, harnesses) in stable.SUITES.items():
            if suite in stable.NEGATIVES:
                continue
            for harness in harnesses:
                name = harness.rsplit('::', 1)[-1]
                marker = '#[cfg(' + stable.ROLES[suite] + ')]\n#[kani::proof]\nfn ' + name + '('
                self.assertIn(marker, source)

    def test_missing_or_duplicate_actual_item_rejected(self):
        original = (kani.PLATFORM / 'wasm.rs').read_text()
        for anchor in ('fn checked(offset: u64, size: usize, limit: u64)',
                       'pub struct StableMemory {', 'impl StableMemory {',
                       'unsafe impl Memory for StableMemory {'):
            with self.subTest(anchor=anchor):
                for changed in (original.replace(anchor, '__removed_source_anchor__', 1),
                                original + '\n' + stable.item(original, anchor)):
                    with self.assertRaisesRegex(RuntimeError, 'not unique'):
                        stable.source_parts(changed)

    def test_every_required_assertion_cover_and_helper_must_be_present(self):
        for suite in stable.SUITES:
            key = 'stable-io-' + suite
            original = report(key)
            for result_index, result in enumerate(original['verification_results']['results']):
                for check_index in range(len(result['checks'])):
                    with self.subTest(suite=suite, harness=result['harness_id'], check=check_index):
                        changed = copy.deepcopy(original)
                        changed['verification_results']['results'][result_index]['checks'].pop(check_index)
                        with self.assertRaises(RuntimeError):
                            kani.validate_report(changed, key, int(suite in stable.NEGATIVES))

    def test_required_semantic_helpers_cannot_be_unreachable(self):
        key = 'stable-io-writer'
        original = report(key)
        for result_index, result in enumerate(original['verification_results']['results']):
            if result['harness_id'].endswith('symbolic_native_copy_qualification'):
                continue
            check_index = next(index for index, check in enumerate(result['checks'])
                               if check['location']['file'].endswith('stable_io_support.rs'))
            changed = copy.deepcopy(original)
            changed['verification_results']['results'][result_index]['checks'][check_index]['status'] = 'Unreachable'
            with self.assertRaises(RuntimeError):
                kani.validate_report(changed, key, 0)

    def test_each_negative_requires_only_its_designated_failure(self):
        for suite in stable.NEGATIVES:
            key = 'stable-io-' + suite
            original = report(key)
            kani.validate_report(original, key, 1)
            for mode in ('different failure', 'extra failure', 'wrong exit'):
                changed = copy.deepcopy(original)
                checks = changed['verification_results']['results'][0]['checks']
                failed = next(check for check in checks if check['status'] == 'Failure')
                if mode == 'different failure':
                    failed['description'] = 'unrelated failed assertion'
                elif mode == 'extra failure':
                    next(check for check in checks if check['category'] == 'assertion'
                         and check['status'] == 'Success')['status'] = 'Failure'
                with self.subTest(suite=suite, mode=mode), self.assertRaises(RuntimeError):
                    kani.validate_report(changed, key, 0 if mode == 'wrong exit' else 1)

    def test_missing_trace_and_matching_summary_rejected(self):
        key = 'stable-io-writer'
        original = report(key)
        for index in range(len(original['verification_results']['results'])):
            changed = copy.deepcopy(original)
            results = changed['verification_results']['results']
            results.pop(index)
            summary = changed['verification_results']['summary']
            summary.update(executed=len(results), total_harnesses=len(results), successful=len(results))
            with self.assertRaises(RuntimeError):
                kani.validate_report(changed, key, 0)


if __name__ == '__main__':
    unittest.main()
