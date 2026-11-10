from unit_fixtures import synthetic_kani_environment
from pathlib import Path
from unittest.mock import patch
import contextlib
import copy
import hashlib
import io
import json
import re
import tempfile
import tomllib
import unittest
import nested_conversion as subject


class NestedConversionAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.object(subject.kani, "environment", return_value=synthetic_kani_environment(subject.kani)))
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self,suite):
        manifest=tomllib.loads(subject.MANIFEST.read_text());key='nested-conversion-'+suite
        required=subject.kani.kani_obligations.required(key,subject.kani.EXPECTED_HARNESSES[key],manifest=manifest)
        negative=suite in subject.NEGATIVES;results=[]
        for name,items in required.items():
            checks=[item.check() for item in items]
            if negative:
                next(c for c in checks if subject.NEGATIVES[suite] in c['description'])['status']='Failure'
            results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
        return {'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],
            'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':subject.kani.PIN['target']},
            'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,
                'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}},manifest

    def test_actual_child_map_and_converter_bodies_remain_complete(self):
        source,_=subject.context();original=(subject.STORE/'children.rs').read_text()
        for anchor in ('#[repr(C)]\npub struct ChildMap<K:',
            'impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M>',
            'impl<K: NyxusData + Ord, M: ModuleMemory> Drop for ChildMap<K, M>'):
            self.assertIn(subject.complete_item(original,anchor),source)
        original=(subject.STORE/'scope.rs').read_text()
        self.assertIn(subject.complete_item(subject.complete_item(original,"impl<'i> Context<'i>"),'    fn convert<M:'),source)
        self.assertIn(subject.complete_item(original,'fn release<M:'),source)
        self.assertNotIn('struct Core {',source)
        self.assertIn('#![feature(allocator_api,btreemap_alloc)]',source)

    def test_selected_index_and_commit_suffixes_are_exact(self):
        source,_=subject.context();original=(subject.STORE/'children.rs').read_text()
        adopt=subject.complete_item(subject.complete_item(original,'impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M>'),'pub fn adopt_from(')
        expected=adopt[adopt.index('        let mut target ='):adopt.rfind('}')]
        selected=subject.complete_item(source,'fn selected_after_owner_checks(')
        self.assertEqual(selected[selected.index('{')+1:selected.rfind('}')],'\n'+expected)
        original=(subject.STORE/'scope.rs').read_text()
        convert=subject.complete_item(subject.complete_item(original,"impl<'i> Context<'i>"),'    fn convert<M:')
        expected=convert[convert.index('        drop(old_children);'):convert.rfind('}')]
        selected=subject.complete_item(source,'pub(crate) fn selected_children_commit<')
        self.assertEqual(selected[selected.index('        drop(old_children);'):selected.rfind('}')],expected)

    def test_checked_dispatch_is_only_a_named_guarded_call_projection(self):
        source,_=subject.context()
        original=subject.complete_item(source,'fn selected_pending_step(&self)')
        projected=subject.complete_item(source,'fn selected_pending_step_as<')
        restored=projected.replace('fn selected_pending_step_as<M:ModuleMemory>(&self)->bool','fn selected_pending_step(&self)->bool').replace(
            'checked_release::<M>(self,entry);','(entry.destroy)(self, entry.identity).unwrap_or_else(|e| fatal(e));')
        self.assertEqual(restored,original)
        helper=(subject.PROOFS/'kani/scope.rs').read_text()
        self.assertIn('std::ptr::fn_addr_eq(entry.destroy,release::<M>',helper)
        self.assertIn('release::<M>(cx,entry.identity).unwrap_or_else(|e|fatal(e));',helper)
        self.assertIn('#[cfg(not(kani))] let advanced=self.selected_pending_step();',helper)

    def test_source_inventory_captures_all_imports_and_authored_inputs(self):
        paths=set(subject.sources());self.assertIn(Path(subject.__file__),paths)
        self.assertIn(Path(subject.lower.__file__),paths)
        self.assertIn(subject.lower.PROOFS/'kani/carrier.rs',paths)
        self.assertIn(subject.PROOFS/'native/main.rs',paths)
        self.assertIn(subject.SDK/'cdk-rsx-memory-abi/src/rooted.rs',paths)
        manifest=tomllib.loads(subject.MANIFEST.read_text())
        self.assertEqual(set(manifest['files']),{str(p.relative_to(subject.ROOT/'verification/proofs'))
            for p in (subject.PROOFS/'kani').glob('*.rs')})
        self.assertTrue(all(p in paths for p in subject.PROOFS.rglob('*') if p.is_file()))

    def test_actual_execution_environments_are_fixed_and_ignore_ambient_values(self):
        output=Path('/original');baseline=subject.selected_environment(output)
        altered={'PATH':'/ambient/injected','RUSTUP_TOOLCHAIN':'optional-ambient',
            'CARGO_TARGET_DIR':'/foreign/target','LANG':'foreign','HOME':'/foreign/home',
            'LD_PRELOAD':'/untrusted','UNRECORDED_PROOF_FLAG':'yes'}
        with patch.object(subject.kani,'environment',return_value=altered):
            self.assertEqual(subject.selected_environment(output),baseline)
            self.assertEqual(subject.recorded_environment(output),baseline)
        self.assertEqual(subject.environment_identity(baseline),baseline)
        self.assertEqual(baseline['TMPDIR'],str(output/'temp'))
        self.assertEqual(baseline['CARGO_TARGET_DIR'],str(output/'target'))
        self.assertEqual((baseline['LANG'],baseline['LC_ALL'],baseline['TZ']),('C','C','UTC'))
        self.assertTrue(set(baseline)<=subject.EXECUTION_ENV_KEYS)
        self.assertNotIn('HOME',baseline)
        with self.assertRaises(RuntimeError):subject.environment_identity({'UNRECORDED_PROOF_FLAG':'yes'})
        with patch.object(subject.lower.native_sdk,'native_environment',side_effect=[(altered,{'import':'hash'}),({'PATH':'/other','RUSTUP_TOOLCHAIN':'other','CARGO_HOME':'/other'},{'import':'hash'})]):
            native,_=subject.native_profile(output,{'path':'/compiler/bin/rustc'})
            second,_=subject.native_profile(output,{'path':'/compiler/bin/rustc'})
        self.assertEqual(native,second)
        self.assertEqual(native['PATH'],'/compiler/bin:'+subject.BASE_PATH)
        self.assertNotIn('RUSTUP_TOOLCHAIN',native)
        self.assertNotIn('LD_PRELOAD',native)
        self.assertEqual(subject.environment_identity(native),native)

    def test_profile_reconstructs_target_caps_and_actual_unwind_attributes(self):
        for suite,(file,name) in subject.SUITES.items():
            command=subject.expected_command(Path('/original'),suite);profile=subject.execution_profile(suite)
            self.assertEqual(profile['target'],subject.kani.PIN['target'])
            self.assertEqual(command[command.index('--harness-timeout')+1],'90s')
            self.assertEqual(profile['harness_timeout'],'90s')
            self.assertNotIn('--no-undefined-function-checks',command)
            self.assertNotIn('--no-pointer-checks',command)
            text=(subject.PROOFS/'kani'/file).read_text()
            matched=re.search(r'#\[kani::unwind\((\d+)\)\]\s*fn\s+'+re.escape(name)+r'\(',text)
            self.assertIsNotNone(matched)
            self.assertEqual(int(matched[1]),profile['global_unwind'])
            if profile['memcmp_unwind']:
                self.assertEqual(command[command.index('--unwindset')+1],'memcmp.0:'+str(profile['memcmp_unwind']))
            else:self.assertNotIn('--unwindset',command)

    def test_all_declared_assertions_and_covers_are_required_and_reachable(self):
        for suite in subject.SUITES:
            report,manifest=self.report(suite);code=int(suite in subject.NEGATIVES)
            subject.validate_report(report,suite,code,manifest)
            checks=report['verification_results']['results'][0]['checks']
            for index in range(len(checks)):
                omitted=copy.deepcopy(report);del omitted['verification_results']['results'][0]['checks'][index]
                with self.assertRaises(RuntimeError):subject.validate_report(omitted,suite,code,manifest)
                unreachable=copy.deepcopy(report);unreachable['verification_results']['results'][0]['checks'][index]['status']='Unreachable'
                with self.assertRaises(RuntimeError):subject.validate_report(unreachable,suite,code,manifest)

    def test_semantic_negatives_reject_any_other_failed_property(self):
        for suite in subject.NEGATIVES:
            report,manifest=self.report(suite)
            check=next(c for c in report['verification_results']['results'][0]['checks'] if c['status']=='Failure')
            check['location']['line']=str(int(check['location']['line'])+1)
            with self.assertRaises(RuntimeError):subject.validate_report(report,suite,1,manifest)

    def test_source_controls_reconstruct_only_the_designated_change(self):
        for kind,(suite,anchor,old,new) in subject.CONTROLS.items():
            original=subject.staged(suite)[0]['main.rs'].decode();item=subject.complete_item(original,anchor)
            changed=subject.body_files(kind)['main.rs'].decode()
            self.assertEqual(changed,subject.replace_once(original,item,subject.replace_once(item,old,new)))

    def test_resealed_stage_mutation_and_identical_symlink_are_rejected(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);files,_=subject.stage(output,'index');path=output/'main.rs'
            data=path.read_text();path.write_text(data+'\n// resealed mutation\n');files['main.rs']=subject.kani.sha(path)
            subject.run_receipt.verify_staged(output,files)
            with self.assertRaises(RuntimeError):subject.verify_stage(output,'index')
            path.write_text(data);saved=output/'saved';path.rename(saved);path.symlink_to(saved)
            with self.assertRaises(RuntimeError):subject.verify_stage(output,'index')

    def test_clean_original_checkout_survives_tool_authentication(self):
        first={'factory':'a','sdk':'s','factory_status':'','sdk_status':''};changed={**first,'factory':'b'}
        with patch.object(subject.run_receipt,'checkout',side_effect=[first,changed]), \
             patch.object(subject.kani.kani_install,'capture',return_value={}),patch.object(subject,'directory') as directory:
            with self.assertRaisesRegex(RuntimeError,'checkout changed during authentication'):subject.run('index')
            directory.assert_not_called()

    def test_resealed_audit_scope_env_target_budget_argv_cwd_drift_rejects(self):
        suite='index';report,_=self.report(suite);checkout={'factory':'a','sdk':'s','factory_status':'','sdk_status':''}
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);staged,fragments=subject.stage(output,suite)
            inputs={**checkout,'sources':subject.snapshot(subject.sources()),'staged':staged,'suite':suite,
                'scope':subject.scope_for(suite),'toolIdentity':{},'manifest_sha256':subject.kani.sha(subject.MANIFEST),
                'sourceFragments':[hashlib.sha256(p.encode()).hexdigest() for p in fragments],
                'command':subject.expected_command(output,suite),'execution_profile':subject.execution_profile(suite),
                'cwd':str(subject.ROOT),'environment':subject.recorded_environment(output)}
            (output/'run.log').write_text('');(output/'result.json').write_text(json.dumps(report))
            (output/'process.json').write_text(json.dumps({'command':inputs['command'],'cwd':str(subject.ROOT),'child_exit_code':0}))
            metadata={'kind':'kani','child_exit_code':0,'status':'PASS','summary':report['verification_results']['summary']}
            def reseal(data,record=metadata):
                (output/'inputs.json').write_text(json.dumps(data));(output/'completed.json').unlink(missing_ok=True)
                return subject.seal(output,record)
            with patch.object(subject.run_receipt,'checkout',return_value=checkout),patch.object(subject.kani.kani_install,'verify'):
                subject.reconsume(output,reseal(inputs))
                for key,value in (('scope','broader'),('sourceFragments',[]),('manifest_sha256','0'*64),
                    ('command',[]),('cwd','/wrong'),('environment',{}),
                    ('environment',{**inputs['environment'],'UNRECORDED_PROOF_FLAG':'yes'}),
                    ('execution_profile',{**inputs['execution_profile'],'target':'wrong'}),
                    ('execution_profile',{**inputs['execution_profile'],'harness_timeout':'120s'}),
                    ('execution_profile',{**inputs['execution_profile'],'global_unwind':36})):
                    with self.subTest(key=key,value=value):
                        with self.assertRaises(RuntimeError):subject.reconsume(output,reseal({**inputs,key:value}))
                bad={**metadata,'summary':{**metadata['summary'],'failed':1}}
                with self.assertRaises(RuntimeError):subject.reconsume(output,reseal(inputs,bad))

    def test_native_compares_original_converter_and_dynamic_dispatch(self):
        source,_=subject.native_source();fixture=(subject.PROOFS/'native/main.rs').read_text()
        self.assertIn(subject.complete_item(subject.complete_item((subject.STORE/'scope.rs').read_text(),"impl<'i> Context<'i>"),'    fn convert<M:'),source)
        self.assertIn('fixture_convert_ref(old,false',fixture)
        self.assertIn('#[cfg(not(kani))] let advanced=self.selected_pending_step();',(subject.PROOFS/'kani/scope.rs').read_text())
        cases=subject.native_cases(Path('/original'))
        self.assertEqual(len(cases),12);self.assertEqual(len({c['name'] for c in cases}),12)
        self.assertTrue(all(c['cwd']==str(subject.ROOT) and c['child_exit_code']==0 for c in cases))

    def test_all_cohort_excludes_research_and_includes_all_controls_and_native(self):
        with tempfile.TemporaryDirectory() as name,patch.object(subject.kani,'TEMP',Path(name)), \
             patch.object(subject.sys,'argv',['nested_conversion.py','all']), \
             patch.object(subject,'body_control',return_value=(Path(name),'seal')) as body, \
             patch.object(subject,'native',return_value=(Path(name),'seal')) as native, \
             patch.object(subject,'run',return_value=(Path(name),'seal')) as run,contextlib.redirect_stdout(io.StringIO()):
            subject.main()
            self.assertEqual([c.args[0] for c in body.call_args_list],list(subject.CONTROLS))
            self.assertEqual([c.args[0] for c in run.call_args_list],[s for s in subject.SUITES if not s.endswith('-research')])
            native.assert_called_once()


if __name__=='__main__':unittest.main()
