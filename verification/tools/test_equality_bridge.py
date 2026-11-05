#!/usr/bin/env python3
"""Fail-closed cross-verifier inputs, reviewed derive forms and contract leaves."""
from pathlib import Path
import unittest
from unittest.mock import patch

import equality_bridge as bridge


class EqualityBridgeTests(unittest.TestCase):
    def setUp(self):
        self.consumer = Path('/unused/consumer')
        self.ticket = {'consumer': str(self.consumer), 'target': bridge.TARGET,
                       'sources': {}, 'producers': {}, 'compilers': {}, 'toolIdentity': {'fixture': True}}
        admitted = patch.object(bridge.kani.kani_install, 'verify')
        self.tool_admission = admitted.start()
        self.addCleanup(admitted.stop)

    def test_missing_tool_identity_blocks_consumer(self):
        del self.ticket['toolIdentity']
        self.reject(self.ticket, 'missing producer qualification')
        self.tool_admission.assert_not_called()

    def test_tool_content_rejection_blocks_consumer(self):
        self.tool_admission.side_effect = RuntimeError('changed tool content')
        self.reject(self.ticket, 'changed tool content')

    def reject(self, ticket, message):
        with self.assertRaisesRegex(RuntimeError, message):
            bridge.verify(ticket, self.consumer, [])

    def test_missing_qualification_blocks_consumer(self):
        self.reject(None, 'missing producer qualification')

    def test_missing_actual_producer_blocks_consumer(self):
        self.reject(self.ticket, 'missing actual equality producer')

    def test_changed_target_blocks_consumer(self):
        self.ticket['target'] = 'wasm32-unknown-unknown'
        self.reject(self.ticket, 'target mismatch')

    def test_other_consumer_cannot_reuse_ticket(self):
        self.ticket['consumer'] = '/unused/older-consumer'
        self.reject(self.ticket, 'different consumer run')

    def test_changed_source_blocks_consumer(self):
        with patch.object(bridge, 'snapshot', return_value={'page_pool.rs': 'new'}):
            self.reject(self.ticket, 'inputs changed')

    def test_one_producer_is_insufficient(self):
        self.ticket['producers']['equality'] = {}
        self.reject(self.ticket, 'missing actual equality producer')

    def test_option_comparison_requires_its_own_producer(self):
        self.ticket['producers'] = {'equality': {}, 'equality-negative': {}}
        self.reject(self.ticket, 'missing actual equality producer')

    def test_current_source_and_exact_four_wrappers_are_audited(self):
        bridge.audit_source()

    def test_extra_trusted_leaf_is_rejected(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        with self.assertRaisesRegex(RuntimeError, 'trusted-leaf count'):
            bridge.audit_wrappers(source + '\n#[trusted] fn hidden() {}')

    def test_changed_wrapper_body_is_rejected(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        source = source.replace('::eq(left, right)', '::ne(left, right)', 1)
        with self.assertRaisesRegex(RuntimeError, 'qualified direct call'):
            bridge.audit_wrappers(source)

    def test_hidden_wrapper_precondition_is_rejected(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        source = source.replace('#[trusted]', '#[requires(false)]\n#[trusted]', 1)
        with self.assertRaisesRegex(RuntimeError, 'unreviewed wrapper attributes'):
            bridge.audit_wrappers(source)

    def test_false_mapping_is_rejected_before_import(self):
        source = (bridge.PROOF_DIR / 'equality.rs').read_text()
        source = source.replace('left.count == right.count', 'left.count != right.count')
        with self.assertRaisesRegex(RuntimeError, 'oracle differs'):
            bridge.audit_wrappers(source)

    def test_option_wrappers_are_audited_separately(self):
        source = (bridge.PROOF_DIR / 'option_equality.rs').read_text()
        bridge.audit_option_wrappers(source)
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Option wrapper'):
            bridge.audit_option_wrappers(source.replace('::ne(left, right)', '::eq(left, right)'))

    def test_false_option_mapping_is_rejected_before_import(self):
        source = (bridge.PROOF_DIR / 'option_equality.rs').read_text()
        with self.assertRaisesRegex(RuntimeError, 'Option oracle differs'):
            bridge.audit_option_wrappers(source.replace('(None, None) => true', '(None, None) => false'))

    def test_intrinsic_import_requires_each_fresh_producer(self):
        for missing in ('count-ones', 'count-ones-negative', 'ceil32', 'ceil32-negative'):
            self.ticket['producers'] = {name: {} for name in bridge.BRIDGE_SUITES if name != missing}
            self.reject(self.ticket, 'missing actual equality producer')

    def test_counting_wrappers_are_audited(self):
        source = (bridge.PROOF_DIR / 'counting.rs').read_text()
        bridge.audit_count_wrapper(source)
        for changed in (source.replace('word.count_ones()', '0u32', 1),
                        source.replace('rhs == 32usize', 'rhs == 1usize', 1),
                        source.replace('#[trusted]', '#[requires(false)]\n#[trusted]', 1)):
            with self.assertRaisesRegex(RuntimeError, 'unreviewed count_ones wrapper'):
                bridge.audit_count_wrapper(changed)

    def test_only_reviewed_owner_normalization_is_accepted(self):
        direct = '''impl ::core::cmp::PartialEq for Owner {
          #[inline] fn eq(&self, other: &Self) -> bool {
            ::core::intrinsics::discriminant_value(self) ==
            ::core::intrinsics::discriminant_value(other) } }'''
        lets = '''impl ::core::cmp::PartialEq for Owner {
          #[inline] fn eq(&self, other: &Owner) -> bool {
            let __self_discr = ::core::intrinsics::discriminant_value(self);
            let __arg1_discr = ::core::intrinsics::discriminant_value(other);
            __self_discr == __arg1_discr } }'''
        self.assertEqual(bridge.canonical_impl(direct, 'Owner'),
                         bridge.canonical_impl(lets, 'Owner'))
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Owner derive'):
            bridge.canonical_impl(lets.replace('__self_discr == __arg1_discr', 'true'), 'Owner')
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Owner derive'):
            bridge.canonical_impl(direct.replace('==', '!='), 'Owner')
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Owner derive'):
            bridge.canonical_impl(direct[:-1] + 'fn ne(&self, _: &Self) -> bool { false }}', 'Owner')

    def test_run_requires_both_fields(self):
        source = '''impl ::core::cmp::PartialEq for Run { #[inline]
          fn eq(&self, other: &Run) -> bool {
            self.start == other.start && self.count == other.count } }'''
        bridge.canonical_impl(source, 'Run')
        with self.assertRaisesRegex(RuntimeError, 'unreviewed Run derive'):
            bridge.canonical_impl(source.replace(' && self.count == other.count', ''), 'Run')


if __name__ == '__main__':
    unittest.main()
