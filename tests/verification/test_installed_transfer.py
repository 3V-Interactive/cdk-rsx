"""Admission and observer controls for the installed proof fixture."""
import copy
import unittest
from unittest.mock import patch

import installed_transfer as probe
import transfer_wasm as wasm


class InstalledTransfer(unittest.TestCase):
    def setUp(self):
        self.steps = probe.expected(probe.vectors())

    def test_artifact_and_session_helpers_are_tracked(self):
        names = {path.relative_to(probe.ROOT).as_posix() for path in probe.inputs()}
        self.assertTrue({'verification/tools/tlc_result.py', 'verification/tools/transfer_wasm.py',
                         'tests/pocketic/verify-build.mjs', 'tests/pocketic/generated-artifact.mjs',
                         'tests/pocketic/session.mjs', 'tests/pocketic/strict-tick.mjs'} <= names)

    def test_native_entry_matches_symbolic_caller(self):
        parts = probe.native_stage()
        self.assertEqual(parts['accounts.rs'], probe.ACCOUNT.read_bytes())
        shared = (probe.typed.PROOFS / 'cases.rs').read_bytes().split(b'#[kani::proof]')[0]
        self.assertIn(shared, parts['main.rs'])
        with patch.object(probe.typed, 'staged_sources', return_value=parts):
            with self.assertRaisesRegex(ValueError, 'entry'):
                probe.native_stage()

    def test_vectors_have_success_and_all_controls(self):
        self.assertEqual(len(self.steps), 22)
        self.assertEqual({row['outcome'] for row in self.steps},
                         {'Success', 'Zero', 'Insufficient', 'Overflow', 'Trap'})
        self.assertEqual(sum(r['trap'] for r in self.steps), 4)
        for i, row in enumerate(self.steps):
            if row['trap']:
                self.assertEqual(row['before'], row['after'])
                self.assertNotEqual(row['applied'], row['after'])
                self.assertEqual(self.steps[i + 1]['after'], row['applied'])
        # 4 is more than the remaining 3 and would also overflow the credit owner.
        self.assertEqual(self.steps[9]['outcome'], 'Insufficient')
        self.assertEqual(self.steps[10]['outcome'], 'Overflow')
        self.assertEqual(self.steps[7]['after']['to'], str(probe.MAX))

    def test_neither_an_equal_sum_nor_a_trap_alone_qualifies(self):
        args = (self.steps, probe.TARGETS[0], 'wasm', 'pic')
        report = dict(schema=1, target=args[1], wasmSha256='wasm', pocketicSha256='pic',
                      observations=self.steps)
        probe.validate_report(report, *args)
        for mutate in [
            lambda r: r.update(target=probe.TARGETS[1]),
            lambda r: r.update(pocketicSha256='old'),
            lambda r: r.update(wasmSha256='old'),
            lambda r: r['observations'].pop(),
            lambda r: r['observations'][1].update(applied=self.steps[1]['before']),
            lambda r: r['observations'][1].update(after=self.steps[1]['applied']),
            lambda r: r['observations'][2]['after'].update({'from': '5', 'to': '7'}),
            lambda r: r['observations'][0].update(trap=0),
            lambda r: r['observations'][9].update(outcome='Overflow'),
            lambda r: r['observations'][2]['after'].update(toTag='0'),
        ]:
            modified = copy.deepcopy(report)
            mutate(modified)
            with self.assertRaisesRegex(ValueError, 'identity mismatch'):
                probe.validate_report(modified, *args)

    def test_refusals_cannot_be_used_as_rollback_witnesses(self):
        with self.assertRaisesRegex(ValueError, 'accepted change'):
            probe.expected({'cases': [dict(initial={'from': '0', 'to': '1'},
                                          steps=[dict(amount='1', trap=True)])]})

    def test_translator_rejects_unmodeled_effects(self):
        for bad in (['call 0'], ['i64.load'], ['local.get 0', 'i64.load'],
                    ['local.get 1', 'i32.const 0', 'i32.store8'],
                    ['block', 'br_if 0'], ['block', 'block'], ['return']):
            with self.subTest(bad=bad), self.assertRaises((ValueError, KeyError)):
                wasm.translate(['(local i64)', *bad])

    def test_taken_branch_keeps_pre_return_locals(self):
        # The fall-through overwrites the amount local with the owner's balance.
        prefix = ['(local i64)', 'block', 'local.get 2', 'i64.load', 'local.tee 3',
                  'i64.const 0', 'i64.ne', 'br_if 0', 'local.get 0', 'local.get 1',
                  'i64.load', 'local.tee 3', 'i64.store offset=8']
        tail = ['local.get 0', 'local.get 1', 'i64.load offset=8', 'i64.store offset=16',
                'local.get 0', 'local.get 3', 'i64.store offset=24',
                'local.get 0', 'i32.const 0', 'i32.store8']
        paths = wasm.translate(prefix + tail + ['return', 'end', 'local.get 0', 'local.get 1',
                                                'i64.load', 'i64.store offset=8'] + tail)
        self.assertEqual([fields[24] for _, fields in paths], ['balance', 'amount'])
        self.assertIn('(not ', paths[0][0])
        self.assertNotIn('(not ', paths[1][0])
