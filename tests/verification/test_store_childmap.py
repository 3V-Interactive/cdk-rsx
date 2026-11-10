"""Admission checks for the source-bound ChildMap metadata contract."""
from pathlib import Path
import contextlib,io,json,tempfile,unittest
from unittest.mock import patch
import checkpoint_seal,store_childmap as s

class ChildMapAdmission(unittest.TestCase):
    def test_actual_bodies_normalize_only_declared_signatures_and_type_argument(self):
        impl=s.complete_item(s.SOURCE.read_text(),'impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K, M>')
        for name in ('take_first','clear'):
            original=s.complete_item(impl,'    pub fn '+name)
            body=original[original.index('{'):]
            checked=s.selected(name);actual=checked[checked.index('{'):]
            self.assertEqual(actual.replace('scope.cx.detach','scope.cx.detach::<M>'),body)
        source=s.staged('positive')['src/lib.rs'].decode()
        self.assertEqual(source.count('#[trusted]'),2)
        self.assertIn('#[erasure(Self::clear_source)]',source)
        self.assertIn('#[erasure(Self::take_first_source)]',source)
        self.assertIn('count += 1;',source)

    def test_canonically_resealed_raw_and_checked_mutation_is_rejected(self):
        expected=s.staged('positive');changed=s.source_files()
        self.assertEqual(changed['src/lib.rs'],expected['src/lib.rs'].replace(b'count += 1;',b'count += 2;'))
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            for n,data in changed.items():p=output/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
            s.run_receipt.verify_staged(output,{n:s.kani.sha(output/n) for n in changed})
            with self.assertRaisesRegex(RuntimeError,'canonical selected source differs'):s.verify_stage(output,'positive')

    def test_erasure_control_changes_checked_body_only(self):
        a=s.staged('positive')['src/lib.rs'];b=s.staged('erasure')['src/lib.rs']
        self.assertEqual(a.count(b'count += 1;'),2)
        self.assertEqual(b.count(b'count += 1;'),1)
        self.assertEqual(b.count(b'count += 2;'),1)
        self.assertEqual(b.replace(b'count += 2;',b'count += 1;'),a)

    def test_selected_source_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name)
            for n,data in s.staged('positive').items():p=output/n;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
            source=output/'src/lib.rs';original=source.with_suffix('.original');source.rename(original);source.symlink_to(original)
            with self.assertRaisesRegex(RuntimeError,'canonical selected source differs'):s.verify_stage(output,'positive')

    def test_source_auditor_rejects_resealed_claim_and_inventory_drift(self):
        checkout={'factory':'a'*40,'sdk':'b'*40,'factory_status':'','sdk_status':''}
        with tempfile.TemporaryDirectory(dir=s.kani.TEMP,prefix='childmap-test-') as name,patch.object(s.kani,'TEMP',Path(name)),patch.object(s.run_receipt,'checkout',return_value=checkout),contextlib.redirect_stdout(io.StringIO()):
            output,seal=s.source_control();s.audit(output,seal)
            original=json.loads((output/'inputs.json').read_text())
            for field,value in (('control','other mutation'),('scope','whole physical Store proved'),('sources',{})):
                changed={**original,field:value};(output/'inputs.json').write_text(json.dumps(changed))
                (output/checkpoint_seal.NAME).unlink()
                seal=checkpoint_seal.capture(output,kind='store-childmap-source',qualification={'status':'EXPECTED_CANONICAL_SOURCE_REJECTION'})
                with self.assertRaisesRegex(RuntimeError,'complete source/profile declaration drift'):s.audit(output,seal)

    def test_process_environment_and_exit_are_bound(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);command=['immutable-tool','argument'];env={'A':'B'}
            record={'command':command,'returncode':0,'capped':False,'timeout_seconds':3,'cwd':str(output),'environment':env}
            (output/'probe-process.json').write_text(json.dumps(record))
            self.assertEqual(s.process_record(output,'probe',command,3,env),0)
            for field,value in (('environment',{'A':'C'}),('capped',True),('command',['other'])):
                (output/'probe-process.json').write_text(json.dumps({**record,field:value}))
                with self.assertRaises(RuntimeError):s.process_record(output,'probe',command,3,env)

    def test_negative_keeps_all_real_roots_and_adds_only_its_false_caller(self):
        positive=s.expected_goals('positive');negative=s.expected_goals('negative')
        self.assertEqual(len(positive),8)
        self.assertEqual({k:v for k,v in negative.items() if k!='negative_clear_count/proof.json'},positive)
        self.assertEqual(negative['negative_clear_count/proof.json'],'vc_negative_clear_count')
        self.assertIn('impl_ChildMap/clear/proof.json',positive)

    def test_native_sources_relocate_only_two_declared_dependency_anchors(self):
        original=(s.NATIVE/'Cargo.toml').read_text();actual=s.native_staged()['Cargo.toml'].decode()
        self.assertEqual(original.count('../../../../cdk-rsx/'),2)
        self.assertEqual(actual.replace(str(s.ROOT/'cdk-rsx')+'/', '../../../../cdk-rsx/'),original)
        self.assertNotIn('kani::',s.native_staged()['main.rs'].decode())

if __name__=='__main__':unittest.main()
