"""Complete native report populations cannot hide unrelated diagnostic failures."""
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

import native_provider_growth as growth
import provider_resource
import provider_zero
import test_native_provider_growth as growth_tests
import test_provider_resource as resource_tests
import test_provider_zero as zero_tests


CASES = ((growth, 'vc_sufficient_capacity_witness'),
         (provider_zero, 'vc_dirty_reuse_zero_witness'),
         (provider_resource, 'vc_one_page_witness'))


def fixture(module, root, negative):
    if module is growth:
        return growth_tests.NativeProviderGrowth().fixture(root, negative)
    if module is provider_zero:
        return zero_tests.NativeZero().fixture(root, negative)
    case = resource_tests.ProviderReports()
    inventory = case.fixture(root)
    if negative:
        def opened(goals):
            goals['vc_one_page_witness'] = {'tactic': 'split_vc', 'children': [
                {'prover': 'z3', 'time': 0.01}, None]}
        case.change(root, 'one_page_witness/proof.json', opened)
    return inventory


def negative_log(goal):
    return ('warning: ordinary unused import\nGoal Coma.' + goal + ': failed\n'
            'Error: 1 unproved file\nError: \'why3find prove\' failed\n')


class NativeDiagnosticGates(unittest.TestCase):
    def test_complete_positive_and_negative_reports_require_matching_diagnostics(self):
        bad = ('error[E999]: unrelated compiler error\n',
               "thread 'rustc' panicked at backend.rs:1\n", 'thread panicked at backend.rs:1\n',
               'LLVM ERROR: unrelated crash\n', 'FATAL: backend failure\n',
               'Segmentation fault (core dumped)\n',
               json.dumps({'level': 'error', 'message': 'JSON compiler error'}) + '\n',
               *[json.dumps({'reason': 'compiler-message', 'message': {'level': level,
                             'message': 'Cargo compiler error'}}) + '\n' for level in ('error', 'fatal', 'ice')])
        for module, goal in CASES:
            for control in (None, 'semantic'):
                with self.subTest(module=module.__name__, control=control), tempfile.TemporaryDirectory() as temporary:
                    root = Path(temporary)
                    inventory = fixture(module, root, bool(control))
                    code, log = (1, negative_log(goal)) if control else (0, 'warning: ordinary warning\n')
                    module.validate_reports(root, inventory, control, code, log)
                    for extra in bad:
                        with self.subTest(diagnostic=extra), self.assertRaises(RuntimeError):
                            module.validate_reports(root, inventory, control, code, log + extra)

    def test_semantic_control_needs_exact_main_and_root_errors(self):
        for module, goal in CASES:
            with self.subTest(module=module.__name__), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                inventory = fixture(module, root, True)
                log = negative_log(goal)
                changes = (log.replace(goal, 'vc_unrelated_goal'),
                           log + 'Goal Coma.vc_unrelated_goal: failed\n',
                           log.replace('1 unproved file', '2 unproved files'),
                           log.replace("Error: 'why3find prove' failed\n", ''),
                           log + 'Error: unexpected second tool failure\n')
                for changed in changes:
                    with self.assertRaises(RuntimeError):
                        module.validate_reports(root, inventory, 'semantic', 1, changed)
                for code in (0, 2, -11, True):
                    with self.assertRaises(RuntimeError):
                        module.validate_reports(root, inventory, 'semantic', code, log)

    def test_panic_words_in_ordinary_warnings_are_allowed(self):
        for module, goal in CASES:
            with self.subTest(module=module.__name__), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                inventory = fixture(module, root, True)
                log = 'Warning: panic/error words in ordinary diagnostics are permitted\n' + negative_log(goal)
                log += json.dumps({'reason': 'compiler-message', 'message': {'level': 'warning',
                    'message': 'panic/error words', 'children': [{'level': 'error'}]}}) + '\n'
                log += json.dumps({'reason': 'symbolic-property', 'message': {'level': 'error'}}) + '\n'
                module.validate_reports(root, inventory, 'semantic', 1, log)

    def test_default_dispatch_keeps_every_required_control(self):
        for module, expected in ((growth, [None, 'semantic', 'erasure']),
                                 (provider_zero, [None, 'semantic', 'erasure']),
                                 (provider_resource, [None, 'semantic', 'erasure', 'alias'])):
            for arguments in ([], ['all']):
                with self.subTest(module=module.__name__, arguments=arguments), tempfile.TemporaryDirectory() as temporary:
                    with patch.object(module.creusot, 'TEMP', Path(temporary)), \
                         patch.object(module, 'run') as run, \
                         patch.object(sys, 'argv', [module.__file__, *arguments]):
                        module.main()
                    self.assertEqual([call.args[0] for call in run.call_args_list], expected)


if __name__ == '__main__':
    unittest.main()
