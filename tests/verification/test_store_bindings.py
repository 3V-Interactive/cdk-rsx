"""Actual-source selection and independent obligation checks for Store metadata."""
from contextlib import ExitStack
from pathlib import Path
import copy
import tempfile
import unittest
from unittest.mock import patch

import store_bindings as subject


class StoreBindings(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        stack.enter_context(patch.dict(subject.kani.EXPECTED_HARNESSES))
        stack.enter_context(patch.dict(subject.kani.NEGATIVE_CONTROLS))

    def test_complete_actual_directory_closures_survive_staging(self):
        source, fragments = subject.context()
        backend = subject.BACKEND.read_text()
        for name in ('slot', 'resolve_bound', 'update', 'insert', 'remove'):
            method = subject.complete_item(backend, 'pub(crate) fn ' + name + ('<' if name == 'insert' else '('))
            body = subject.closure(method, 'self.directory(|d| {')
            self.assertIn(body, fragments)
            self.assertIn(body, source)
        self.assertIn('slot.binding_epoch != binding_epoch', source)
        self.assertIn('slot.generation != id.generation || slot.state == VACANT', source)
        self.assertNotIn('unsafe {', source)
        self.assertNotIn('Box::from_raw', source)

    def test_resealed_epoch_mutation_does_not_self_authorize(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            subject.stage(output)
            subject.verify_stage(output)
            path = output / 'context.rs'
            path.write_text(path.read_text().replace('slot.binding_epoch != binding_epoch', 'slot.binding_epoch == binding_epoch'))
            changed = subject.kani.sha(path)
            self.assertTrue(changed)
            with self.assertRaisesRegex(RuntimeError, 'canonical selected directory source changed'):
                subject.verify_stage(output)

    def test_identical_staged_alias_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            subject.stage(output)
            path = output / 'context.rs'
            real = output / 'same.rs'
            path.rename(real)
            path.symlink_to(real)
            with self.assertRaisesRegex(RuntimeError, 'canonical selected directory source changed'):
                subject.verify_stage(output)

    def test_every_selected_suite_has_pinned_authored_obligations(self):
        subject.register()
        manifest = subject.tomllib.loads(subject.MANIFEST.read_text())
        for suite in subject.SUITES:
            obligations = subject.kani.kani_obligations.required(subject.key(suite),
                subject.kani.EXPECTED_HARNESSES[subject.key(suite)], manifest=manifest)
            self.assertTrue(obligations)
            self.assertTrue(all(len(items) >= 2 for items in obligations.values()))
        self.assertEqual(len(subject.kani.EXPECTED_HARNESSES[subject.key('positive')]), 6)

    def test_harness_context_includes_only_the_selected_authored_file(self):
        for suite, (file, _) in subject.SUITES.items():
            source, _ = subject.staged_main(suite)
            self.assertIn(str(subject.PROOFS / file), source)
            self.assertEqual(source.count('include!('), 1)
            self.assertIn('Global as Nyxus', source)
            self.assertIn('native64', subject.COMPONENT_SCOPE)

    def test_body_control_targets_the_compiler_input(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            staged, _ = subject.stage(output, 'positive')
            self.assertEqual(set(staged), {'context.rs'})
            subject.verify_stage(output, 'positive')
            path = output / 'context.rs'
            self.assertEqual(path.read_text(), subject.staged_main('positive')[0])
            path.write_text(path.read_text().replace('slot.binding_epoch != binding_epoch', 'slot.binding_epoch == binding_epoch'))
            with self.assertRaisesRegex(RuntimeError, 'canonical selected directory source changed'):
                subject.verify_stage(output, 'positive')

    def test_negative_marker_copied_to_another_location_is_refused(self):
        subject.register()
        manifest = subject.tomllib.loads(subject.MANIFEST.read_text())
        for suite, marker in subject.NEGATIVES.items():
            inventory = subject.kani.kani_obligations.required(subject.key(suite),
                subject.kani.EXPECTED_HARNESSES[subject.key(suite)], manifest=manifest)
            results = []
            for harness, obligations in inventory.items():
                checks = [item.check() for item in obligations]
                next(check for check in checks if marker in check['description'])['status'] = 'Failure'
                results.append({'harness_id': harness, 'status': 'Failure', 'checks': checks})
            report = {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': 1,
                    'total_harnesses': 1, 'successful': 0, 'failed': 1}, 'results': results}}
            subject.validate_report(report, suite, 1, manifest)
            changed = copy.deepcopy(report)
            checks = changed['verification_results']['results'][0]['checks']
            target = next(check for check in checks if marker in check['description'])
            target['status'] = 'Success'
            false = copy.deepcopy(target)
            false['status'] = 'Failure'
            false['location']['line'] = '1'
            checks.append(false)
            with self.subTest(suite=suite), self.assertRaisesRegex(RuntimeError, 'designated source assertion'):
                subject.validate_report(changed, suite, 1, manifest)


if __name__ == '__main__': unittest.main()
