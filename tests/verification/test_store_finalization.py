"""Source/admission regressions; these synthetic reports are not runtime proofs."""
from pathlib import Path
import copy
import json
import tempfile
import unittest
from unittest.mock import patch
import store_finalization as s

class FinalizationAdmission(unittest.TestCase):
    def report(self,suite):
        s.register()
        inventories=s.kani.kani_obligations.required(s.PREFIX+suite,{'hylix::proofs::'+s.SUITES[suite]},manifest=s.manifest())
        results=[]
        for harness,obligations in inventories.items():
            checks=[{'category':o.category,'description':o.description[0] if o.category=='cover' else ', '.join(o.description),
                'location':{'file':o.file,'line':str(o.line),'column':str(o.column)},'status':'Satisfied' if o.category=='cover' else 'Success'} for o in obligations]
            if suite in s.NEGATIVES:next(c for c in checks if s.NEGATIVES[suite] in c['description'])['status']='Failure'
            results.append({'harness_id':harness,'status':'Failure' if suite in s.NEGATIVES else 'Success','checks':checks})
        negative=suite in s.NEGATIVES
        return {'tools':{'kani':s.kani.PIN['version'],'rustc':s.kani.PIN['rustc_version'],'cbmc':s.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':s.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}}

    def test_complete_finish_bodies_restore_exactly_after_parameter_threading(self):
        source=s.context('pending')[0]['main.rs'].decode()
        original=(s.STORE/'scope.rs').read_text()
        raw=s.complete_item(s.complete_item(original,"impl<'i> Context<'i>"),'    fn finish(&self)')
        selected=s.complete_item(source,'    fn finish_in(&self,storage:&mut dyn cdk_rsx_engine_hylix::Storage)')
        self.assertEqual(selected.replace('fn finish_in(&self,storage:&mut dyn cdk_rsx_engine_hylix::Storage)','fn finish(&self)').replace('self.records.finish_in(storage)','self.records.finish()'),raw)
        self.assertIn('let cx = Context::new(store, false);',source)
        self.assertIn('drop(active);',s.complete_item(source,'pub(crate) fn execute_write_in<R>'))
        own='\n'.join(p.read_text() for p in s.PROOFS.rglob('*.rs'))
        self.assertNotIn('mem::forget',own);self.assertNotIn('ManuallyDrop',own)

    def test_reuse_carrier_is_homogeneous_and_selected_take_has_original_body(self):
        source=s.context('reuse')[0]['main.rs'].decode()
        self.assertIn('value: Box<Buffered<Row>>',source)
        raw=s.complete_item(s.complete_item((s.STORE/'hylix.rs').read_text(),'impl FrameRecords {'),'fn take<T: HylixValue>')
        selected=s.complete_item(source,'fn take_row(')
        restored=selected.replace('fn take_row','fn take<T: HylixValue>').replace('Option<Row>','Option<T>').replace('TypeId::of::<Row>()','TypeId::of::<T>()').replace('downcast::<Buffered<Row>>()','downcast::<Buffered<T>>()')
        self.assertEqual(restored,raw)
        self.assertIn('No Record.into_value/new',s.scope('reuse'))
        self.assertIn('Initial Store has no installed root',s.scope('pending'))

    def test_mixed_carriers_restore_both_sdk_publications_and_preserve_box_ownership(self):
        source = s.files('mixed')['main.rs'].decode()
        self.assertEqual(source, s.files('mixed-negative')['main.rs'].decode())
        raw = (s.STORE / 'hylix.rs').read_text()
        entry = s.complete_item(source, 'struct FrameEntry {')
        self.assertEqual(entry.replace('value: Carrier', 'value: Box<dyn BufferedValue>'),
                         s.complete_item(raw, 'struct FrameEntry {'))
        method = s.complete_item(s.complete_item(raw, 'impl FrameRecords {'), 'fn get<T: HylixValue>')
        tail = method.split('load(storage, block)).map_err(failure)?;\n')[1].rsplit('}', 1)[0]
        carrier = (s.PROOFS / 'kani/carrier.rs').read_text()
        for kind in ('Row', 'Stamp'):
            self.assertIn(f'{kind}(Box<Buffered<{kind}>>)', carrier)
            self.assertIn(f'Self::{kind}(value) => value.flush_in(block, storage)', carrier)
            body = s.complete_item(source, f'fn publish_{kind.lower()}(').split('{\n', 1)[1][:-1]
            restored = body.replace(f'value: Carrier::{kind}(value),', 'value,')
            self.assertEqual(restored.replace(f'<{kind}>', '<T>'), tail)
        self.assertIn('No erased-vtable refinement', s.scope('mixed'))
        self.assertNotIn('single Row', s.scope('mixed-negative'))

    def test_all_semantic_helpers_and_covers_are_required(self):
        for suite in s.SUITES:
            report=self.report(suite);code=1 if suite in s.NEGATIVES else 0
            s.validate_report(report,suite,code)
            checks=report['verification_results']['results'][0]['checks']
            for i in range(len(checks)):
                missing=copy.deepcopy(report);del missing['verification_results']['results'][0]['checks'][i]
                with self.assertRaises(RuntimeError):s.validate_report(missing,suite,code)
                unreachable=copy.deepcopy(report);unreachable['verification_results']['results'][0]['checks'][i]['status']='Unreachable'
                with self.assertRaises(RuntimeError):s.validate_report(unreachable,suite,code)

    def test_negative_failure_must_have_exact_source_location(self):
        for suite in s.NEGATIVES:
            report=self.report(suite);failed=next(c for c in report['verification_results']['results'][0]['checks'] if c['status']=='Failure')
            failed['location']['line']=str(int(failed['location']['line'])+1)
            with self.assertRaises(RuntimeError):s.validate_report(report,suite,1)
            report=self.report(suite);report['verification_results']['results'][0]['checks'].append({'category':'pointer_dereference','description':'other safety failure','location':{'file':'compiler','line':'1','column':'1'},'status':'Failure'})
            with self.assertRaises(RuntimeError):s.validate_report(report,suite,1)

    def test_mixed_suites_reject_timeouts_even_with_all_expected_checks(self):
        for suite, code in [('mixed', 0), ('mixed-negative', 1)]:
            report = self.report(suite)
            results = report['verification_results']
            self.assertEqual(sum(check['category'] == 'cover' for check in results['results'][0]['checks']), 2)
            results['summary']['status'] = 'timeout'
            with self.assertRaisesRegex(RuntimeError, 'Incomplete or unexpected harness set'):
                s.validate_report(report, suite, code)
            results['summary']['status'] = 'completed'
            results['results'][0]['status'] = 'Timeout'
            with self.assertRaisesRegex(RuntimeError, 'Unexpected harness result status'):
                s.validate_report(report, suite, code)

    def test_unreachable_implicit_safety_checks_remain_valid(self):
        report=self.report('pending')
        report['verification_results']['results'][0]['checks'].append({'category':'pointer_dereference','description':'forbidden implicit error path','location':{'file':'compiler','line':'1','column':'1'},'status':'Unreachable'})
        s.validate_report(report,'pending',0)

    def test_both_source_controls_are_exact_and_rejected_even_resealed(self):
        for kind in ('order','flush'):
            with tempfile.TemporaryDirectory(dir=s.kani.TEMP) as name:
                out=Path(name);changed=s.control_files(kind)
                for n,data in changed.items():(out/n).write_bytes(data)
                s.run_receipt.verify_staged(out,{n:s.kani.sha(out/n) for n in changed})
                self.assertNotEqual(changed,s.files('pending'))
                with self.assertRaisesRegex(RuntimeError,'canonical stage differs'):s.verify_stage(out,'pending')

    def test_every_authored_pin_and_product_pin_is_enforced(self):
        data=s.pin()
        for group in ('files','products'):
            for key in data[group]:
                bad=copy.deepcopy(data);bad[group][key]='0'*64
                with patch.object(s,'pin',return_value=bad),self.assertRaises(RuntimeError):s.manifest()

    def test_environment_and_profile_do_not_inherit_ambient_flags(self):
        with patch.object(s.completion,'recorded_environment',return_value={'RUSTUP_AUTO_INSTALL':'0','CARGO_NET_OFFLINE':'true'}):
            env=s.environment()
        self.assertEqual(env,{'RUSTUP_AUTO_INSTALL':'0','CARGO_NET_OFFLINE':'true','CARGO_HOME':str(s.kani.TEMP/'store-finalization-kani-cargo-home')})
        cmd=s.command(Path('/owned'),'pending')
        self.assertIn('90s',cmd);self.assertEqual(cmd[-3:],['--cbmc-args','--unwindset','memcmp.0:36'])
        self.assertFalse(any(x.startswith('--no-') for x in cmd))

    def test_equal_content_staged_symlink_is_refused(self):
        with tempfile.TemporaryDirectory(dir=s.kani.TEMP) as name:
            out=Path(name);data=s.files('dirty')['main.rs'];(out/'copy.rs').write_bytes(data);(out/'main.rs').symlink_to(out/'copy.rs')
            with self.assertRaises(RuntimeError):s.verify_stage(out,'dirty')

    def test_input_closure_retains_builder_and_native_runner_chain(self):
        files={str(p.relative_to(s.ROOT)) for p in s.inputs()}
        for name in ('store_records.py','store_conversion.py','store_completion.py','store_dirty.py','kani_obligations.py','checkpoint_seal.py','rust_source.py','proof_admission.py','proof_admission.toml','native_sdk.py','recorded_process.py'):
            self.assertIn('verification/tools/'+name,files)
        self.assertNotIn('provider-research',s.SUITES)
        self.assertEqual(set(s.SUITES),{'clean','dirty','pending','reuse','mixed','order-negative','flush-negative','mixed-negative'})

    def test_cli_closes_ambient_environment_before_imported_native_producer(self):
        seen={}
        # Exercise the CLI lock without competing with a real proof run.
        with tempfile.TemporaryDirectory() as name, patch.object(s.kani,'TEMP',Path(name)), \
                patch.dict(s.os.environ,{'CODEX_TOOL_CALL_ID':'changing','RUSTFLAGS':'ambient'},clear=True), \
                patch.object(s.sys,'argv',['store_finalization.py','native']), \
                patch.object(s.native_lower,'native_run',side_effect=lambda:seen.update(s.os.environ)):
            s.main()
            self.assertTrue((Path(name)/'.store-finalization.lock').is_file())
        self.assertEqual(seen,s.native_lower.BASE_ENVIRONMENT)

    def test_shared_admission_registers_every_helper_assertion_without_new_permits(self):
        data=s.manifest()
        helper='store-finalization/kani/support.rs::clean_completion'
        for harnesses in data['suites'].values():
            for selectors in harnesses.values():
                if helper in selectors:selectors.remove(helper)
        with self.assertRaisesRegex(RuntimeError,'lack explicit helper registration'):
            s.kani.kani_obligations.manifest_obligations(data)
        policy=s.kani.kani_obligations.proof_admission.parse_policy(s.kani.kani_obligations.proof_admission.POLICY.read_text())
        for path in s.PROOFS.rglob('*.rs'):
            self.assertNotIn(str(path.relative_to(s.ROOT/'verification/proofs')),policy.get('files',{}))
            s.kani.kani_obligations.proof_admission.audit_file(path)

if __name__=='__main__':unittest.main()
