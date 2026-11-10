from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import minima_pages as subject


class MinimaPagesAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite='history'):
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

    def test_projection_keeps_actual_metadata_directory_and_explicit_boundary(self):
        source, fragments = subject.selected_storage()
        original = subject.PRODUCT.read_text()
        for marker in ('struct Authority {', 'impl PageDirectory {',
                       'impl core::ops::Index<usize> for PageDirectory'):
            self.assertIn(subject.complete_item(original, marker), source)
        self.assertIn('selected_release(authority, directory[index])', source)
        self.assertIn('selected_retire_owner(authority, owner)', source)
        self.assertIn('core::mem::replace(page, Page::EMPTY)', source)
        self.assertNotIn('Rc<', source)
        self.assertEqual(len(fragments), 34)
        value = 'let domain = x.domain; source.domain'
        self.assertEqual(subject.replace_exact(value, 'source.domain', 'domain'),
                         'let domain = x.domain; domain')
        with self.assertRaisesRegex(RuntimeError, 'anchor changed'):
            subject.replace_exact(value, 'missing', 'domain', 0)

    def test_canonical_reconstruction_rejects_resealed_disarm_change(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            files, _ = subject.stage(output, 'history')
            subject.verify_stage(output, 'history')
            path = output / 'storage.rs'
            old = 'Ok(core::mem::replace(page, Page::EMPTY))'
            self.assertEqual(path.read_text().count(old), 1)
            path.write_text(path.read_text().replace(old, 'Ok(*page)', 1))
            files['storage.rs'] = subject.kani.sha(path)
            subject.run_receipt.verify_staged(output, files)
            with self.assertRaisesRegex(RuntimeError, 'canonical source changed'):
                subject.verify_stage(output, 'history')

    def test_same_byte_symlink_is_not_a_stage(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'history')
            path = output / 'storage.rs'
            saved = output / 'saved.rs'
            path.rename(saved)
            path.symlink_to(saved)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'history')

    def test_each_authored_assertion_and_cover_is_mandatory(self):
        report, inventory = self.report()
        subject.validate_report(report, 'history', 0, inventory)
        checks = report['verification_results']['results'][0]['checks']
        for index in range(len(checks)):
            for mutation in ('removed', 'unreachable'):
                changed = copy.deepcopy(report)
                values = changed['verification_results']['results'][0]['checks']
                if mutation == 'removed': values.pop(index)
                else: values[index]['status'] = 'Unsatisfiable' if values[index]['category'] == 'cover' else 'Unreachable'
                with self.subTest(index=index, mutation=mutation), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, 'history', 0, inventory)

    def test_only_the_named_resource_shape_assumption_is_allowed(self):
        subject.manifest()
        original = Path.read_text
        target = subject.PROOFS / 'kani/resources.rs'
        def changed(path, *args, **kwargs):
            return original(path, *args, **kwargs) + ('\nkani::assume(true);' if path == target else '')
        with patch.object(Path, 'read_text', changed), self.assertRaisesRegex(RuntimeError, 'unchecked algorithm assumption'):
            subject.manifest()

    def test_inventories_pin_provider_and_resource_constructor(self):
        original = subject.kani.sha
        for name in ('resources.rs', 'history.rs'):
            def changed(path):
                return '0' * 64 if Path(path) == subject.PROOFS / 'kani' / name else original(path)
            with self.subTest(name=name), patch.object(subject.kani, 'sha', side_effect=changed):
                with self.assertRaisesRegex(RuntimeError, 'proof/support pin changed'): subject.manifest()

    def test_command_and_environment_are_canonical(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            _, environment = subject.proof_environment()
            metadata = {'command': subject.proof_command(output, 'history'), 'environment': environment,
                        'manifest_sha256': subject.kani.sha(subject.MANIFEST)}
            subject.validate_proof_declaration(metadata, output, 'history')
            for mutation in ('command', 'settings', 'subset'):
                changed = copy.deepcopy(metadata)
                if mutation == 'command': changed['command'].append('--no-default-checks')
                if mutation == 'settings': changed['environment']['RUSTUP_AUTO_INSTALL'] = '1'
                if mutation == 'subset': changed['environment'].pop('RUSTFLAGS')
                with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                    subject.validate_proof_declaration(changed, output, 'history')

    def test_actual_borrow_component_is_not_the_projection(self):
        files, fragments = subject.staged('borrow')
        source = files['storage.rs'].decode()
        self.assertIn('Rc<RootInner, Nyxus>', source)
        self.assertIn('self.inner.authority.borrow()', source)
        self.assertIn(subject.complete_item(subject.PRODUCT.read_text(), 'impl Block {'), source)
        self.assertNotIn('selected_release', source)
        self.assertTrue(all(name.startswith('actual_borrow_') for name in fragments))

    def test_native_commands_environment_and_stages_are_canonical(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            subject.native_stage(output)
            subject.verify_native_stage(output)
            metadata_command,build_command=subject.native_commands('/existing/cargo', output)
            env={name:'fixed-'+name for name in subject.NATIVE_ENVIRONMENT_KEYS}
            metadata={'environment':env,'environmentSources':{'source':'digest'}}
            data={'metadata_command':metadata_command,'build_command':build_command}
            subject.validate_native_declaration(metadata,data,'/existing/cargo',env,{'source':'digest'},output)
            for key in ('metadata_command','build_command'):
                changed=copy.deepcopy(data);changed[key].append('--release')
                with self.assertRaises(RuntimeError):
                    subject.validate_native_declaration(metadata,changed,'/existing/cargo',env,{'source':'digest'},output)
            changed=copy.deepcopy(metadata);changed['environment'].pop('RUSTFLAGS')
            with self.assertRaises(RuntimeError):
                subject.validate_native_declaration(changed,data,'/existing/cargo',env,{'source':'digest'},output)
            path=output/'project/main.rs';path.write_text(path.read_text()+'\n// altered\n')
            with self.assertRaises(RuntimeError):subject.verify_native_stage(output)

    def test_negatives_fail_only_at_exact_designated_source_identity(self):
        for suite in subject.NEGATIVES:
            report, inventory = self.report(suite)
            row = report['verification_results']['results'][0]
            marker = subject.kani.kani_obligations.normalized(__import__('json').dumps(subject.NEGATIVES[suite][1]))
            designated = [item for item in row['checks'] if item['category'] == 'assertion' and subject.kani.kani_obligations.normalized(item['description']) == marker]
            self.assertEqual(len(designated), 1)
            designated[0]['status'] = 'Failure';row['status'] = 'Failure'
            report['verification_results']['summary'].update(successful=0,failed=1)
            subject.validate_report(report,suite,1,inventory)
            for mutation in ('location','second-failure','missing-cover'):
                changed=copy.deepcopy(report);checks=changed['verification_results']['results'][0]['checks']
                if mutation == 'location':
                    failed=next(item for item in checks if item['status']=='Failure');failed['location']['line']=str(int(failed['location']['line'])+1)
                elif mutation == 'second-failure':
                    checks.append(copy.deepcopy(next(item for item in checks if item['status']=='Failure')))
                else:
                    next(item for item in checks if item['category']=='cover')['status']='Unsatisfiable'
                with self.subTest(suite=suite,mutation=mutation),self.assertRaises(RuntimeError):
                    subject.validate_report(changed,suite,1,inventory)

    def test_dirty_source_refuses_before_authenticating_or_launching_tools(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'): subject.run('history')
            capture.assert_not_called()


if __name__ == '__main__': unittest.main()
