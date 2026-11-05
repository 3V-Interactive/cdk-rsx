"""Actual-source prefix, complete obligations and provenance postcheck regressions."""
from pathlib import Path
import copy
import tempfile
import unittest
from unittest.mock import patch

import kani
import allocation_facade as facade
from test_kani import report


class AllocationFacade(unittest.TestCase):
    def test_complete_actual_transient_prefix_and_selected_proof(self):
        original = (kani.PLATFORM / 'transient.rs').read_bytes()
        for suite in facade.EXPECTED:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as directory:
                output = Path(directory)
                hashes = facade.stage(output, suite)
                source = (output / 'transient.rs').read_bytes()
                self.assertEqual(source[:len(original)], original)
                self.assertEqual(source[len(original):].count(b'#[cfg(kani)] mod proofs'), 1)
                selected = 'allocation_facade_negative.rs' if suite in facade.NEGATIVES else 'allocation_facade.rs'
                self.assertIn(str(facade.PROOFS / selected).encode(), source[len(original):])
                self.assertEqual(hashes, {name: kani.sha(output / name) for name in hashes})

    def test_every_required_obligation_is_mandatory(self):
        with patch.dict(kani.EXPECTED_HARNESSES, facade.EXPECTED), \
             patch.dict(kani.NEGATIVE_CONTROLS, facade.NEGATIVES):
            for suite in facade.EXPECTED:
                original = report(suite)
                exit_code = int(suite in facade.NEGATIVES)
                kani.validate_report(original, suite, exit_code)
                for ri, result in enumerate(original['verification_results']['results']):
                    for ci in range(len(result['checks'])):
                        with self.subTest(suite=suite, harness=result['harness_id'], check=ci):
                            value = copy.deepcopy(original)
                            value['verification_results']['results'][ri]['checks'].pop(ci)
                            with self.assertRaises(RuntimeError):
                                kani.validate_report(value, suite, exit_code)

    def test_reachable_cases_and_only_designated_negative(self):
        with patch.dict(kani.EXPECTED_HARNESSES, facade.EXPECTED), \
             patch.dict(kani.NEGATIVE_CONTROLS, facade.NEGATIVES):
            for suite in facade.EXPECTED:
                value = report(suite)
                checks = value['verification_results']['results'][0]['checks']
                if suite in facade.NEGATIVES:
                    next(x for x in checks if x['status'] == 'Success')['status'] = 'Failure'
                else:
                    next(x for x in checks if x['category'] == 'cover')['status'] = 'Unsatisfied'
                with self.subTest(suite=suite), self.assertRaises(RuntimeError):
                    kani.validate_report(value, suite, int(suite in facade.NEGATIVES))

    def test_metadata_or_staged_content_tampering_refused(self):
        for mode in ('source', 'staged', 'metadata', 'metadata-link', 'staged-link'):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                source = root / 'source.rs'
                source.write_text('original')
                output = root / 'run'
                output.mkdir()
                staged = output / 'main.rs'
                staged.write_text('staged')
                metadata = output / 'inputs.json'
                metadata.write_bytes(b'{}\n')
                before, hashes = {'source.rs': kani.sha(source)}, {'main.rs': kani.sha(staged)}
                if mode.endswith('-link'):
                    changed = metadata if mode == 'metadata-link' else staged
                    target = root / 'target'
                    changed.rename(target)
                    changed.symlink_to(target)
                else:
                    {'source': source, 'staged': staged, 'metadata': metadata}[mode].write_text('changed')
                with patch.object(facade, 'ROOT', root), self.assertRaises(RuntimeError):
                    facade.verify_inputs(output, [source], before, hashes, {}, 'factory', 'sdk', b'{}\n')

    def test_exact_repository_identities_and_clean_source_rechecked(self):
        for mutation in ('factory', 'sdk', 'dirty factory', 'dirty sdk'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                (root / 'inputs.json').write_bytes(b'{}\n')
                def git(where, *args):
                    is_sdk = Path(where).name == 'cdk-rsx'
                    if args == ('rev-parse', 'HEAD'):
                        expected = 'sdk' if is_sdk else 'factory'
                        return 'changed' if mutation == expected else expected
                    return 'dirty' if mutation == ('dirty sdk' if is_sdk else 'dirty factory') else ''
                with patch.object(kani, 'git', side_effect=git), \
                     self.assertRaises(RuntimeError):
                    facade.verify_inputs(root, [], {}, {}, {}, 'factory', 'sdk', b'{}\n')


if __name__ == '__main__':
    unittest.main()
