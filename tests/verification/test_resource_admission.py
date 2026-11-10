"""Negative resource proof gates must reject omitted imports and unrelated failures."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import call, patch
import re
from contextlib import ExitStack, redirect_stdout
from types import SimpleNamespace
import io

import creusot_report as reports
import resource_admission as resource


class ResourceNegativeReports(unittest.TestCase):
    expected = {'producer/proof.json': 'vc_producer', 'witness/proof.json': 'vc_witness'}

    def fixture(self, root):
        inventory = {name: {goal, 'vc_import'} for name, goal in self.expected.items()}
        for name, goal in self.expected.items():
            path = Path(root) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            node = {'prover': 'z3', 'time': 0.01}
            main = {'tactic': 'split_vc', 'children': [node, None]} if name.startswith('witness') else node
            path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {goal: main, 'vc_import': node}}}))
        return inventory

    def change(self, root, name, update):
        path = Path(root) / name
        value = json.loads(path.read_text())
        update(value['proofs']['Coma'])
        path.write_text(json.dumps(value))

    def validate(self, root, inventory):
        return reports.validate_negative_directory(root, inventory, self.expected, 'witness/proof.json')

    def test_complete_scope_and_designated_open_only(self):
        with tempfile.TemporaryDirectory() as root:
            inventory = self.fixture(root)
            self.assertEqual(self.validate(root, inventory)['open_goals'], 1)
            self.change(root, 'witness/proof.json', lambda goals: goals.pop('vc_import'))
            with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected negative verification goals'):
                self.validate(root, inventory)

    def test_imported_or_other_report_failure_is_not_the_control(self):
        for file, goal in [('witness/proof.json', 'vc_import'), ('producer/proof.json', 'vc_producer')]:
            with self.subTest(file=file), tempfile.TemporaryDirectory() as root:
                inventory = self.fixture(root)
                self.change(root, file, lambda goals: goals.update({goal: None}))
                with self.assertRaises(RuntimeError):
                    self.validate(root, inventory)

    def test_missing_file_and_extra_goal_fail_closed(self):
        with tempfile.TemporaryDirectory() as root:
            inventory = self.fixture(root)
            self.change(root, 'producer/proof.json', lambda goals: goals.update(vc_extra={'prover': 'z3', 'time': 0.01}))
            with self.assertRaises(RuntimeError):
                self.validate(root, inventory)
            self.fixture(root)
            (Path(root) / 'producer/proof.json').unlink()
            with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected negative proof files'):
                self.validate(root, inventory)

    def test_changed_inventory_is_rechecked_before_report_consumption(self):
        with tempfile.TemporaryDirectory() as root:
            inventory = self.fixture(root)
            changed = reports.GoalInventory(inventory, (), (), {'missing': 'hash'})
            with self.assertRaisesRegex(RuntimeError, 'Translation, imports or Why3 changed'):
                self.validate(root, changed)


class ResourceCompileControls(unittest.TestCase):
    def test_unrelated_borrow_or_erasure_failure_rejected(self):
        with tempfile.TemporaryDirectory() as root:
            source = Path(root) / 'src/resource_admission.rs'
            source.parent.mkdir()
            source.write_text(resource.EXTRA['overlap'][1])
            with self.assertRaises(RuntimeError):
                resource.compilation_rejection('overlap',
                    'error[E0502]: cannot borrow `other` as mutable\n'
                    'error: could not compile `x` due to 1 previous error', 1, source)
            with self.assertRaises(RuntimeError):
                resource.compilation_rejection('erasure',
                    'error: wrong erasure target\nerror: could not compile `x` due to 1 previous error', 1, source)

    def test_warning_locations_do_not_mask_designated_rejection(self):
        with tempfile.TemporaryDirectory() as root:
            source = Path(root) / 'src/resource_admission.rs'
            source.parent.mkdir()
            source.write_text(resource.EXTRA['overlap'][1])
            anchor = '    let unique = unsafe { Perm::as_mut(pointer, ghost!(&mut *permission.inner)) };'
            line = source.read_text().splitlines().index(anchor) + 1
            log = ('warning: unrelated source warning\n --> src/other.rs:1:1\n'
                   'error[E0502]: cannot borrow `permission` as mutable because it is also borrowed as immutable\n'
                   f' --> src/resource_admission.rs:{line}:62\n{anchor}\n'
                   'error: could not compile `x` due to 1 previous error; 1 warning emitted')
            resource.compilation_rejection('overlap', log, 1, source)

    def test_borrow_kind_with_wrong_source_location_rejected(self):
        with tempfile.TemporaryDirectory() as root:
            source = Path(root) / 'src/resource_admission.rs'
            source.parent.mkdir()
            source.write_text(resource.EXTRA['duplicate'][1])
            log = ('error[E0499]: cannot borrow `permission` as mutable more than once at a time\n'
                   ' --> src/other.rs:4:1\n'
                   'let second = ghost!(&mut *permission.inner);\n'
                   'error: could not compile `x` due to 1 previous error')
            with self.assertRaisesRegex(RuntimeError, 'outside its intended loan'):
                resource.compilation_rejection('duplicate', log, 1, source)


class ResourceHelperControls(unittest.TestCase):
    def test_mutations_stay_inside_the_existing_witness_and_preserve_method_set(self):
        source = (resource.creusot.PROOF_DIR / 'resource_admission.rs').read_text()
        methods = re.findall(r'\bfn\s+(\w+)\s*\(', source)
        for mode, (helpers, snippet) in resource.ADMISSION_CONTROLS.items():
            with self.subTest(mode=mode):
                changed = resource.mutate_admission_control(source, mode)
                self.assertEqual(re.findall(r'\bfn\s+(\w+)\s*\(', changed), methods)
                self.assertIn('pub(super) fn actual_owner_witness() {' + snippet, changed)
                self.assertEqual(changed.replace(snippet, '', 1), source)
                for helper in helpers:
                    self.assertNotIn(helper, reports.OWNED_PROGRAM_HELPERS)
                with self.assertRaisesRegex(RuntimeError, 'witness anchor changed'):
                    resource.mutate_admission_control(source.replace('actual_owner_witness()', 'changed_witness()'), mode)

    def test_only_exact_helper_and_witness_rejection_qualifies(self):
        root = Path('/private/verif/page_pool/proof')
        witness = root / resource.PREFIX / 'actual_owner_witness.coma'
        for mode, (helpers, _) in resource.ADMISSION_CONTROLS.items():
            with self.assertRaises(RuntimeError) as rejected:
                reports.audit_checked_coma('\n'.join('let ' + helper + ' = any' for helper in helpers), source_path=witness)
            resource.admission_rejection(mode, rejected.exception, root)
            for text in ('Why3 goal enumeration failed', 'Creusot translation failed',
                         str(rejected.exception).replace(str(witness), str(witness.with_name('other.coma'))),
                         str(rejected.exception).replace(helpers[-1], 'eq_Run')):
                with self.subTest(mode=mode, text=text), self.assertRaisesRegex(RuntimeError, 'designated witness/helper'):
                    resource.admission_rejection(mode, RuntimeError(text), root)

    def test_partial_clone_dependency_rejection_does_not_qualify(self):
        root = Path('/private/verif/page_pool/proof')
        witness = root / resource.PREFIX / 'actual_owner_witness.coma'
        with self.assertRaises(RuntimeError) as rejected:
            reports.audit_checked_coma('let cloned_Run = any', source_path=witness)
        with self.assertRaisesRegex(RuntimeError, 'designated witness/helper'):
            resource.admission_rejection('cloned', rejected.exception, root)

    def test_cli_all_and_individual_modes_include_both_admission_controls(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(resource.creusot, 'TEMP', Path(directory)), \
                patch.object(resource.creusot, 'run') as positive, patch.object(resource, 'run_negative') as negative:
            resource.main(['all'])
            positive.assert_called_once()
            self.assertEqual(negative.call_args_list, [call(mode) for mode in resource.CONTROLS])
            for mode in resource.ADMISSION_CONTROLS:
                negative.reset_mock()
                resource.main([mode])
                negative.assert_called_once_with(mode)

    def run_control(self, mode, *, compile_failure=False, unrelated=False, admitted=False):
        with tempfile.TemporaryDirectory(dir=resource.creusot.TEMP) as directory, ExitStack() as mocks:
            temp = Path(directory)
            mocks.enter_context(patch.object(resource.creusot, 'TEMP', temp))
            mocks.enter_context(patch.object(resource.creusot, 'validate_source'))
            # This control tests translation/admission, not an installed prover.
            binaries = {'fixture': 'synthetic immutable verifier identity'}
            mocks.enter_context(patch.object(resource.creusot, 'validate_binaries', return_value=binaries))
            actual_run = resource.subprocess.run
            compiler_calls = []
            def translate(argv, **kwargs):
                if str(argv[0]) == 'git':
                    return actual_run(argv, **kwargs)
                compiler_calls.append(argv)
                self.assertIn('--erasure-check=error', argv)
                self.assertIn('--only=coma', argv)
                self.assertNotIn('--only=prove', argv)
                return SimpleNamespace(returncode=int(compile_failure))
            compiler = mocks.enter_context(patch.object(resource.subprocess, 'run', side_effect=translate))
            def enumerate_goals(proof_root, expected, *args, **kwargs):
                self.assertEqual(expected, reports.EXPECTED)
                self.assertEqual(kwargs['translation_root'], proof_root.parent.parent)
                if not admitted:
                    helpers = ('eq_Run',) if unrelated else resource.ADMISSION_CONTROLS[mode][0]
                    reports.audit_checked_coma('\n'.join('let ' + helper + ' = any' for helper in helpers),
                        source_path=proof_root / resource.PREFIX / 'actual_owner_witness.coma')
                return SimpleNamespace()
            inventory = mocks.enter_context(patch.object(reports, 'goal_inventory', side_effect=enumerate_goals))
            with redirect_stdout(io.StringIO()): resource.run_negative(mode)
            self.assertEqual(len(compiler_calls), 1)
            self.assertEqual(inventory.call_count, 1)

    def test_admission_control_uses_strict_translation_and_never_starts_a_solver(self):
        for mode in resource.ADMISSION_CONTROLS:
            with self.subTest(mode=mode): self.run_control(mode)

    def test_compile_failure_unrelated_gate_or_missing_rejection_cannot_qualify(self):
        for mutation, message in (('compile_failure', 'did not translate successfully'),
                                  ('unrelated', 'designated witness/helper'), ('admitted', 'Unchecked helper admitted')):
            with self.subTest(mutation=mutation), self.assertRaisesRegex(RuntimeError, message):
                self.run_control('cloned', **{mutation: True})


if __name__ == '__main__':
    unittest.main()
