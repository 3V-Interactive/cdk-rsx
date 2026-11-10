"""Adversarial authored-premise and semantic-inventory controls; no verifier."""
from pathlib import Path
import hashlib
import json
import tempfile
import unittest
from unittest.mock import patch

import kani_obligations as inventory
import proof_admission as admission


class PremiseAdmission(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.proofs = self.root / 'verification/proofs'
        self.proofs.mkdir(parents=True)
        self.file = self.proofs / 'case.rs'

    def permit(self, text):
        self.file.write_text(text)
        return {'schema_version': 1, 'files': {'case.rs': [
            [*item, 'Explicit lower-law fixture; no runtime theorem is exported.']
            for item in admission.constructs(text)]}}

    def check(self, policy):
        admission.audit_file(self.file, policy=policy, proof_root=self.proofs)

    def test_added_or_domain_narrowed_assume_is_rejected_even_with_a_new_source_digest(self):
        text = 'fn proof() { kani /* namespace */ :: assume(x < 8); }'
        policy = self.permit(text)
        self.check(policy)
        for changed in (text.replace('x < 8', 'x == 0'), text.replace('}', 'kani::assume(false); }')):
            with self.subTest(changed=changed), self.assertRaisesRegex(RuntimeError, 'unchecked constructs changed'):
                self.file.write_text(changed)
                self.check(policy)

    def test_trusted_contract_includes_its_preconditions_and_body(self):
        text = '#[ensures(result == value)] #[trusted] fn lower(value: u64) -> u64 { value }'
        policy = self.permit(text)
        for changed in (text.replace('result == value', 'false'),
                        text.replace('{ value }', '{ 0 }'), text + '\n#[trusted] fn hidden() {}'):
            with self.subTest(changed=changed), self.assertRaisesRegex(RuntimeError, 'unchecked constructs changed'):
                self.file.write_text(changed)
                self.check(policy)

    def test_removed_and_duplicated_constructs_cannot_reuse_the_permit(self):
        text = 'fn proof() { kani::assume(x < 8); }'
        policy = self.permit(text)
        for changed in ('fn proof() {}', text.replace('kani::assume(x < 8);', 'kani::assume(x < 8); kani::assume(x < 8);')):
            with self.subTest(changed=changed), self.assertRaises(RuntimeError):
                self.file.write_text(changed)
                self.check(policy)

    def test_component_subroot_uses_the_same_canonical_policy_namespace(self):
        component = self.proofs / 'component'
        component.mkdir()
        target = component / 'case.rs'
        target.write_text('#[trusted] fn lower() {}')
        policy = {'schema_version': 1, 'files': {'component/case.rs': [
            [*item, 'Explicit component lower-law fixture; no runtime theorem.']
            for item in admission.constructs(target.read_text())]}}
        with patch.object(admission, 'PROOFS', self.proofs):
            admission.audit_file(target, policy=policy, proof_root=component)
            target.write_text('#[trusted] fn lower() { changed(); }')
            with self.assertRaisesRegex(RuntimeError, 'component/case.rs'):
                admission.audit_file(target, policy=policy, proof_root=component)

    def test_named_alias_requires_a_distinct_explicit_premise_import(self):
        policy = self.permit('fn proof() {}')
        self.file.write_text('use kani::{assume as hide}; fn proof() { hide(false); }')
        with self.assertRaisesRegex(RuntimeError, 'premise-import'):
            self.check(policy)

    def test_conditional_attributes_cannot_hide_trust_or_kani_contracts(self):
        policy = self.permit('fn lower() {}')
        for attribute, kind in (
                ('cfg_attr(feature="proof", trusted)', 'trusted'),
                ('cfg_attr(a, cfg_attr(b, kani::stub(original)))', 'kani-contract'),
                ('cfg_attr(a, creusot_std::extern_spec)', 'extern_spec'),
                ('verifier::external_body', 'verifier-external')):
            with self.subTest(attribute=attribute), self.assertRaisesRegex(RuntimeError, kind):
                self.file.write_text('#[' + attribute + '] fn lower() {}')
                self.check(policy)
        self.assertEqual(admission.constructs('#[cfg_attr(trusted, inline)] fn lower() {}'), ())

    def test_verus_admit_call_is_distinct_from_the_real_input_admission_function(self):
        self.assertEqual(admission.constructs('fn admit(value:u8)->u8 {value} fn caller(){admit(1);}'), ())
        policy = self.permit('fn lower() {}')
        self.file.write_text('verus! { proof fn lower() { admit(); } }')
        with self.assertRaisesRegex(RuntimeError, 'admit'):
            self.check(policy)

    def test_comments_and_literals_are_not_premises_and_reasons_are_required(self):
        text = 'fn proof() { let _ = "#[trusted] kani::assume(false)"; /* assume!(false) */ }'
        self.assertEqual(admission.constructs(text), ())
        policy = self.permit('#[trusted] fn lower() {}')
        policy['files']['case.rs'][0][3] = ''
        with self.assertRaisesRegex(RuntimeError, 'invalid precise permit'):
            self.check(policy)

    def test_receipt_source_declaration_must_capture_transitive_checker_inputs(self):
        policy = self.permit('fn proof() {}')
        destination = self.root / admission.POLICY.relative_to(admission.ROOT)
        destination.parent.mkdir(parents=True)
        destination.write_text('schema_version = 1\n')
        declaration = {'sources': {'verification/proofs/case.rs': hashlib.sha256(self.file.read_bytes()).hexdigest()}}
        with self.assertRaisesRegex(RuntimeError, 'input closure omits'):
            admission.audit_inputs(self.root, declaration)
        declaration['sources'].update({str(p.relative_to(admission.ROOT)): 'captured by caller'
                                      for p in admission.INPUTS})
        self.assertEqual(admission.audit_inputs(self.root, declaration), (self.file,))
        self.file.write_text('#[trusted] fn added() {}')
        with self.assertRaisesRegex(RuntimeError, 'unchecked constructs changed'):
            admission.audit_inputs(self.root, declaration)


class AuthoredInventory(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.file = self.root / 'case.rs'
        self.policy = self.root / 'policy.toml'
        self.policy.write_text('schema_version = 1\n')
        self.addCleanup(patch.stopall)
        patch.object(admission, 'POLICY', self.policy).start()
        patch.object(inventory, 'PROOFS', self.root).start()

    def manifest(self, source, selectors):
        self.file.write_text(source)
        return {'files': {'case.rs': hashlib.sha256(self.file.read_bytes()).hexdigest()},
                'suites': {'fixture': selectors}}

    def test_new_uncalled_helper_macro_requires_explicit_registration(self):
        data = self.manifest('fn a() { assert!(true); } fn forgotten() { assert!(false); }',
                             {'proofs::a': ['case.rs::a']})
        with self.assertRaisesRegex(RuntimeError, 'lack explicit helper registration'):
            inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)

    def test_authored_debug_assertion_cannot_silently_escape_the_macro_inventory(self):
        data = self.manifest('fn a() { assert!(true); debug_assert!(false); }',
                             {'proofs::a': ['case.rs::a']})
        with self.assertRaisesRegex(RuntimeError, 'debug assertions need explicit'):
            inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)

    def test_other_explicit_entrypoint_is_not_a_helper_but_cannot_leak_into_this_report(self):
        data = self.manifest('#[kani::proof] fn a() { assert!(true); } '
                             '#[kani::proof] fn negative() { assert!(false); }',
                             {'proofs::a': ['case.rs::a']})
        row = inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)['proofs::a']
        other = inventory.source_obligations(self.file, 'negative')[0]
        inventory.validate([row[0].check()], row, 'proofs::a')
        with self.assertRaisesRegex(RuntimeError, 'not registered for harness'):
            inventory.validate([row[0].check(), other.check('Unreachable')], row, 'proofs::a')

    def test_unrelated_harnesses_do_not_share_obligations_but_wrong_emitted_helper_rejects(self):
        data = self.manifest('fn a() { assert!(true); } fn b() { assert!(1 == 1); }',
                             {'proofs::a': ['case.rs::a'], 'proofs::b': ['case.rs::b']})
        rows = inventory.required('fixture', {'proofs::a', 'proofs::b'}, manifest=data, proof_root=self.root)
        self.assertEqual([len(row) for row in rows.values()], [1, 1])
        checks = [x.check() for x in rows['proofs::a']]
        inventory.validate(checks, rows['proofs::a'], 'proofs::a')
        with self.assertRaisesRegex(RuntimeError, 'not registered for harness'):
            inventory.validate(checks + [rows['proofs::b'][0].check('Unreachable')], rows['proofs::a'], 'proofs::a')

    def test_implicit_unreachable_checks_remain_valid_but_semantic_assertions_must_be_reachable(self):
        data = self.manifest('fn a() { assert!(true); }', {'proofs::a': ['case.rs::a']})
        row = inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)['proofs::a']
        check = row[0].check()
        implicit = {**check, 'description': 'unreachable bounds check', 'status': 'Unreachable'}
        inventory.validate([check, implicit], row, 'proofs::a')
        with self.assertRaisesRegex(RuntimeError, 'not reachable'):
            inventory.validate([row[0].check('Unreachable')], row, 'proofs::a')

    def test_explicit_fatal_no_return_marker_stays_in_the_inventory(self):
        data = self.manifest('fn a() { assert!(false, "unexpected return"); }',
                             {'proofs::a': ['case.rs::a']})
        row = inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)['proofs::a']
        reason = {row[0]: 'The separately validated designated fatal boundary cannot return.'}
        inventory.validate([row[0].check('Unreachable')], row, 'proofs::a', unreachable=reason)
        for status in ('Success', 'Failure', 'Unknown'):
            with self.subTest(status=status), self.assertRaisesRegex(RuntimeError, 'not reachable'):
                inventory.validate([row[0].check(status)], row, 'proofs::a', unreachable=reason)
        with self.assertRaisesRegex(RuntimeError, 'no-return obligation'):
            inventory.validate([row[0].check('Unreachable')], row, 'proofs::a', unreachable={row[0]: ''})

    def test_specialized_branch_needs_an_exact_harness_source_reason_and_unreachable_status(self):
        data = self.manifest('fn a() { assert!(true); if false { assert!(false, "specialized"); } }',
                             {'proofs::a': ['case.rs::a']})
        data['excluded'] = {'proofs::a': ['"specialized"']}
        with self.assertRaisesRegex(RuntimeError, 'precise authored reason'):
            inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)
        branch = inventory.source_obligations(self.file, 'a')[1]
        reason = ['proofs::a', 'a', inventory._descriptor(branch),
                  'This exact selected wrapper specializes the source branch to false.']
        self.policy.write_text('schema_version = 1\n[branch_unreachable]\n"case.rs" = [' + json.dumps(reason) + ']\n')
        rows = inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)['proofs::a']
        self.assertEqual(len(rows), 1)
        checks = [rows[0].check(), branch.check('Unreachable')]
        inventory.validate(checks, rows, 'proofs::a')
        for status in ('Success', 'Failure'):
            with self.subTest(status=status), self.assertRaisesRegex(RuntimeError, 'not registered'):
                inventory.validate([rows[0].check(), branch.check(status)], rows, 'proofs::a')
        with self.assertRaisesRegex(RuntimeError, 'not registered'):
            inventory.validate(checks, rows, 'proofs::different')
        data['excluded']['proofs::a'] = ['assertion failed: true']
        with self.assertRaisesRegex(RuntimeError, 'precise authored reason'):
            inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)

    def test_native_helper_disposition_never_authorizes_emitted_kani_checks(self):
        data = self.manifest('fn a() { assert!(true); } fn native() { assert!(1 == 1); }',
                             {'proofs::a': ['case.rs::a']})
        helper = inventory.source_obligations(self.file, 'native')[0]
        row = ['native-helper', 'native', inventory._descriptor(helper),
               'Shared native test helper; excluded from every bounded Kani claim.']
        self.policy.write_text('schema_version = 1\n[assertion_exclusions]\n"case.rs" = [' + json.dumps(row) + ']\n')
        rows = inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)['proofs::a']
        for status in ('Success', 'Unreachable'):
            with self.subTest(status=status), self.assertRaisesRegex(RuntimeError, 'not registered'):
                inventory.validate([rows[0].check(), helper.check(status)], rows, 'proofs::a')

    def test_const_exclusion_cannot_move_into_runtime_code(self):
        source = 'const _: () = { assert!(8 == 8); }; fn a() { assert!(true); }'
        data = self.manifest(source, {'proofs::a': ['case.rs::a']})
        const = inventory.source_obligations(self.file)[0]
        self.policy.write_text('schema_version = 1\n[assertion_exclusions]\n"case.rs" = [' +
                              json.dumps(['compile-time', '', inventory._descriptor(const),
                                          'Anonymous const checked by ordinary Rust evaluation.']) + ']\n')
        inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)
        changed = 'fn hidden() { assert!(8 == 8); } fn a() { assert!(true); }'
        data = self.manifest(changed, {'proofs::a': ['case.rs::a']})
        with self.assertRaisesRegex(RuntimeError, 'moved into runtime'):
            inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)

    def test_a_declared_native_population_cannot_supply_a_kani_harness(self):
        self.policy.write_text('schema_version = 1\n[non_kani]\n"case.rs" = "Native witness only; not a formal Kani population."\n')
        data = self.manifest('fn a() { assert!(true); }', {'proofs::a': ['case.rs::a']})
        with self.assertRaisesRegex(RuntimeError, 'cannot also supply'):
            inventory.required('fixture', {'proofs::a'}, manifest=data, proof_root=self.root)


if __name__ == '__main__':
    unittest.main()
