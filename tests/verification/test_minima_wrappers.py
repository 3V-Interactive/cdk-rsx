from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import copy
import io
import tempfile
import unittest
import minima_wrappers as subject


class MinimaWrappersAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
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

    def test_deterministic_environments_ignore_ambient_injections(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            expected,_=subject.proof_environment(output)
            directory=subject.directory_environment(output)
            with patch.dict(subject.os.environ,{'PATH':'/foreign','RUSTFLAGS':'--foreign',
                    'GIT_DIR':'/foreign/git','LD_PRELOAD':'foreign','CREUSOT_DATA_HOME':'foreign'}):
                self.assertEqual(subject.proof_environment(output),(expected,expected))
                self.assertEqual(subject.directory_environment(output),directory)
                @subject.controlled_helpers
                def observe():return dict(subject.os.environ)
                self.assertEqual(observe(),subject.BASE_ENVIRONMENT)
                self.assertEqual(subject.os.environ['GIT_DIR'],'/foreign/git')
            self.assertNotIn('HOME',expected)
            self.assertNotIn('LD_PRELOAD',expected)

    def test_private_directory_tcb_has_only_four_standard_leaves(self):
        source=(subject.PROOFS/'creusot/stdlib.rs').read_text()
        self.assertEqual(subject.re.findall(r'\bfn\s+(\w+)',source),['new_in','truncate','fill','index_mut'])
        self.assertEqual(subject.re.findall(r'impl Descriptor for (\w+)',source),['Page'])
        code=subject.re.sub(r'//[^\n]*','',source)
        for forbidden in ('Root','Authority','Cell','RefCell','Rc','valid','assume'):
            self.assertNotIn(forbidden,code)

    def test_array_initializer_is_checked_and_matches_complete_source_expression(self):
        source=(subject.PROOFS/'creusot/initializer.rs').read_text()
        self.assertEqual(source.count('[Page::EMPTY; INLINE_PAGES]'),1)
        self.assertNotIn('#[trusted]',source)
        files=subject.directory_staged('directory')
        root=files['src/lib.rs'].decode()
        self.assertEqual(root.count('inline: empty_inline()'),2)
        self.assertIn('self.inline[len.min(INLINE_PAGES)..self.len.min(INLINE_PAGES)].fill(Page::EMPTY);',root)
        self.assertIn('#[erasure(Self::truncate_source)]',root)
        self.assertIn('pub fn inline_and_spill_witness()',files['src/clients.rs'].decode())

    def test_directory_stage_rejects_resealed_actual_algorithm_drift(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            for path,data in subject.directory_staged('directory').items():
                target=output/path;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
            subject.verify_directory_stage(output,'directory')
            path=output/'src/lib.rs'
            path.write_text(path.read_text().replace('self.rest.push(page);','let _ = page;',1))
            with self.assertRaisesRegex(RuntimeError,'canonical source changed'):
                subject.verify_directory_stage(output,'directory')

    def resealed(self,output,metadata):
        identity={'factory':'a'*40,'sdk':'b'*40,'factory_status':'','sdk_status':''}
        path=output/'fixture.txt';path.write_text('authored admission fixture\n')
        with patch.object(subject.run_receipt,'checkout',return_value=identity):
            subject.run_receipt.write(subject.ROOT,output,{**metadata,'binaries':{},'staged':{'fixture.txt':subject.kani.sha(path)}})
            seal=subject.checkpoint_seal.capture(output,kind='synthetic-invocation',qualification={})
            subject.checkpoint_seal.verify(output,seal,factory=identity['factory'],sdk=identity['sdk'],tools={})
        return subject.json.loads((output/'inputs.json').read_text())

    def test_resealed_directory_full_invocation_drift_is_rejected(self):
        for mutation in ('valid','scope','target','cwd','cap','environment','helper','omitted-key'):
            with self.subTest(mutation=mutation),tempfile.TemporaryDirectory() as name:
                output=Path(name)
                metadata={'scope':subject.DIRECTORY_SCOPE,'target':subject.kani.PIN['target'],
                    'helper_environment':dict(subject.BASE_ENVIRONMENT),'cwd':str(output),
                    'commands':subject.directory_commands(),'environment':subject.directory_environment(output)}
                if mutation=='scope':metadata['scope']='larger theorem'
                if mutation=='target':metadata['target']='aarch64-unknown-linux-gnu'
                if mutation=='cwd':metadata['cwd']=str(output/'project')
                if mutation=='cap':metadata['commands'][0].remove('--erasure-check=error')
                if mutation=='environment':metadata['environment']['LD_PRELOAD']='foreign'
                if mutation=='helper':metadata['helper_environment']['GIT_DIR']='foreign'
                if mutation=='omitted-key':del metadata['environment']['PATH']
                metadata=self.resealed(output,metadata)
                if mutation=='valid':subject.validate_directory_declaration(metadata,output)
                else:
                    with self.assertRaisesRegex(RuntimeError,'full declaration drift'):
                        subject.validate_directory_declaration(metadata,output)

    def test_actual_process_record_binds_cwd_entire_environment_budget_and_exit(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);command=['/pinned/tool'];environment={'PATH':'/pinned','LANG':'C'}
            original={'command':command,'cwd':str(output),'environment':environment,
                      'returncode':0,'capped':False,'timeout_seconds':180}
            path=output/'translate-process.json'
            for mutation in ('valid','cwd','extra-env','missing-env','budget','cap','exit-type','command'):
                record=copy.deepcopy(original)
                if mutation=='cwd':record['cwd']=str(output/'project')
                if mutation=='extra-env':record['environment']['RUSTC_WRAPPER']='foreign'
                if mutation=='missing-env':del record['environment']['LANG']
                if mutation=='budget':record['timeout_seconds']=360
                if mutation=='cap':record['capped']=True
                if mutation=='exit-type':record['returncode']=False
                if mutation=='command':record['command'].append('--no-checks')
                path.write_text(subject.json.dumps(record))
                if mutation=='valid':self.assertEqual(subject.process_record(output,'translate',command,180,environment),0)
                else:
                    with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):
                        subject.process_record(output,'translate',command,180,environment)

    def test_resealed_native_scope_population_and_full_environment_drift_is_rejected(self):
        for mutation in ('valid','scope','target','cwd','offline','extra-env','omitted-env','cases','source'):
            with self.subTest(mutation=mutation),tempfile.TemporaryDirectory() as name:
                output=Path(name);cargo=Path('/pinned/cargo');environment={'PATH':'/pinned','RUSTUP_AUTO_INSTALL':'0'};sources={'/pinned/env.sh':'c'*64}
                metadata={'commands':subject.native_commands(output,cargo),'environment':dict(environment),
                    'helper_environment':dict(subject.BASE_ENVIRONMENT),'environmentSources':dict(sources),
                    'cwd':str(output),'target':subject.kani.PIN['target'],'scope':subject.NATIVE_SCOPE,'cases':list(subject.NATIVE_CASES)}
                if mutation=='scope':metadata['scope']='formal provider theorem'
                if mutation=='target':metadata['target']='other'
                if mutation=='cwd':metadata['cwd']=str(output/'project')
                if mutation=='offline':metadata['commands'][0].remove('--offline')
                if mutation=='extra-env':metadata['environment']['FOREIGN']='value'
                if mutation=='omitted-env':del metadata['environment']['PATH']
                if mutation=='cases':metadata['cases'].pop()
                if mutation=='source':metadata['environmentSources']['/pinned/env.sh']='d'*64
                metadata=self.resealed(output,metadata)
                if mutation=='valid':subject.validate_native_declaration(metadata,output,cargo,environment,sources)
                else:
                    with self.assertRaisesRegex(RuntimeError,'native full declaration drift'):
                        subject.validate_native_declaration(metadata,output,cargo,environment,sources)

    def test_native_sdk_cases_and_provider_sentinel_are_exact_and_nonempty(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);case=subject.SDK_CASES[0]
            stdout='\nrunning 1 test\ntest storage::tests::'+case+' ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 100 filtered out; finished in 0.01s\n'
            (output/'case-0.stdout').write_text(stdout);(output/'case-0.stderr').write_text('')
            subject.native_case(output,0,case,0)
            for changed in (stdout.replace('running 1 test','running 0 tests'),stdout.replace(case,'other'),stdout.replace('1 passed','0 passed')):
                (output/'case-0.stdout').write_text(changed)
                with self.assertRaises(RuntimeError):subject.native_case(output,0,case,0)
            (output/'case-0.stdout').write_text('MINIMA_WRAPPERS_NATIVE_PROVIDER_OK\n')
            subject.native_case(output,0,'positive',0)
            with self.assertRaises(RuntimeError):subject.native_case(output,0,'positive',101)
            (output/'case-0.stdout').write_text('')
            (output/'case-0.stderr').write_text("thread 'main' panicked at storage.rs:860: Hylix virtual memory already leased\n")
            subject.native_case(output,0,'duplicate-view',101)
            with self.assertRaises(RuntimeError):subject.native_case(output,0,'duplicate-view',0)

    def test_default_cohort_excludes_capped_actual_graph_pilots(self):
        called=[]
        with tempfile.TemporaryDirectory() as name,patch.object(subject.kani,'TEMP',Path(name)), \
             patch.object(subject.sys,'argv',['minima_wrappers.py','all']),patch.object(subject.sys,'stdout',io.StringIO()), \
             patch.object(subject,'native',side_effect=lambda:(called.append('native') or ('native','seal'))), \
             patch.object(subject,'body_control',side_effect=lambda:(called.append('body') or ('body','seal'))), \
             patch.object(subject,'directory_run',side_effect=lambda suite:(called.append(suite) or (suite,'seal'))), \
             patch.object(subject,'run') as run,patch.object(subject,'audit') as audit:
            subject.main()
        self.assertEqual(called,['native','body','directory','sequence-negative','erasure'])
        run.assert_not_called()
        self.assertEqual(audit.call_count,5)


if __name__=='__main__':unittest.main()
