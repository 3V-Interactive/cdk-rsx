"""Check the Hylix induction runner and its boundaries without executing provers."""
from pathlib import Path
import unittest
from unittest.mock import patch

import hylix_induction as induction
import kani
from rust_source import complete_item


class HylixInductionTests(unittest.TestCase):
    def test_inventory_and_audit_do_not_invoke_z3_or_kani(self):
        with patch.object(induction.owner, 'solver_identity', side_effect=AssertionError), \
                patch.object(induction.source_kani, 'run', side_effect=AssertionError):
            inventory = set(induction.inputs())
            self.assertTrue(set(induction.laws.inputs()) <= inventory)
            self.assertTrue(set(induction.MODEL) <= inventory)
            self.assertIn(induction.PROOFS / 'cases.rs', inventory)
            induction.audit_source()

    def test_positive_stage_keeps_serializer_search_edit_and_transfer(self):
        code = induction.stage('proof')['main.rs'].decode()
        self.assertIn(induction.laws.selection(), code)
        tree = induction.laws.MAP.read_text()
        for signature in ('struct Node<K, V>', 'impl<K, V> Node<K, V>', 'fn encoded_size(', 'fn write_node('):
            self.assertEqual(code.count(complete_item(tree, signature)), 1)
        leaf = (induction.laws.PROOFS / 'leaf.rs').read_text()
        self.assertEqual(code.count(complete_item(leaf, 'fn partial(')), 1)
        self.assertEqual(len({induction.stage(s)['main.rs'] for s in induction.SUITES}), 5)

    def test_parent_selection_projection_and_oracle_are_pinned(self):
        read = Path.read_bytes
        for path in (*induction.SOURCE, induction.PROOFS / 'cases.rs'):
            with self.subTest(path=path), patch.object(
                    Path, 'read_bytes', lambda p: read(p) + (b'\n' if p == path else b'')):
                with self.assertRaisesRegex(RuntimeError, 'projection changed|proof drift'):
                    induction.audit_source()

    def test_all_steps_and_controls_use_the_complete_obligations(self):
        manifest = induction.audit_source()
        positive = kani.kani_obligations.required(
            'hylix-induction-proof', induction.SUITES['proof'], manifest=manifest)
        self.assertEqual({name: (len(rows), sum(o.category == 'cover' for o in rows))
                          for name, rows in positive.items()},
                         {'base': (3, 1), 'observe': (5, 2), 'replace': (6, 3), 'transfer': (8, 4)})
        for name, rows in positive.items():
            for omitted in rows:
                with self.subTest(harness=name, omit=omitted.line), self.assertRaisesRegex(
                        RuntimeError, 'required ' + omitted.category):
                    kani.kani_obligations.validate([o.check() for o in rows if o != omitted], rows, name)
        for suite, label in induction.NEGATIVE.items():
            harnesses = induction.SUITES[suite]
            name, = harnesses
            rows = kani.kani_obligations.required(f'hylix-induction-{suite}', harnesses,
                                                  manifest=manifest)[name]
            self.assertEqual(rows, positive[name])
            control, = (o for o in rows if o.description == (f'"{label}"',))
            bad = control.check('Failure')
            bad['location']['line'] = '1'
            with self.subTest(suite=suite), self.assertRaisesRegex(RuntimeError, 'required assertion'):
                kani.kani_obligations.validate(
                    [bad if o == control else o.check() for o in rows], rows, name, negative=True)

    def test_projection_is_bound_to_both_laws_and_witnesses(self):
        source = induction.projection_bytes()
        for path in induction.MODEL:
            self.assertIn(path.read_bytes(), source)
        self.assertEqual(source.count(b'(check-sat)'), 5)
        good = 'unsat\nunsat\nsat\nsat\nsat\n'
        induction.validate_projection(0, good, '')
        for outcome in ((1, good, ''), (0, good, 'warning'), (0, good + 'sat\n', ''),
                        (0, good[:-4], ''), (0, good.replace('unsat', 'unknown'), ''),
                        (0, good.replace('unsat', 'sat', 1), '')):
            with self.subTest(outcome=outcome), self.assertRaisesRegex(RuntimeError, 'projection result'):
                induction.validate_projection(*outcome)

    def test_all_requires_projection_and_the_rust_checks_on_one_checkout(self):
        with patch.object(induction.run_receipt, 'checkout', side_effect=[{'factory': 1}, {'factory': 2}]), \
                patch.object(induction.sys, 'argv', ['hylix_induction.py', 'all']), \
                patch.object(induction, 'projection') as projection, \
                patch.object(induction.source_kani, 'run') as check:
            with self.assertRaisesRegex(RuntimeError, 'Checkout changed'):
                induction.main()
        projection.assert_called_once_with()
        self.assertEqual([call.args[1] for call in check.call_args_list], list(induction.SUITES))
