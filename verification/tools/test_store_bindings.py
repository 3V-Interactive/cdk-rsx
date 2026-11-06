"""Actual-source selection and independent obligation checks for Store metadata."""
from pathlib import Path
import tempfile
import unittest

import store_bindings as subject


class StoreBindings(unittest.TestCase):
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
        self.assertEqual(len(subject.kani.EXPECTED_HARNESSES[subject.key('positive')]), 4)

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


if __name__ == '__main__': unittest.main()
