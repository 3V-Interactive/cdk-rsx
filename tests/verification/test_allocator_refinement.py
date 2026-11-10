"""Checked bodies must not bypass the qualified Ghost/memory-effect callees."""
import unittest
from pathlib import Path
import tempfile
from types import SimpleNamespace
from unittest.mock import patch

import allocator_refinement as subject


class VerifiedCalleeAudit(unittest.TestCase):
    def test_metadata_checkout_or_staged_symlink_drift_is_rejected_before_inventory(self):
        for mutation, error in (('metadata', 'Allocator metadata changed'),
                                ('checkout', 'Allocator checkout changed'),
                                ('symlink', 'missing or symlinked')):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                changed = False

                def git(where, *args):
                    if args == ('rev-parse', 'HEAD'):
                        return 'changed' if changed and mutation == 'checkout' else 'frozen'
                    return ''

                def compile_only(*args, cwd, **kwargs):
                    nonlocal changed
                    changed = True
                    if mutation == 'metadata':
                        with (cwd / 'inputs.json').open('a') as output:
                            output.write(' ')
                    elif mutation == 'symlink':
                        path = cwd / 'src/coalesce.rs'
                        original = path.read_bytes()
                        path.unlink()
                        target = cwd / 'same-bytes.rs'
                        target.write_bytes(original)
                        path.symlink_to(target)
                    return SimpleNamespace(returncode=0)

                with patch.object(subject.creusot, 'TEMP', Path(directory)), \
                     patch.object(subject.creusot, 'validate_source'), \
                     patch.object(subject.creusot, 'validate_binaries', return_value={}), \
                     patch.object(subject.creusot, 'git', side_effect=git), \
                     patch.object(subject.buddy_numeric, 'audit'), \
                     patch.object(subject.buddy_clear_bridge, 'audit'), \
                     patch.object(subject.buddy_steps_bridge, 'audit'), \
                     patch.object(subject.subprocess, 'run', side_effect=compile_only), \
                     patch.object(subject.creusot_report, 'goal_inventory') as inventory:
                    with self.assertRaisesRegex(RuntimeError, error):
                        subject.run(None, translate_only=True)
                    inventory.assert_not_called()

    def test_universal_control_changes_only_checked_contract_and_keeps_both_helpers_required(self):
        with tempfile.TemporaryDirectory() as directory:
            positive, negative = Path(directory) / 'positive', Path(directory) / 'negative'
            positive.mkdir(); negative.mkdir()
            subject.stage(positive, None)
            subject.stage(negative, 'coverage-semantic')
            self.assertEqual((positive / 'src/lib.rs').read_bytes(), (negative / 'src/lib.rs').read_bytes())
            before = (positive / 'src/coalesce.rs').read_text()
            after = (negative / 'src/coalesce.rs').read_text()
            self.assertEqual(after, before.replace(
                '== free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell))]',
                '== free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell))]'
                '\n#[ensures(forall<cell: usize> cell < 256usize ==> '
                'free_prefix((^*own).val().free@, cell, 8) '
                '== free_prefix((**own).val().free@, cell, 8) + pending(offset, order, cell) + 1)]', 1))
            self.assertIn('coalesce/merge_coverage_all/proof.json', subject.EXPECTED)
            self.assertIn('coalesce/insertion_coverage_all/proof.json', subject.EXPECTED)

    def test_prefix_control_retains_exact_target_and_changes_only_checked_decrement(self):
        with tempfile.TemporaryDirectory() as directory:
            positive, negative = Path(directory) / 'positive', Path(directory) / 'negative'
            positive.mkdir(); negative.mkdir()
            subject.stage(positive, None)
            subject.stage(negative, 'prefix-erasure')
            self.assertEqual((positive / 'src/lib.rs').read_bytes(), (negative / 'src/lib.rs').read_bytes())
            before = (positive / 'src/coalesce.rs').read_text()
            after = (negative / 'src/coalesce.rs').read_text()
            self.assertEqual(after, before.replace('.live_spans -= 1;', '.live_spans -= 2;'))
            self.assertIn('coalesce/release_live_count_proof/proof.json', subject.EXPECTED)
            self.assertIn('coalesce/release_nonfinal_client/proof.json', subject.EXPECTED)

    def test_logical_rejection_requires_the_callers_exact_goal(self):
        log = "Goal Coma.vc_release_metadata_proof: failed\nError: 1 unproved file\nError: 'why3find prove' failed\n"
        subject.require_logical_rejection(log, 1, 'vc_release_metadata_proof')
        for goal in ('vc_split_metadata_proof', 'vc_block_bytes_proof'):
            with self.subTest(goal=goal), self.assertRaises(RuntimeError):
                subject.require_logical_rejection(log, 1, goal)
        for extra in ('LLVM ERROR: unrelated crash\n',
                      "thread 'rustc' panicked at backend.rs:1\n",
                      '\x1b[31mFATAL: unrelated backend failure\x1b[0m\n',
                      '{"reason":"compiler-message","message":{"level":"error"}}\n'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                subject.require_logical_rejection(log + extra, 1, 'vc_release_metadata_proof')

    def test_all_separately_staged_originals_are_rejected(self):
        for body in (
            'unsafe { super::clear_free(page, 512, 1); }',
            'let count = super::coverage::free_count(words, cell);',
            'let operation = super::clear_free; unsafe { operation(page, 512, 1); }',
            'let operation = super::coverage::free_count; operation(words, cell);',
            'unsafe { super::proof_release_metadata(page, offset, order); }',
            'unsafe { super::proof_release_live_count(page); }',
            'let f = super::proof_release_live_count;',
            'unsafe { (super::set_free)(page, offset, order); }',
            '#[erasure(super::set_free)] unsafe fn same_line() { super::clear_free(page, offset, order); }',
        ):
            with self.subTest(body=body), self.assertRaisesRegex(RuntimeError, 'Original trusted target referenced'):
                subject.audit_checked_source('fn checked() { ' + body + ' }')

    def test_exact_erasure_attribute_is_not_a_runtime_call(self):
        subject.audit_checked_source('#[erasure(super::clear_free)]\nfn checked() { clear::clear_free_import(page, offset, order, own); }')

    def test_checked_and_qualified_names_remain_allowed(self):
        subject.audit_checked_source('fn checked() { tree_index_proof(offset, order); set_free_proof(page, offset, order, own); }')

    def test_proof_cannot_add_a_trusted_helper(self):
        for body in ('#[trusted]\nfn unchecked() {}', '#[\ntrusted\n] fn unchecked() {}',
                     '#[cfg_attr(proof, creusot::trusted)] fn unchecked() {}',
                     'fn unchecked() { Ghost /*same operation*/ :: conjure(); }'):
            with self.subTest(body=body), self.assertRaisesRegex(RuntimeError, 'unchecked assumption'):
                subject.audit_checked_source(body)

    def test_appended_raw_helper_is_rejected_before_staging_or_reports(self):
        for body in ('super::clear_free(page, offset, order);',
                     'super::coverage::free_count(words, cell);'):
            with self.subTest(body=body), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                proof = root / 'buddy.rs'
                proof.write_text(subject.PROOF.read_text() + '\nunsafe fn bypass() { ' + body + ' }\n')
                with patch.object(subject, 'PROOF', proof), self.assertRaisesRegex(RuntimeError, 'Original trusted target referenced'):
                    subject.stage(root / 'prospective-green-output', None)
                self.assertFalse((root / 'prospective-green-output').exists())


if __name__ == '__main__':
    unittest.main()
