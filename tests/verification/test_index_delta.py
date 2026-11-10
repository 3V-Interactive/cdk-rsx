from pathlib import Path
import tempfile, unittest
from unittest.mock import patch
import index_delta as subject


class IndexDeltaAdmission(unittest.TestCase):
    def test_complete_changed_and_decorated_apply_targets_restore_actual_source(self):
        change, changed, apply = subject.source_items()
        source = subject.PRODUCT.read_text()
        self.assertEqual(change,subject.complete_item(source,'#[derive(Clone, Copy)]\npub struct Change<K>'))
        self.assertEqual(changed,subject.complete_item(source,'impl<K: Copy + Eq> Change<K>'))
        self.assertTrue(apply.startswith('#[inline(always)]\nfn apply<K: Key, I: PrimaryKey>'))
        with tempfile.TemporaryDirectory() as name:
            out=Path(name);subject.stage(out)
            root=(out/'src/lib.rs').read_text()
            restored=root.replace('    #[trusted]\n','').replace('#[trusted]\n','')
            self.assertIn(changed,restored);self.assertIn(apply,restored)
            checked=(out/'src/proof.rs').read_text()
            self.assertIn(subject.complete_item(changed,'fn changed(').replace('fn changed(','fn changed_checked(',1),checked)
            expected=apply.replace('#[inline(always)]\n','').replace('fn apply<','fn apply_checked<',1).replace('delta.changed()','delta.changed_checked()')
            self.assertIn(expected,checked)

    def test_logical_counters_are_erased_and_their_actual_fixture_increments_are_checked(self):
        source=(subject.PROOFS/'fixture.rs').read_text()
        self.assertIn('pub additions: Ghost<Int>',source);self.assertIn('pub removals: Ghost<Int>',source)
        self.assertIn('ghost!(*self.additions += 1int);',source);self.assertIn('ghost!(*self.removals += 1int);',source)
        self.assertNotIn('#[trusted]',source)
        self.assertIn('BTreeSet::new()',source)
        self.assertIn('unchanged_key(&mut storage, 17, None)',source)

    def test_both_implementation_refinements_are_checked_not_original_exemptions(self):
        self.assertEqual({name for name,main in subject.EXPECTED.items() if main=='refines'},
            {'impl_OrderedStorage_for_Fixture/insert__refines/proof.json','impl_OrderedStorage_for_Fixture/remove__refines/proof.json'})
        self.assertEqual(set(subject.ORIGINAL),{'impl_Clone_for_Change_K/clone.coma','impl_Clone_for_Change_K/clone__refines.coma'})
        self.assertTrue(all('Fixture' not in name for name in subject.ORIGINAL))

    def test_unreviewed_storage_or_std_law_changes_are_rejected(self):
        for changed in subject.TRUST_PINS:
            with self.subTest(file=changed),tempfile.TemporaryDirectory() as name:
                folder=Path(name)
                for filename in subject.TRUST_PINS:(folder/filename).write_bytes((subject.PROOFS/filename).read_bytes())
                (folder/changed).write_text((folder/changed).read_text()+'\n#[trusted]\nfn extra() {}\n')
                with patch.object(subject,'PROOFS',folder),self.assertRaisesRegex(RuntimeError,'Unreviewed index storage/library laws'):
                    subject.audit_imports()

    def test_unproved_clone_or_unchecked_changed_helpers_cannot_enter_checked_client(self):
        for name in ('clone_Change_K','cloned_Option_ref_Change_u64','changed_K','changed_u64'):
            with self.subTest(name=name),self.assertRaisesRegex(RuntimeError,'Unchecked Change helper'):
                subject.audit_helpers('let '+name+' = any')
        with self.assertRaises(RuntimeError):subject.audit_helpers('function dyn_Clone_of_ref_Change_u64 = any')
        subject.audit_helpers('let changed_checked_K = any\nlet apply_checked_u64 = any')

    def test_ignored_helpers_are_rejected_in_every_checked_proof_input(self):
        for filename in ('fixture.rs', 'client.rs', 'changed.attrs', 'apply.attrs'):
            for attribute in ('#[ignore]', '#[creusot_std::prelude::ignore]'):
                with self.subTest(file=filename, attribute=attribute), tempfile.TemporaryDirectory() as name:
                    folder=Path(name)/'proofs';folder.mkdir()
                    for source in subject.PROOFS.iterdir():
                        if source.is_file():(folder/source.name).write_bytes(source.read_bytes())
                    file=folder/filename
                    file.write_text(file.read_text()+'\n'+attribute+'\nfn extra() {}\n')
                    out=Path(name)/'stage';out.mkdir()
                    with patch.object(subject,'PROOFS',folder),self.assertRaisesRegex(RuntimeError,'Unchecked index proof assumption'):
                        subject.stage(out)

    def test_each_erasure_control_mutates_only_its_selected_executable_body(self):
        with tempfile.TemporaryDirectory() as name:
            base=Path(name)
            for control in (None,'erasure','changed-erasure'):
                out=base/(control or 'positive');out.mkdir();subject.stage(out,control)
            ordinary=(base/'positive/src/proof.rs').read_text()
            apply=(base/'erasure/src/proof.rs').read_text()
            changed=(base/'changed-erasure/src/proof.rs').read_text()
            self.assertEqual(apply.replace('storage.remove(key, id); storage.remove(key, id);','storage.remove(key, id);'),ordinary)
            self.assertEqual(changed.replace('self.old == self.new','self.old != self.new'),ordinary)
            for control in ('erasure','changed-erasure'):
                self.assertEqual((base/control/'src/lib.rs').read_bytes(),(base/'positive/src/lib.rs').read_bytes())

    def test_semantic_controls_preserve_program_and_imported_laws(self):
        with tempfile.TemporaryDirectory() as name:
            base=Path(name)
            for control in (None,'semantic','remove-semantic','replace-semantic','zero-call'):
                out=base/(control or 'positive');out.mkdir();subject.stage(out,control)
                self.assertEqual((out/'src/storage.rs').read_bytes(),(subject.PROOFS/'storage.rs').read_bytes())
                self.assertEqual((out/'src/stdlib.rs').read_bytes(),(subject.PROOFS/'stdlib.rs').read_bytes())
            ordinary=(base/'positive/src/lib.rs').read_bytes()
            for control in ('semantic','remove-semantic','replace-semantic','zero-call'):
                self.assertEqual((base/control/'src/lib.rs').read_bytes(),ordinary)

    def test_key_model_injectivity_is_an_explicit_precondition(self):
        self.assertIn('requires(stdlib::injective::<K>())',(subject.PROOFS/'changed.attrs').read_text())
        self.assertIn('requires(stdlib::injective::<K>() && stdlib::injective::<I>())',(subject.PROOFS/'apply.attrs').read_text())
        self.assertIn('old: Some(11), new: Some(11)',(subject.PROOFS/'client.rs').read_text())


if __name__=='__main__':unittest.main()
