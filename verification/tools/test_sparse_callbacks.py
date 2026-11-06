"""Boundary tests for actual callback source, scope and unavailable metadata."""
from pathlib import Path
import hashlib
import tempfile
import unittest
from unittest.mock import patch

import sparse_callbacks as callbacks


class RootAdmission(unittest.TestCase):
    def test_exact_standard_leaves_leave_as_ptr_unconstrained(self):
        source = (callbacks.PROOFS / 'creusot/stdlib.rs').read_bytes()
        callbacks.audit_stdlib(source)
        start = source.index(b'impl<T, A: std::alloc::Allocator> Vec<T, A>')
        end = source.index(b'impl core::convert', start)
        self.assertNotIn(b'ensures', source[start:end])
        for changed in (source + b'\n#[trusted]\nfn extra() {}',
                        source.replace(b'#[check(ghost)]', b'#[ensures(false)]', 1)):
            with self.subTest(changed=changed), self.assertRaisesRegex(RuntimeError, 'standard-library'):
                callbacks.audit_stdlib(changed)

    def test_default_core_helper_guard_is_unchanged_and_strict(self):
        for source in ('let clone_VecBounds = any', 'let eq_Run = any',
                       'let committed_pages_VecBounds = any', 'dyn_Clone_VecBounds'):
            with self.subTest(source=source), self.assertRaisesRegex(RuntimeError, 'Unchecked original-derived'):
                callbacks.creusot_report.audit_checked_coma(source)

    def test_root_guard_also_denies_memory_error_derive_programs(self):
        for source in ('let clone_MemoryError = any', 'let eq_MemoryError = any',
                       'dyn_PartialEq_MemoryError'):
            with self.subTest(source=source), self.assertRaisesRegex(RuntimeError, 'MemoryError-derived'):
                callbacks.audit_root_coma(source)

    def test_root_inventory_declares_checked_and_unproved_context(self):
        self.assertEqual(len(callbacks.ROOT_EXPECTED), 11)
        originals = callbacks.root_originals()
        self.assertEqual(len(originals), 28)
        self.assertIn('memory/impl_Clone_for_VecBounds/clone.coma', originals)
        self.assertEqual(originals['memory/impl_Memory_for_VecMemory/with_retained_bytes__refines.coma'], {'refines'})
        self.assertIn('vc_clone_ref_str', originals['memory/error/impl_Clone_for_MemoryError/clone.coma'])
        self.assertIn('vc_elim_Corrupt', originals['memory/error/impl_Debug_for_MemoryError/fmt.coma'])

    def test_constructed_owner_targets_keep_the_actual_public_constructor_and_consumer(self):
        import provider_resource
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.root_stage(out)
            source = (out / 'src/memory.rs').read_text()
            recovered = callbacks.re.sub(r'(?m)^\s*#\[creusot_std::prelude::trusted\]\n', '', source)
            original = callbacks.native_callbacks.MEMORY.read_text()
            for signature in ('pub fn from_bytes(bytes:', 'pub fn into_bytes(self)'):
                self.assertIn(provider_resource.complete_item(original, signature), recovered)
            proof = (out / 'src/root.rs').read_text()
            self.assertIn('fn constructed_root_owner(value: u8, fail: bool)', proof)
            self.assertIn('let bytes = image.into_bytes_root();', proof)
            self.assertIn('current.write_root(7, 1,', proof)

    def test_original_metadata_method_keeps_complete_unconditional_precondition(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            callbacks.root_stage(out)
            callbacks.audit_root_target(out)
            file = out / 'src/memory/page_pool.rs'
            original = file.read_text()
            attribute = '#[creusot_std::prelude::requires(false)]'
            self.assertEqual(original.count(attribute), 1)
            changes = ('', '#[creusot_std::prelude::requires(true)]',
                       '#[cfg_attr(any(), creusot_std::prelude::requires(false))]',
                       attribute + '\n    #[cfg_attr(all(), allow(dead_code))]')
            for replacement in changes:
                with self.subTest(replacement=replacement):
                    file.write_text(original.replace(attribute, replacement))
                    with self.assertRaisesRegex(RuntimeError, 'unconditional false precondition'):
                        callbacks.audit_root_target(out)

    def test_changed_original_metadata_body_cannot_be_resealed_into_admission(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.root_stage(out)
            file = out / 'src/memory/page_pool.rs'
            original = file.read_text()
            anchor = 'self.read(HEADER_OFFSET) as usize'
            self.assertEqual(original.count(anchor), 1)
            file.write_text(original.replace(anchor, 'self.read(HEADER_OFFSET + 8) as usize'))
            self.assertNotEqual(hashlib.sha256(file.read_bytes()).hexdigest(), hashlib.sha256(original.encode()).hexdigest())
            with self.assertRaisesRegex(RuntimeError, 'unconditional false precondition'):
                callbacks.audit_root_target(out)

    def test_root_control_preserves_true_write_fact_and_guards_one_case(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.root_stage(out, 'semantic')
            proof = (out / 'src/root.rs').read_text()
            original = (callbacks.PROOFS / 'creusot/root.rs').read_text()
            self.assertIn('assert!(image.bytes[7] == value);', proof)
            self.assertIn('assert!(!fail || bytes[7] != value);', proof)
            self.assertEqual(proof.replace('\n    assert!(!fail || bytes[7] != value);', ''), original)

    def test_forced_nonroot_control_changes_only_the_admitted_request(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.root_stage(out, 'nonroot')
            proof = (out / 'src/root.rs').read_text()
            old, new = callbacks.ROOT_CONTROLS['nonroot']
            self.assertEqual(proof.replace(new, old), (callbacks.PROOFS / 'creusot/root.rs').read_text())
            self.assertIn('self.pages == 2usize', proof)
            callbacks.audit_root_target(out)

    def test_changed_checked_guard_body_is_not_an_accepted_source(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.root_stage(out)
            file = out / 'src/root.rs'
            file.write_text(file.read_text().replace('start.checked_add(len)', 'start.checked_add(0)'))
            with self.assertRaises(RuntimeError):
                callbacks.verify_root_stage(out)

    def test_erasure_diagnostic_names_the_checked_shadow_exactly(self):
        expected = 'error: failed #[erasure] check for ' + callbacks.ROOT_ERASURE_TARGET
        log = expected + '\nerror: could not compile `fixture` (lib) due to 1 previous error\nError: Compilation failed\n'
        callbacks.creusot.require_erasure_rejection(log, 1, callbacks.ROOT_ERASURE_TARGET)
        for changed in (log.replace(callbacks.ROOT_ERASURE_TARGET, 'memory::VecMemory::check_range'),
                        log + 'error: unrelated failure\n'):
            with self.subTest(changed=changed), self.assertRaises(RuntimeError):
                callbacks.creusot.require_erasure_rejection(changed, 1, callbacks.ROOT_ERASURE_TARGET)

    def test_equal_content_staged_file_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.root_stage(out)
            file = out / 'src/root.rs'; saved = out / 'saved.rs'
            file.rename(saved); file.symlink_to(saved)
            with self.assertRaises(RuntimeError):
                callbacks.verify_root_stage(out)

    def test_equal_content_staged_directory_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.root_stage(out)
            file = out / 'src/memory'; saved = out / 'saved-memory'
            file.rename(saved); file.symlink_to(saved, target_is_directory=True)
            with self.assertRaises(RuntimeError):
                callbacks.verify_root_stage(out)


class ActualKaniSource(unittest.TestCase):
    def test_complete_original_byte_adapter_is_staged_unchanged(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory); callbacks.stage(out, 'leaves')
            source = (out / 'memory.rs').read_bytes()
            self.assertTrue(source.startswith(callbacks.native_callbacks.MEMORY.read_bytes()))
            callbacks.verify_stage(out, 'leaves')
            changed = source.replace(b'f(&self.bytes[self.check_range(offset, len)?])', b'f(&self.bytes[0..len])')
            self.assertNotEqual(changed, source)
            (out / 'memory.rs').write_bytes(changed)
            with self.assertRaises(RuntimeError):
                callbacks.verify_stage(out, 'leaves')

    def test_reviewed_assertion_inventory_is_source_derived(self):
        import tomllib
        callbacks.register()
        manifest = tomllib.loads(callbacks.MANIFEST.read_text())
        for name in ('leaves', *callbacks.NEGATIVES):
            obligations = callbacks.kani.kani_obligations.required('sparse-callbacks-' + name,
                callbacks.SUITES[name][1], manifest=manifest)
            self.assertTrue(all(obligations.values()))

    def test_default_all_excludes_large_unqualified_experiments(self):
        with patch.object(callbacks.sys, 'argv', ['sparse_callbacks.py', 'all']), \
             patch.object(callbacks,'native_run') as native, patch.object(callbacks, 'root_run') as root, \
             patch.object(callbacks, 'run') as kani:
            callbacks.main()
        native.assert_called_once_with()
        self.assertEqual([call.args for call in root.call_args_list],
            [(None,), ('semantic',), ('success-semantic',), ('erasure',), ('nonroot',)])
        self.assertEqual([call.args for call in kani.call_args_list],
            [('leaves',), ('origin-negative',), ('error-negative',), ('invocation-negative',)])


class NativeArtifacts(unittest.TestCase):
    def test_execution_consumes_original_sealed_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            artifact = out / 'witness'; artifact.write_bytes(b'authored native identity fixture'); artifact.chmod(0o755)
            log = out / 'compile.log'; log.write_text('authored diagnostic fixture\n')
            sealed = {name: callbacks.kani.sha(out / name) for name in ('witness', 'compile.log')}
            callbacks.verify_native_artifacts(out, sealed)
            for file in (artifact, log):
                original = file.read_bytes(); file.write_bytes(original + b'changed')
                with self.assertRaisesRegex(RuntimeError, 'artifact changed'):
                    callbacks.verify_native_artifacts(out, sealed)
                file.write_bytes(original)
            artifact.chmod(0o644)
            with self.assertRaisesRegex(RuntimeError, 'not executable'):
                callbacks.verify_native_artifacts(out, sealed)

    def test_equal_content_native_artifact_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            artifact = out / 'witness'; artifact.write_bytes(b'authored native identity fixture'); artifact.chmod(0o755)
            sealed = {'witness': callbacks.kani.sha(artifact)}
            saved = out / 'saved'; artifact.rename(saved); artifact.symlink_to(saved)
            with self.assertRaisesRegex(RuntimeError, 'artifact changed'):
                callbacks.verify_native_artifacts(out, sealed)


if __name__ == '__main__':
    unittest.main()
