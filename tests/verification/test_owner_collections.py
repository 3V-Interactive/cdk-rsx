"""Owner projection inventories and result admission. No compiler or solver runs."""
import itertools
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import owner_collections as owner
import sdk_contracts as sdk


class OwnerCollections(unittest.TestCase):
    def test_inventory_and_tamper_detection(self):
        spec = owner.audit_source()
        self.assertIn('cdk-rsx-collections', spec['packages'])
        inventory = set(owner.inputs())
        for package in ('cdk-rsx-collections', 'cdk-rsx-engine-nyxus', 'cdk-rsx-engine-hylix',
                        'cdk-rsx-platform', 'cdk-rsx-store', 'cdk-rsx-rechain'):
            self.assertIn(sdk.package_dir(package) / 'src/lib.rs', inventory)
        self.assertIn(sdk.package_dir('cdk-rsx-rechain') / 'src/reducer.rs', inventory)
        self.assertIn(sdk.package_dir('cdk-rsx-store') / 'src/reducer.rs', inventory)
        self.assertIn(sdk.package_dir('cdk-rsx-store') / 'src/binding/transition.rs', inventory)
        sha = owner.sha
        for name in owner.FILES:
            artifact = owner.PROOF / name
            self.assertIn(artifact, inventory)
            with self.subTest(name=name), patch.object(owner, 'sha', lambda p: '' if p == artifact else sha(p)):
                with self.assertRaisesRegex(ValueError, 'Unreviewed owner proof'):
                    owner.reviewed()

    def test_independent_laws_covers_and_controls(self):
        library, claims = owner.reviewed()
        self.assertNotIn('(assert ', library + claims)
        self.assertNotIn('(check-sat)', library + claims)
        with patch.object(owner, 'solve') as solve:
            owner.check_model({}, None, library, claims)
        primary, *controls = [call.args for call in solve.call_args_list]
        self.assertEqual(primary[3], library + claims)
        self.assertEqual(primary[4], [(f'(not {law})', 'unsat') for law in owner.LAWS]
                         + [(cover, 'sat') for cover in owner.COVERS])
        self.assertEqual((len(owner.LAWS), len(owner.COVERS), len(controls)), (30, 16, 25))
        self.assertIn('LedgerPlan', owner.LAWS)
        self.assertIn('CanKeepMembership', owner.COVERS)
        self.assertTrue({'FirstBase', 'FirstStep', 'FirstExists', 'FirstUnique', 'PricePriority'} <= set(owner.LAWS))
        self.assertIn('CanBidTie', owner.COVERS)
        for _, _, name, altered, queries in controls:
            law, old, new = owner.CONTROLS[name]
            self.assertIn(law, owner.LAWS)
            self.assertNotEqual(altered, primary[3])
            self.assertEqual(altered, primary[3].replace(old, new))
            self.assertEqual(queries, [(f'(not {law})', 'sat')])

    def test_solver_answer_order_exit_and_population(self):
        with tempfile.TemporaryDirectory() as temp:
            def check(text, code=0):
                result = subprocess.CompletedProcess([], code, stdout=text)
                with patch.object(owner.subprocess, 'run', return_value=result):
                    owner.solve(dict(path='z3'), Path(temp), 'example', '',
                                [('false', 'unsat'), ('true', 'sat')])

            check('unsat\nsat\n')
            for text in ('sat\nunsat\n', 'unsat\n', 'unsat\nunknown\n',
                         'unsat\nsat\nsat\n', '(error)\nunsat\nsat\n'):
                with self.subTest(text=text), self.assertRaisesRegex(ValueError, 'solver result'):
                    check(text)
            with self.assertRaisesRegex(ValueError, 'solver result'):
                check('unsat\nsat\n', 1)

    def test_solver_pin(self):
        with patch.object(owner.shutil, 'which', return_value='/z3'), \
                patch.object(owner.subprocess, 'check_output', return_value=owner.VERSION) as version, \
                patch.object(owner, 'sha', return_value='other-build') as digest:
            self.assertEqual(owner.solver_identity(False)['sha256'], 'other-build')
            with self.assertRaisesRegex(ValueError, 'binary'):
                owner.solver_identity(True)
            for candidate in owner.PRODUCER_Z3:
                digest.return_value = candidate
                self.assertEqual(owner.solver_identity(True)['sha256'], candidate)
            version.return_value = 'unreviewed'
            with self.assertRaisesRegex(ValueError, 'version'):
                owner.solver_identity(True)

    def test_observation_census_and_typed_inputs(self):
        # The parser checks shape only. The solver receives the actual outcome,
        # even if it is inconsistent with the action or changes on refusal.
        rows = [f'{k} {op} {allowed} {x} {b} refused {x} {b}'
                for k, op, allowed, x, b in itertools.product(owner.KEYS, range(9), owner.BOOL,
                                                               owner.SLOTS, owner.BOOL)]
        query = owner.observation_query('\n'.join(rows))
        self.assertEqual(query.count('(agrees '), 432)
        self.assertIn('(agrees 0 (OCEdit 1) false OCEmpty false OCRefused OCEmpty false)', query)
        changed = ['0 0 true empty true 0 1 false', *rows[1:]]
        self.assertIn('(OCOld (OCValue 0)) (OCValue 1) false)', owner.observation_query('\n'.join(changed)))
        for replacement in ('', rows[1], '0 9 true empty true refused empty true',
                            '0 0 true empty true refused -1 true', '0 0 true empty true bogus empty true',
                            '0 0 true empty true refused empty (check-sat)'):
            with self.subTest(line=replacement), self.assertRaises(ValueError):
                owner.observation_query('\n'.join([*rows[1:], replacement]))

    def test_no_stale_success_and_no_import(self):
        with tempfile.TemporaryDirectory() as tmp, \
                patch.object(owner, 'solver_identity', return_value={}), \
                patch.object(owner, 'check_model', return_value={}), \
                patch.object(owner, 'check_native') as native, patch('builtins.print'):
            output = Path(tmp) / 'result'
            owner.run('model', output)
            native.assert_not_called()
            report = json.loads((output / 'summary.json').read_text())
            self.assertFalse(report['importable'])
            self.assertNotIn('native', report)
            self.assertNotIn('sdk_contracts.py', report['tools'])
            with self.assertRaises(FileExistsError):
                owner.run('model', output)
            with patch.object(sdk, 'audit_source', side_effect=[{}, {'changed': True}]), \
                    self.assertRaisesRegex(ValueError, 'SDK inputs changed'):
                owner.run('check', Path(tmp) / 'drift')
            self.assertFalse((Path(tmp) / 'drift/summary.json').exists())

    def test_ledger_inventory_and_bystander_reach_the_solver(self):
        # Build a shape-only census. Results are deliberately inconsistent.
        # The solver must see each of them, including all three bystander slots.
        a, b, _ = owner.KEYS
        mutations = [
            f'Reversed true 1 1 empty {a} {b} 1 Sent 2 empty empty true false false',
            f'StaleIndex true 1 empty empty {a} {b} 1 Sent empty 1 empty true false false',
            f'RefusalWrite true 1 empty empty {a} {b} 0 Zero 1 empty 1 true false false',
        ]
        inputs = itertools.product(owner.BOOL, owner.SLOTS, owner.SLOTS, owner.SLOTS,
                                   owner.KEYS, owner.KEYS, owner.AMOUNTS)
        rows = [f'None {" ".join(key)} {status} empty 0 1 false false true'
                for key, status in zip(inputs, itertools.cycle(owner.STATUSES))]
        queries, stats = owner.ledger_queries('\n'.join(rows + mutations))
        self.assertEqual(stats['cases'], 4608)
        self.assertEqual([answer for term, answer in queries], ['unsat', 'sat', 'sat', 'sat'])
        self.assertIn('Sent OCEmpty (OCValue 0) (OCValue 1) false false true', queries[0][0])
        self.assertIn('Zero (OCValue 1) OCEmpty (OCValue 1) true false false', queries[3][0])
        for extra in ([], [mutations[0]], [mutations[2].replace('Zero', 'Sent')],
                      [mutations[2].replace('Zero 1 empty 1', 'Zero 1 empty 2')]):
            with self.assertRaises(ValueError):
                owner.ledger_queries('\n'.join(mutations[:2] + extra + rows))
        for first in ('', rows[1], rows[0].replace('Sent', 'invalid'),
                      rows[0].replace('Sent empty', 'Sent 18446744073709551616'),
                      rows[0].replace('0 1 false', '0 01 false'),
                      rows[0].replace('false true', 'false (check-sat)')):
            with self.subTest(first=first), self.assertRaises(ValueError):
                owner.ledger_queries('\n'.join([first, *rows[1:], *mutations]))

    def test_ordered_census_heads_sequences_and_mutations(self):
        windows = owner.ordered_windows('true')
        self.assertIn('(OCIncluded 0) (OCExcluded 0)', windows['r1.2'])
        self.assertNotIn('r2.2', windows)
        self.assertNotIn('r11.1', windows)
        self.assertEqual(windows['m7'], '(ocCrossing true 7)')
        rows = [f'{bid} {start} {end} {name} - - - -' for bid in owner.BOOL
                for start, end in owner.BOOKS for name in owner.ordered_windows(bid)]
        # A spurious head, duplicate member and reversed rows must reach Z3
        # unchanged, even though the seed for this book is empty.
        rows[0] = 'true 0 0 r0.0 0:1,- 2,- 4:0,3:1,- 2,2,-'
        controls = [line for _, line in owner.ordered_faults().values()]
        model, queries, stats = owner.ordered_queries('\n'.join(rows + controls))
        self.assertEqual((stats['books'], stats['ranges'], stats['popPairs']), (12, 1296, 12))
        self.assertEqual(stats['counterexamples'], ['Skip', 'Late', 'Limit', 'WrongPop'])
        self.assertEqual([answer for term, answer in queries], ['unsat', 'sat', 'sat', 'sat', 'sat'])
        self.assertIn('(ocScan b w', model)
        self.assertIn('(ocPop (ocPop b w r) s m)', model)
        self.assertIn('(Entry 0 1 End) (Entry 2 0 End) (Entry 4 0 (Entry 3 1 End)) '
                      '(Entry 2 0 (Entry 2 0 End))', queries[0][0])
        self.assertIn('(ocCrossing true 7) false', queries[3][0])
        self.assertIn('OCUnbounded OCUnbounded) true', queries[4][0])
        for extra in ([], [controls[1]], [controls[0].replace(':2,', ':3,')]):
            with self.assertRaises(ValueError):
                owner.ordered_queries('\n'.join(rows + controls[1:] + extra))
        for first in ('', rows[1], rows[0].replace('0:1', '00:1'), rows[0].replace('4:0', '4:-1'),
                      rows[0].replace('0:1', '0:18446744073709551616'), rows[0].replace('2,2,-', '(exit),-')):
            with self.subTest(line=first), self.assertRaises(ValueError):
                owner.ordered_queries('\n'.join([first, *rows[1:], *controls]))
