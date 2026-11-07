from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import unittest
import minima_wrappers as subject


class MinimaWrappersAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = subject.manifest()
        rows = subject.kani.kani_obligations.required('minima-wrappers-' + suite,
                  subject.SUITES[suite][1], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                         'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': 1,
                    'total_harnesses': 1, 'successful': 0 if negative else 1,
                    'failed': 1 if negative else 0}, 'results': results}}, manifest

    def test_actual_receiver_borrows_and_automatic_drop_remain(self):
        body, fragments = subject.selected_storage()
        source = subject.SOURCE.read_text()
        for marker in ('struct Shared<M: Memory>', 'impl Drop for ProviderLease',
                       'impl<M: Memory> Drop for HylixMemory<M>',
                       'unsafe impl<M: Memory> Memory for HylixMemory<M>'):
            original = subject.complete_item(source, marker)
            self.assertIn(original, body)
            self.assertEqual(fragments[marker], subject.hashlib.sha256(original.encode()).hexdigest())
        self.assertIn('let mut authority = self.root.inner.authority.borrow_mut();', body)
        self.assertIn('Rc::try_unwrap(self.shared)', body)
        self.assertEqual(body.count('impl Drop for ProviderLease'), 1)
        self.assertNotIn('selected_', body)
        self.assertNotIn('ManuallyDrop', body)

    def test_canonical_stage_rejects_resealed_body_and_symlink(self):
        for mutation in ('body', 'symlink'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, 'phase')
                subject.verify_stage(output, 'phase')
                path = output / 'storage.rs'
                if mutation == 'body':
                    path.write_text(path.read_text().replace('self.0.inner.provider_live.set(false);',
                                                            'self.0.inner.provider_live.set(true);'))
                    files['storage.rs'] = subject.kani.sha(path)
                    subject.run_receipt.verify_staged(output, files)
                else:
                    original = output / 'original.rs'
                    path.rename(original)
                    path.symlink_to(original)
                with self.assertRaisesRegex(RuntimeError, 'canonical source changed'):
                    subject.verify_stage(output, 'phase')

    def test_complete_source_obligations_are_required(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            code = int(suite in subject.NEGATIVES)
            subject.validate_report(report, suite, code, manifest)
            for index in range(len(report['verification_results']['results'][0]['checks'])):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite,index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed,suite,code,manifest)

    def test_source_assertions_and_covers_are_reachable(self):
        for suite in set(subject.SUITES)-set(subject.NEGATIVES):
            report,manifest=self.report(suite)
            for index,check in enumerate(report['verification_results']['results'][0]['checks']):
                changed=copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'][index]['status']=(
                    'Unsatisfiable' if check['category']=='cover' else 'Unreachable')
                with self.subTest(suite=suite,index=index),self.assertRaises(RuntimeError):
                    subject.validate_report(changed,suite,0,manifest)

    def test_negative_has_exact_authored_failure_and_no_safety_failure(self):
        report,manifest=self.report('release-negative')
        for mutation in ('location','safety'):
            changed=copy.deepcopy(report)
            checks=changed['verification_results']['results'][0]['checks']
            if mutation=='location':next(c for c in checks if c['status']=='Failure')['location']['line']='1'
            else:checks.append({'category':'pointer','status':'Failure','description':'bad pointer'})
            with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):
                subject.validate_report(changed,'release-negative',1,manifest)

    def test_byte_capability_shape_is_only_assumption(self):
        source=(subject.PROOFS/'kani/support.rs').read_text()
        self.assertEqual(source.count('kani::assume('),1)
        self.assertIn("bytes: &'static mut [u8]",source)
        self.assertIn('bytes.len() == 2 * BLOCK_BYTES as usize',source)
        self.assertNotIn('Clone for Image',source)
        self.assertIn('physical: 1, generation: 11',source)
        self.assertIn('slots.push(Slot { generation: 11, next_free: LIVE });',source)

    def test_sources_and_proof_inputs_are_closed(self):
        paths=subject.inputs()
        for path in (Path(subject.__file__),subject.MANIFEST,subject.SOURCE,subject.LIB,*subject.MEMORY):
            self.assertIn(path,paths)
        for path in subject.PROOFS.rglob('*'):
            if path.is_file():self.assertIn(path,paths)

    def test_command_cwd_and_full_fixed_environment_are_canonical(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            _,environment=subject.proof_environment(output)
            original={'command':subject.proof_command(output,'phase'),'environment':environment,
                      'manifest_sha256':subject.kani.sha(subject.MANIFEST),'cwd':str(subject.ROOT),'helper_environment':dict(subject.BASE_ENVIRONMENT)}
            subject.validate_proof_declaration(original,output,'phase')
            for mutation in ('cap','checks','cwd','wrapper','install'):
                metadata=copy.deepcopy(original)
                if mutation=='cap':metadata['command'][metadata['command'].index('90s')]='180s'
                if mutation=='checks':metadata['command'].append('--no-default-checks')
                if mutation=='cwd':metadata['cwd']='/foreign'
                if mutation=='wrapper':metadata['environment']['RUSTC_WRAPPER']='foreign'
                if mutation=='install':metadata['environment']['RUSTUP_AUTO_INSTALL']='1'
                with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):
                    subject.validate_proof_declaration(metadata,output,'phase')

    def test_dirty_checkout_refuses_before_tool_authentication(self):
        with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.kani.kani_install,'capture') as capture:
            with self.assertRaisesRegex(RuntimeError,'dirty checkout'):subject.run('phase')
            capture.assert_not_called()


if __name__=='__main__':unittest.main()
