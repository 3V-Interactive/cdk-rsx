from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import minima_pages as subject


class MinimaPagesAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite='raw_transfer'):
        inventory = subject.manifest()
        rows = subject.kani.kani_obligations.required('minima-pages-' + suite,
                    subject.SUITES[suite][1], manifest=inventory)
        results = [{'harness_id': name, 'status': 'Success', 'checks': [item.check() for item in items]}
                   for name, items in rows.items()]
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                         'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': len(results),
                    'total_harnesses': len(results), 'successful': len(results), 'failed': 0},
                    'results': results}}, inventory

    def test_actual_root_and_owning_adapters_are_retained(self):
        source, _ = subject.selected_storage()
        original = subject.PRODUCT.read_text()
        for signature in ('impl Root {', 'impl Block {', 'impl Drop for Block {',
                          'impl<M: Memory> Shared<M>', 'impl<M: Memory> Storage for Arena<M>',
                          'impl Drop for Collection {', 'unsafe impl<M: Memory> Memory for HylixMemory<M>'):
            self.assertIn(subject.complete_item(original, signature), source)
        self.assertIn('Rc<RootInner, Nyxus>', source)
        self.assertIn('self.inner.authority.borrow_mut()', source)
        self.assertIn('self.memory.borrow_mut()', source)
        self.assertNotIn('fn selected_release', source)

    def test_canonical_reconstruction_rejects_resealed_disarm_change(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            files, _ = subject.stage(output, 'raw_transfer')
            subject.verify_stage(output, 'raw_transfer')
            path = output / 'storage.rs'
            old = 'Ok(core::mem::replace(&mut self.page, Page::EMPTY))'
            self.assertEqual(path.read_text().count(old), 2)
            path.write_text(path.read_text().replace(old, 'Ok(self.page)', 1))
            files['storage.rs'] = subject.kani.sha(path)
            subject.run_receipt.verify_staged(output, files)
            with self.assertRaisesRegex(RuntimeError, 'canonical source changed'):
                subject.verify_stage(output, 'raw_transfer')

    def test_same_byte_symlink_is_not_a_stage(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'raw_transfer')
            path = output / 'storage.rs'
            saved = output / 'saved.rs'
            path.rename(saved)
            path.symlink_to(saved)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'raw_transfer')

    def test_each_authored_assertion_and_cover_is_mandatory(self):
        report, inventory = self.report()
        subject.validate_report(report, 'raw_transfer', 0, inventory)
        checks = report['verification_results']['results'][0]['checks']
        for index in range(len(checks)):
            for mutation in ('removed', 'unreachable'):
                changed = copy.deepcopy(report)
                values = changed['verification_results']['results'][0]['checks']
                if mutation == 'removed': values.pop(index)
                else: values[index]['status'] = 'Unsatisfiable' if values[index]['category'] == 'cover' else 'Unreachable'
                with self.subTest(index=index, mutation=mutation), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, 'raw_transfer', 0, inventory)

    def test_only_the_named_resource_shape_assumption_is_allowed(self):
        subject.manifest()
        original = Path.read_text
        target = subject.PROOFS / 'kani/provider.rs'
        def changed(path, *args, **kwargs):
            return original(path, *args, **kwargs) + ('\nkani::assume(true);' if path == target else '')
        with patch.object(Path, 'read_text', changed), self.assertRaisesRegex(RuntimeError, 'unchecked algorithm assumption'):
            subject.manifest()

    def test_inventories_pin_provider_and_resource_constructor(self):
        original = subject.kani.sha
        for name in ('provider.rs', 'support.rs', 'prefix.rs'):
            def changed(path):
                return '0' * 64 if Path(path) == subject.PROOFS / 'kani' / name else original(path)
            with self.subTest(name=name), patch.object(subject.kani, 'sha', side_effect=changed):
                with self.assertRaisesRegex(RuntimeError, 'proof/support pin changed'): subject.manifest()

    def test_command_and_environment_are_canonical(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            _, environment = subject.proof_environment()
            metadata = {'command': subject.proof_command(output, 'raw_transfer'), 'environment': environment,
                        'manifest_sha256': subject.kani.sha(subject.MANIFEST)}
            subject.validate_proof_declaration(metadata, output, 'raw_transfer')
            for mutation in ('command', 'settings', 'subset'):
                changed = copy.deepcopy(metadata)
                if mutation == 'command': changed['command'].append('--no-default-checks')
                if mutation == 'settings': changed['environment']['RUSTUP_AUTO_INSTALL'] = '1'
                if mutation == 'subset': changed['environment'].pop('RUSTFLAGS')
                with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                    subject.validate_proof_declaration(changed, output, 'raw_transfer')

    def test_dirty_source_refuses_before_authenticating_or_launching_tools(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'): subject.run('raw_transfer')
            capture.assert_not_called()


if __name__ == '__main__': unittest.main()
