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
        self.assertNotIn(str(wasm.SKIP_AMOUNT), {row['amount'] for row in self.steps})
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

    def test_caller_body_identity_and_branch_table_labels(self):
        body = b'origin-body'
        info = dict(kind='rust', function_index=7, body_sha256=wasm.digest(body),
                    raw_body_start=0, raw_body_end=len(body),
                    installed_body_start=0, installed_body_end=len(body))
        wat = '  (func (;7;) (type 1)\n    br_table 1 (;@1;) 0 (;@2;) 2 (;@0;))'
        images = dict(raw=body, installed=body)
        self.assertEqual(wasm.checked_body(images, info, wat)[1], ['br_table 1 0 2'])
        for label in images:
            with self.subTest(label=label), self.assertRaisesRegex(ValueError, 'Changed function'):
                wasm.checked_body({**images, label: b'other-body!'}, info, wat)
        with self.assertRaisesRegex(ValueError, 'index'):
            wasm.checked_body(images, info, wat.replace('(;7;)', '(;8;)'))

    def test_caller_requires_the_accepted_edge_and_a_reachable_success(self):
        code = ['block', 'call 1', 'local.get 0', 'br_if 0', 'unreachable', 'end', 'call 2']
        wasm.ordered_paths(code, 0, len(code), [(1, None), (3, 'taken'), (6, None)])
        with self.assertRaisesRegex(ValueError, 'Out-of-order'):
            wasm.ordered_paths(code, 0, len(code), [(1, None), (3, 'fallthrough'), (6, None)])
        with self.assertRaisesRegex(ValueError, 'Unreachable success'):
            wasm.ordered_paths(code + ['unreachable'], 0, len(code) + 1, [(1, None)])
        for op in ('loop', 'if', 'return', 'call_indirect', 'memory.copy'):
            with self.subTest(op=op), self.assertRaisesRegex(ValueError, 'Unsupported caller'):
                wasm.ordered_paths([op], 0, 1, [])

    def test_every_caller_branch_must_install_credit(self):
        # A check of static call/store counts would accept both bypasses.
        for branch in ('br_if 1', 'br_table 0 1 0'):
            code = ['call 1', 'call 2', 'block', 'block', 'local.get 1', branch, 'end',
                    'local.get 2', 'local.get 3', 'i64.store offset=8', 'end']
            steps = [(0, None), (1, None), (9, None)]
            with self.subTest(branch=branch), self.assertRaises(wasm.IncompleteInstall) as error:
                wasm.ordered_paths(code, 0, len(code), steps)
            self.assertEqual(error.exception.step, 2)
            code[5] = branch.replace('1', '0')
            wasm.ordered_paths(code, 0, len(code), steps)

    def test_a_balance_write_cannot_pass_as_a_counter_update(self):
        for ptr in ('i32', 'i64'):
            owner, borrow, shared = 'local.get 2', 'local.get 3', 'local.get 4'
            plus = [f'{ptr}.const 1', f'{ptr}.add', f'{ptr}.store']
            drop = [shared, shared, f'{ptr}.load', f'{ptr}.const -1', f'{ptr}.add', f'{ptr}.store']
            prefix = [owner, borrow, *plus, *(drop * 3), owner, f'{ptr}.const -1', f'{ptr}.store']
            release = [owner, owner, f'{ptr}.load', *plus]
            wasm.check_counter_stores(prefix + release, ptr, [(owner, borrow, shared)])
            # Keep the store count unchanged, but compute owner + 8 explicitly.
            extra = [owner, f'{ptr}.const 8', f'{ptr}.add', owner, f'{ptr}.load offset=8', *plus]
            with self.assertRaisesRegex(ValueError, 'Unexpected counter store'):
                wasm.check_counter_stores(prefix + extra, ptr, [(owner, borrow, shared)])
            with self.assertRaisesRegex(ValueError, 'Missing counter store'):
                wasm.check_counter_stores(prefix, ptr, [(owner, borrow, shared)])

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
