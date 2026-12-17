"""Admission of actual guard/decode/dirty-write source and exact controls."""
from pathlib import Path
import copy,json,tempfile,tomllib,unittest
from unittest.mock import patch
import store_dirty as s

class DirtyStoreAdmission(unittest.TestCase):
    @staticmethod
    def report(suite):
        s.register();manifest=tomllib.loads(s.MANIFEST.read_text());key='store-dirty-'+suite
        required=s.kani.kani_obligations.required(key,s.kani.EXPECTED_HARNESSES[key],manifest=manifest)
        results=[]
        for name,obligations in required.items():
            checks=[{'category':x.category,'description':x.description[0] if x.category=='cover' else ', '.join(x.description),
                'location':{'file':x.file,'line':str(x.line),'column':str(x.column)},'status':'Satisfied' if x.category=='cover' else 'Success'} for x in obligations]
            negative=suite in s.NEGATIVES
            if negative:next(c for c in checks if s.NEGATIVES[suite] in c['description'])['status']='Failure'
            results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
        return {'tools':{'kani':s.kani.PIN['version'],'rustc':s.kani.PIN['rustc_version'],'cbmc':s.kani.PIN['cbmc_version']+' pinned'},
            'metadata':{'target':s.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}},manifest

    def test_complete_miss_and_guard_bodies_have_only_declared_entry_seams(self):
        source,_=s.context();original=s.STORE.joinpath('hylix.rs').read_text()
        impl=s.complete_item(original,'impl FrameRecords {');get=s.complete_item(impl,'fn get<T: HylixValue>')
        selected=s.complete_item(source,'fn selected_get_in<T: HylixValue>')
        selected=selected.replace('fn selected_get_in<T: HylixValue>(&self, block: Block, storage:&dyn Storage)','fn get<T: HylixValue>(&self, block: Block)')
        self.assertEqual(selected.replace('load(storage, block).map_err(failure)?','with_storage_read(|storage| load(storage, block)).map_err(failure)?'),get)
        actual=s.complete_item(source,'pub fn selected_write_in<')
        restored=actual.replace('pub fn selected_write_in<','pub fn write<').replace('    storage: &dyn Storage,\n','').replace('.selected_get_in::<M::HylixData>(record.block,storage)?','.get::<M::HylixData>(record.block)?')
        self.assertEqual(restored,s.complete_item(original,"pub fn write<'a, M:"))
        self.assertIn(s.complete_item(original,'pub struct Write<'),source)
        self.assertIn(s.complete_item(original,'impl<T: HylixValue, RecordValue: HylixValue> DerefMut for Write<'),source)
        self.assertNotIn('physical containment outside supplied conversion seam',source)

    def test_source_control_mutates_only_actual_dirty_publication(self):
        original=s.staged('guard')[0]['main.rs'];changed=s.body_files()['main.rs']
        self.assertEqual(changed,original.replace(b'    entry.dirty.set(true);',b'    entry.dirty.set(false);'))
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            for n,data in s.body_files().items():(output/n).write_bytes(data)
            s.run_receipt.verify_staged(output,{n:s.kani.sha(output/n) for n in s.body_files()})
            with self.assertRaisesRegex(RuntimeError,'exact selected source changed'):s.verify_stage(output,'guard')

    def test_every_declared_assertion_cover_and_helper_is_required_reachable(self):
        for suite in s.SUITES:
            report,manifest=self.report(suite);code=1 if suite in s.NEGATIVES else 0;s.validate_report(report,suite,code,manifest)
            checks=report['verification_results']['results'][0]['checks']
            for i in range(len(checks)):
                bad=copy.deepcopy(report);del bad['verification_results']['results'][0]['checks'][i]
                with self.assertRaises(RuntimeError):s.validate_report(bad,suite,code,manifest)
                bad=copy.deepcopy(report);bad['verification_results']['results'][0]['checks'][i]['status']='Unreachable'
                with self.assertRaises(RuntimeError):s.validate_report(bad,suite,code,manifest)
        manifest=tomllib.loads(s.MANIFEST.read_text())
        helpers=manifest['suites']['store-dirty-flush'][s.kani.EXPECTED_HARNESSES['store-dirty-flush'].copy().pop()]
        self.assertIn('store-dirty/kani/support.rs::flush_after_guard',helpers)

    def test_semantic_negative_cannot_fail_at_another_location(self):
        report,manifest=self.report('decode-negative');check=next(c for c in report['verification_results']['results'][0]['checks'] if c['status']=='Failure')
        check['location']['line']=str(int(check['location']['line'])+1)
        with self.assertRaises(RuntimeError):s.validate_report(report,'decode-negative',1,manifest)

    def test_only_flush_harness_selects_flush_assertions(self):
        obligations = s.kani.kani_obligations
        support = s.PROOFS / 'kani/support.rs'
        # A runtime flag in the common helper caused Kani to emit both
        # authored flush assertions as unreachable even for guard-only runs.
        def selects_flush(path, function):
            return any(token.text == 'flush_after_guard'
                       for token in obligations.function_tokens(path.read_text(), function))

        self.assertFalse(selects_flush(support, 'guard_miss'))
        flush_checks = obligations.source_obligations(support, 'flush_after_guard')
        self.assertEqual(len(flush_checks), 2)
        for suite, (filename, name) in s.SUITES.items():
            with self.subTest(suite=suite):
                self.assertEqual(selects_flush(support.parent / filename, name), suite == 'flush')
                if suite == 'flush':
                    continue
                report, manifest = self.report(suite)
                checks = report['verification_results']['results'][0]['checks']
                checks.extend(item.check('Unreachable') for item in flush_checks)
                with self.assertRaisesRegex(RuntimeError, 'emitted authored assertion is not registered'):
                    s.validate_report(report, suite, int(suite in s.NEGATIVES), manifest)

    def test_identical_staged_symlink_is_rejected(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);s.stage(output,'guard');p=output/'main.rs';q=output/'copy.rs';p.rename(q);p.symlink_to(q)
            with self.assertRaises(RuntimeError):s.verify_stage(output,'guard')

    def test_clean_source_is_held_through_tool_authentication(self):
        first={'factory':'a','sdk':'s','factory_status':'','sdk_status':''}
        with patch.object(s.run_receipt,'checkout',side_effect=[first,{**first,'factory':'b'}]),patch.object(s.kani.kani_install,'capture',return_value={}),patch.object(s,'directory') as allocate:
            with self.assertRaisesRegex(RuntimeError,'checkout changed during authentication'):s.run('guard')
            allocate.assert_not_called()

    def test_native_sources_relocate_only_three_sdk_dependencies(self):
        original=(s.NATIVE/'Cargo.toml').read_text();actual=s.native_staged()['Cargo.toml'].decode()
        self.assertEqual(original.count('../../../../cdk-rsx/'),3)
        self.assertEqual(actual.replace(str(s.ROOT/'cdk-rsx')+'/', '../../../../cdk-rsx/'),original)
        self.assertNotIn('kani::',s.native_staged()['main.rs'].decode())

    def test_run_environment_has_no_ambient_flags(self):
        with patch.object(s.kani,'environment',return_value={}),patch.dict(s.os.environ,{'RUSTFLAGS':'--untrusted','LD_PRELOAD':'/untrusted','CARGO_HOME':'/untrusted'}):env=s.recorded_environment()
        self.assertNotIn('LD_PRELOAD',env);self.assertEqual(env['CARGO_HOME'],str(s.kani.TEMP/'store-dirty-kani-cargo-home'))
        self.assertNotIn('--untrusted',env.values());self.assertEqual(env['CARGO_NET_OFFLINE'],'true')

if __name__=='__main__':unittest.main()
