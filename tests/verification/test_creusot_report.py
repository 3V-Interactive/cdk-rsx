"""Regression checks for refusing incomplete deductive proof results."""
from pathlib import Path
import json
import tempfile
import unittest
from unittest.mock import patch
import subprocess
import sys

import creusot_report as checker
import creusot


def leaf():
    return {'prover': 'cvc5', 'time': 0.1}


def report(main='vc_example'):
    return {'profile': [], 'proofs': {'Coma': {main: {
        'tactic': 'split_vc', 'children': [leaf(), leaf()],
    }, 'vc_callee_precondition': leaf()}}}


class Reports(unittest.TestCase):
    def reject(self, value):
        with self.assertRaises(RuntimeError):
            checker.validate_report(value, 'vc_example', {'vc_example', 'vc_callee_precondition'})

    def test_complete_report(self):
        self.assertEqual(checker.validate_report(report(), 'vc_example', {'vc_example', 'vc_callee_precondition'}),
                         {'goal_count': 2, 'prover_leaves': 3})

    def test_main_goal_missing(self):
        self.reject(report('vc_wrong_function'))

    def test_null_main_goal(self):
        value = report()
        value['proofs']['Coma']['vc_example'] = None
        self.reject(value)

    def test_null_imported_goal(self):
        value = report()
        value['proofs']['Coma']['vc_callee_precondition'] = None
        self.reject(value)

    def test_deleted_or_replaced_imported_goal(self):
        for replacement in (False, True):
            value = report()
            node = value['proofs']['Coma'].pop('vc_callee_precondition')
            if replacement:
                value['proofs']['Coma']['vc_unrelated_success'] = node
            self.reject(value)

    def test_nested_open_goal(self):
        value = report()
        value['proofs']['Coma']['vc_example']['children'][1] = None
        self.reject(value)

    def test_empty_decomposition(self):
        value = report()
        value['proofs']['Coma']['vc_example']['children'] = []
        self.reject(value)

    def test_unknown_tactic(self):
        value = report()
        value['proofs']['Coma']['vc_example']['tactic'] = 'admit'
        self.reject(value)

    def test_unexpected_outcome(self):
        value = report()
        value['proofs']['Coma']['vc_example'] = {'status': 'valid'}
        self.reject(value)

    def test_unknown_prover(self):
        value = report()
        value['proofs']['Coma']['vc_callee_precondition']['prover'] = 'unknown'
        self.reject(value)

    def test_bad_times(self):
        for elapsed in (-1, True, '0.1', float('inf'), float('nan')):
            with self.subTest(elapsed=elapsed):
                value = report()
                value['proofs']['Coma']['vc_callee_precondition']['time'] = elapsed
                self.reject(value)

    def test_malformed_schema(self):
        for change in ('top', 'module', 'profile', 'node'):
            with self.subTest(change=change):
                value = report()
                if change == 'top':
                    value['success'] = True
                elif change == 'module':
                    value['proofs']['Other'] = {}
                elif change == 'profile':
                    value['profile'] = {'trusted': True}
                else:
                    value['proofs']['Coma']['vc_callee_precondition']['trusted'] = True
                self.reject(value)

    def test_duplicate_keys(self):
        with self.assertRaises(RuntimeError):
            checker.parse_report('{"profile":[],"profile":[]}')
        with self.assertRaises(RuntimeError):
            checker.parse_report('{"profile":[],"proofs":{"Coma":{"vc_example":null,"vc_example":null}}}')

    def test_nonfinite_and_truncated_json(self):
        for raw in ('{"x":NaN}', '{"x":Infinity}', '{"x":', '{}{}'):
            with self.subTest(raw=raw), self.assertRaises(RuntimeError):
                checker.parse_report(raw)

    def test_depth_limit(self):
        value = leaf()
        for _ in range(66):
            value = {'tactic': 'split_vc', 'children': [value]}
        with self.assertRaises(RuntimeError):
            checker.proved_leaves(value)

    def negative(self):
        value = report()
        del value['proofs']['Coma']['vc_callee_precondition']
        value['proofs']['Coma']['vc_example']['children'].append(None)
        return value

    def test_expected_negative(self):
        self.assertEqual(checker.validate_expected_rejection(self.negative(), 'vc_example', {'vc_example'}),
                         {'prover_leaves': 2, 'open_goals': 1})

    def test_expected_negative_with_exact_proved_imports(self):
        value = self.negative()
        value['proofs']['Coma']['vc_imported'] = leaf()
        self.assertEqual(checker.validate_expected_rejection(value, 'vc_example',
                         {'vc_example', 'vc_imported'}), {'prover_leaves': 3, 'open_goals': 1})

    def test_negative_import_omission_open_and_replacement_rejected(self):
        for change in ('omitted', 'open', 'replaced'):
            with self.subTest(change=change), self.assertRaises(RuntimeError):
                value = self.negative()
                value['proofs']['Coma']['vc_imported'] = leaf()
                if change == 'omitted':
                    del value['proofs']['Coma']['vc_imported']
                elif change == 'open':
                    value['proofs']['Coma']['vc_imported'] = None
                else:
                    value['proofs']['Coma']['vc_other'] = value['proofs']['Coma'].pop('vc_imported')
                checker.validate_expected_rejection(value, 'vc_example', {'vc_example', 'vc_imported'})

    def test_negative_null_main_with_exact_proved_import(self):
        value = self.negative()
        value['proofs']['Coma']['vc_example'] = None
        value['proofs']['Coma']['vc_imported'] = leaf()
        self.assertEqual(checker.validate_expected_rejection(value, 'vc_example',
                         {'vc_example', 'vc_imported'}), {'prover_leaves': 1, 'open_goals': 1})

    def test_negative_rejects_bad_schema_and_prover(self):
        for change in ('schema', 'prover'):
            with self.subTest(change=change), self.assertRaises(RuntimeError):
                value = self.negative()
                if change == 'schema':
                    value['profile'] = {}
                else:
                    value['proofs']['Coma']['vc_example']['children'][0]['prover'] = 'unknown'
                checker.validate_expected_rejection(value, 'vc_example', {'vc_example'})

    def test_negative_rejects_wrong_goals(self):
        with self.assertRaises(RuntimeError):
            checker.validate_expected_rejection(self.negative(), 'vc_unrelated', {'vc_example'})
        value = self.negative()
        value['proofs']['Coma']['vc_unrelated'] = None
        with self.assertRaises(RuntimeError):
            checker.validate_expected_rejection(value, 'vc_example', {'vc_example'})

    def test_negative_rejects_wrong_open_count(self):
        for open_count in (0, 2):
            with self.subTest(open_count=open_count), self.assertRaises(RuntimeError):
                value = self.negative()
                value['proofs']['Coma']['vc_example']['children'] = [leaf()] + [None] * open_count
                checker.validate_expected_rejection(value, 'vc_example', {'vc_example'})

    def test_negative_rejects_no_proved_goals(self):
        value = self.negative()
        value['proofs']['Coma']['vc_example'] = None
        with self.assertRaises(RuntimeError):
            checker.validate_expected_rejection(value, 'vc_example', {'vc_example'})

    def inventory(self):
        return {name: {main, 'vc_callee_precondition'} for name, main in checker.EXPECTED.items()}

    def create_directory(self, path):
        for filename, main in checker.EXPECTED.items():
            target = path / filename
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(json.dumps(report(main)))

    def test_exact_complete_scope(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.create_directory(root)
            self.assertEqual(checker.validate_directory(root, self.inventory()),
                             {'files': len(checker.EXPECTED), 'goal_count': 2 * len(checker.EXPECTED),
                              'prover_leaves': 3 * len(checker.EXPECTED)})

    def test_missing_and_unexpected_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.create_directory(root)
            first = root / next(iter(checker.EXPECTED))
            saved = first.read_text()
            first.unlink()
            with self.assertRaises(RuntimeError):
                checker.validate_directory(root, self.inventory())
            first.write_text(saved)
            extra = root / 'unreviewed/proof.json'
            extra.parent.mkdir()
            extra.write_text(saved)
            with self.assertRaises(RuntimeError):
                checker.validate_directory(root, self.inventory())

    def test_missing_source_inventory_despite_complete_reports(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.create_directory(root)
            expected = self.inventory()
            expected.pop(next(iter(expected)))
            with self.assertRaisesRegex(RuntimeError, 'source goal inventories'):
                checker.validate_directory(root, expected)

    def test_missing_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(RuntimeError):
                checker.validate_directory(Path(directory) / 'absent', self.inventory())

    def test_symlink_report(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.create_directory(root)
            first = root / next(iter(checker.EXPECTED))
            target = root / 'saved.json'
            first.rename(target)
            first.symlink_to(target)
            with self.assertRaises(RuntimeError):
                checker.validate_directory(root, self.inventory())


class FreshGoalInventory(unittest.TestCase):
    PRINTED = """theory Coma
  (* imported condition; (* nested printer comment *) goal vc_fake : false *)
  goal vc_callee_precondition : true
  goal vc_example : forall x:int. match x with | _ -> true end
end
"""

    def test_imported_and_main_goal_identities_come_from_generated_theory(self):
        self.assertEqual(checker.theory_goals(self.PRINTED),
                         {'vc_example', 'vc_callee_precondition'})

    def test_bad_or_duplicate_generated_goal_format_is_rejected(self):
        for text in (self.PRINTED.replace('vc_example', 'unreviewed'),
                     self.PRINTED.replace('vc_example', 'vc_callee_precondition'),
                     self.PRINTED.replace('theory Coma', 'theory Other'),
                     self.PRINTED + 'theory Extra\nend\n',
                     self.PRINTED.replace('goal vc_example', 'lemma vc_example'),
                     self.PRINTED + '(* open'):
            with self.subTest(text=text), self.assertRaises(RuntimeError):
                checker.theory_goals(text)

    def fixture(self, root):
        proof = root / 'proof'
        imports = root / 'imports'
        proof.mkdir()
        imports.mkdir()
        source = proof / 'example.coma'
        source.write_text('authored translation fixture; mocked Why3 parser below\n')
        dependency = imports / 'prelude.coma'
        dependency.write_text('authored import fixture\n')
        binary = root / 'why3'
        binary.write_text('synthetic executable identity\n')
        config = root / 'why3.conf'
        config.write_text('synthetic configuration\n')
        return proof, imports, source, dependency, binary, config

    def enumerate(self, root, fixture):
        proof, imports, _, _, binary, config = fixture

        def print_theory(args, **kwargs):
            self.assertIn('--print-theory', args)
            self.assertIn('--config=' + str(config), args)
            self.assertNotIn('-P', args)
            self.assertNotIn('-a', args)
            kwargs['stdout'].write(self.PRINTED)
            return subprocess.CompletedProcess(args, 0)

        with patch.object(checker.subprocess, 'run', side_effect=print_theory):
            return checker.goal_inventory(proof, {'example/proof.json': 'vc_example'}, binary,
                translation_root=proof,
                load_paths=[imports], config=config, cwd=root, env={}, output_dir=root / 'printed')

    def test_enumeration_precedes_reports_and_required_import_cannot_disappear(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = self.fixture(root)
            inventory = self.enumerate(root, fixture)
            self.assertEqual(inventory.goals, {'example/proof.json': {'vc_example', 'vc_callee_precondition'}})
            self.assertFalse(any(fixture[0].rglob('proof.json')))
            value = report()
            checker.validate_report(value, 'vc_example', inventory.goals['example/proof.json'])
            del value['proofs']['Coma']['vc_callee_precondition']
            with self.assertRaises(RuntimeError):
                checker.validate_report(value, 'vc_example', inventory.goals['example/proof.json'])

    def test_changed_missing_or_added_translation_import_or_tool_is_rejected(self):
        for index in (2, 3, 4, 5):
            for mutation in ('change', 'remove'):
                with self.subTest(index=index, mutation=mutation), tempfile.TemporaryDirectory() as directory:
                    root = Path(directory)
                    fixture = self.fixture(root)
                    inventory = self.enumerate(root, fixture)
                    path = fixture[index]
                    if mutation == 'change': path.write_text('changed\n')
                    else: path.unlink()
                    with self.assertRaises(RuntimeError): inventory.verify()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fixture = self.fixture(root)
            inventory = self.enumerate(root, fixture)
            (fixture[0] / 'new.coma').write_text('new source obligation\n')
            with self.assertRaises(RuntimeError): inventory.verify()

    def test_existing_report_or_missing_source_cannot_seed_inventory(self):
        for mutation in ('report', 'missing', 'new-goal-file'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                fixture = self.fixture(root)
                if mutation == 'report': (fixture[0] / 'proof.json').write_text('{}')
                elif mutation == 'missing': fixture[2].unlink()
                else: (fixture[0] / 'extra.coma').write_text('another translated obligation')
                with self.assertRaises(RuntimeError): self.enumerate(root, fixture)


class WholeCrateGoalInventory(unittest.TestCase):
    """Exercise inventory admission with a synthetic task printer, never a solver."""
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=creusot.TEMP)
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.crate = self.root / 'crate'
        self.proof = self.crate / 'proof'
        self.proof.mkdir(parents=True)
        self.source = self.proof / 'example.coma'
        self.source.write_text('goal vc_example: true\ngoal vc_imported: true\n')
        self.original = self.crate / 'original.coma'
        self.original.write_text('goal vc_original: true\ngoal refines: true\n')
        self.original_goals = {'original.coma': frozenset(('vc_original', 'refines'))}
        tool = self.root / 'synthetic-tool'
        (tool / 'bin').mkdir(parents=True)
        printer = tool / 'bin/why3'
        printer.write_text('#!' + sys.executable + '\n'
            'from pathlib import Path\nimport sys\n'
            'assert sys.argv[1:3] == ["prove", "--print-theory"]\n'
            'assert any(arg.startswith("--config=") for arg in sys.argv)\n'
            'print("theory Coma\\n" + Path(sys.argv[-1]).read_text() + "end\\n")\n')
        printer.chmod(0o700)
        (tool / 'share/why3find/packages/creusot').mkdir(parents=True)
        (tool / 'share/why3find/packages/creusot/prelude.coma').write_text('synthetic import identity\n')
        (tool / 'creusot_why3.conf').write_text('synthetic printer configuration\n')
        self.enterContext(patch.object(creusot, 'TOOL', tool))

    def enumerate(self):
        return checker.goal_inventory(self.proof, {'example/proof.json': 'vc_example'},
            creusot.TOOL / 'bin/why3', translation_root=self.crate,
            original_source_goals=self.original_goals,
            load_paths=[creusot.TOOL / 'share/why3find/packages/creusot'],
            config=creusot.TOOL / 'creusot_why3.conf', cwd=self.root, env=creusot.environment(self.root),
            output_dir=self.root / 'printed')

    def test_all_goals_are_printed_and_original_goals_are_explicitly_unproved(self):
        inventory = self.enumerate()
        self.assertEqual(inventory.goals, {'example/proof.json': frozenset(('vc_example', 'vc_imported'))})
        self.assertEqual(inventory.original_source_goals, self.original_goals)
        self.assertFalse(any(self.crate.rglob('proof.json')))
        value = {'profile': [], 'proofs': {'Coma': {'vc_example': leaf(), 'vc_imported': leaf()}}}
        checker.validate_report(value, 'vc_example', inventory.goals['example/proof.json'])
        del value['proofs']['Coma']['vc_imported']
        with self.assertRaisesRegex(RuntimeError, 'Missing or unexpected verification goals'):
            checker.validate_report(value, 'vc_example', inventory.goals['example/proof.json'])

    def test_missing_or_changed_original_goals_and_extra_outside_files_fail(self):
        for mutation in ('missing-file', 'missing-goal', 'extra-goal', 'extra-file', 'extra-goalless-file'):
            with self.subTest(mutation=mutation):
                self.original.write_text('goal vc_original: true\ngoal refines: true\n')
                if mutation == 'missing-file': self.original.unlink()
                elif mutation == 'missing-goal': self.original.write_text('goal vc_original: true\n')
                elif mutation == 'extra-goal': self.original.write_text('goal vc_original: true\ngoal refines: true\ngoal vc_hidden: true\n')
                else: (self.crate / 'extra.coma').write_text('goal vc_hidden: true\n' if mutation == 'extra-file' else '')
                try:
                    with self.assertRaisesRegex(RuntimeError, 'original-source Coma files|goal classification'):
                        self.enumerate()
                finally:
                    __import__('shutil').rmtree(self.root / 'printed')
                    (self.crate / 'extra.coma').unlink(missing_ok=True)

    def test_outside_translation_changes_are_bound_after_enumeration(self):
        inventory = self.enumerate()
        self.original.write_text('goal vc_original: false\ngoal refines: true\n')
        with self.assertRaisesRegex(RuntimeError, 'changed after goal enumeration'):
            inventory.verify()

    def test_unclassified_outside_goals_cannot_be_ignored(self):
        self.original_goals = {}
        with self.assertRaisesRegex(RuntimeError, 'Unregistered original-source'):
            self.enumerate()


class OriginalDerivedHelpers(unittest.TestCase):
    def test_unchecked_local_and_container_helpers_are_rejected(self):
        for helper in ('eq_Run', 'ne_ref_Run', 'eq_Option_Run', 'eq_Result_unit_PoolError',
                       'clone_Config', 'fmt_Owner', 'assert_fields_are_eq_PoolError',
                       'cloned_Option_ref_Run', 'cloned_Result_ref_Run_PoolError', 'from_elem_Run',
                       'unreviewed_Config', 'dyn_FnOnce_of_Run', 'clone_VecBounds',
                       'cloned_Option_ref_VecBounds', 'unreviewed_VecBounds'):
            with self.subTest(helper=helper), self.assertRaisesRegex(RuntimeError, 'Unchecked original-derived'):
                checker.audit_checked_coma('let ' + helper + ' = any')

    def test_dynamic_trait_constructors_are_rejected_including_logical_declarations(self):
        for helper in ('dyn_Debug_of_ref_Option_Run', 'dyn_PartialEq_of_ref_Owner',
                       'dyn_Eq_of_ref_Run', 'dyn_Clone_of_ref_Config', 'dyn_Clone_of_ref_VecBounds'):
            for declaration in ('let', 'function'):
                with self.subTest(helper=helper, declaration=declaration), self.assertRaisesRegex(
                        RuntimeError, 'Unchecked original-derived'):
                    checker.audit_checked_coma(declaration + ' ' + helper + ' = any')

    def test_only_the_exact_twelve_reviewed_structural_program_names_are_admitted(self):
        reviewed = (
            'branch_Result_Pool_BorrowedBacking_PoolError', 'branch_Result_Run_PoolError',
            'branch_Result_bool_PoolError', 'branch_Result_unit_PoolError',
            'branch_Result_usize_PoolError', 'from_PoolError', 'from_residual_Option_Run',
            'from_residual_Result_Run_PoolError', 'from_residual_Result_unit_PoolError',
            'is_some_Run', 'ok_or_Run', 'unwrap_or_Run',
        )
        self.assertEqual(checker.OWNED_PROGRAM_HELPERS, frozenset(reviewed))
        for helper in reviewed:
            checker.audit_checked_coma('let ' + helper + ' = any')
            for suffix in ('_unreviewed', "'0", "'"):
                with self.subTest(helper=helper, suffix=suffix), self.assertRaisesRegex(
                        RuntimeError, 'Unchecked original-derived'):
                    checker.audit_checked_coma('let ' + helper + suffix + ' = any')

    def test_existing_qualified_wrapper_names_remain_distinct(self):
        checker.audit_checked_coma('let owner_eq = any\nlet owner_ne = any\nlet run_eq = any\n'
                                   'let run_ne = any\nlet option_run_eq = any\nlet option_run_ne = any\n'
                                   'let cloned_Option_ref_u64 = any\nlet from_elem_u64 = any\n'
                                   'function dyn_Debug_of_ref_u64 = any\nlet dyn_FnOnce_of_u64 = any\n'
                                   'function deep_model_Run = any\nfunction deep_model_Config = any\n'
                                   'function deep_model_VecBounds = any\n')
        self.assertEqual(len(creusot.ORIGINAL_SOURCE_GOALS), 20)
        self.assertEqual(sum(map(len, creusot.ORIGINAL_SOURCE_GOALS.values())), 25)



class ExplicitRefinementReports(unittest.TestCase):
    def value(self):
        return {'profile': [], 'proofs': {'Coma': {'refines': leaf(), 'vc_imported': leaf()}}}

    def test_direct_default_still_refuses_refines_even_as_requested_main(self):
        with self.assertRaisesRegex(RuntimeError, 'Unexpected verification goal'):
            checker.validate_report(self.value(), 'refines', {'refines', 'vc_imported'})

    def test_refinement_flag_cannot_admit_a_different_main(self):
        with self.assertRaisesRegex(RuntimeError, 'exact declared main'):
            checker.validate_report(self.value(), 'vc_imported', {'refines', 'vc_imported'}, allow_refines=True)

    def test_only_exact_named_directory_main_admits_refines(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name); file = root/'impl'/'insert__refines'/'proof.json';file.parent.mkdir(parents=True)
            file.write_text(json.dumps(self.value()))
            path = 'impl/insert__refines/proof.json'
            self.assertEqual(checker.validate_directory(root, {path: {'refines','vc_imported'}}, {path:'refines'}),
                             {'files':1,'goal_count':2,'prover_leaves':2})
            for expected in ({path:'vc_imported'}, {'wrong/proof.json':'refines'}):
                with self.assertRaises(RuntimeError):checker.validate_directory(root,{path:{'refines','vc_imported'}},expected)

    def test_refinement_missing_replaced_or_open_imports_are_refused(self):
        for mutation in ('missing','replaced','open','unknown'):
            with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):
                value=self.value();goals=value['proofs']['Coma']
                if mutation=='missing':del goals['vc_imported']
                elif mutation=='replaced':goals['vc_other']=goals.pop('vc_imported')
                elif mutation=='open':goals['vc_imported']=None
                else:goals['not_refines']=leaf()
                checker.validate_report(value,'refines',{'refines','vc_imported'},allow_refines=True)


class ExplicitRefinementInventory(WholeCrateGoalInventory):
    def enumerate_refinement(self,expected):
        return checker.goal_inventory(self.proof,expected,creusot.TOOL/'bin/why3',translation_root=self.crate,
            original_source_goals=self.original_goals,load_paths=[creusot.TOOL/'share/why3find/packages/creusot'],
            config=creusot.TOOL/'creusot_why3.conf',cwd=self.root,env=creusot.environment(self.root),output_dir=self.root/'printed')

    def test_checked_refines_requires_exact_registered_path_and_main(self):
        self.source.write_text('goal refines: true\ngoal vc_imported: true\n')
        inventory=self.enumerate_refinement({'example/proof.json':'refines'})
        self.assertEqual(inventory.goals,{'example/proof.json':frozenset(('refines','vc_imported'))})
        self.assertEqual(inventory.original_source_goals,self.original_goals)

    def test_refines_on_unregistered_or_ordinary_checked_path_is_rejected(self):
        self.source.write_text('goal refines: true\ngoal vc_imported: true\n')
        for expected in ({'example/proof.json':'vc_imported'},{'wrong/proof.json':'refines'}):
            with self.subTest(expected=expected):
                try:
                    with self.assertRaisesRegex(RuntimeError,'Unrecognized generated goal identity'):
                        self.enumerate_refinement(expected)
                finally:
                    __import__('shutil').rmtree(self.root/'printed',ignore_errors=True)


if __name__ == '__main__':
    unittest.main()
