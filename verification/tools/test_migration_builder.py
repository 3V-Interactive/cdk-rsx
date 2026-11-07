from pathlib import Path
import copy
import tempfile
import unittest
from unittest import mock

import migration_builder as m

class BuilderAdmission(unittest.TestCase):
    def stage(self,path,suite='proof'):
        for name,data in m.sources(suite).items():
            p=path/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)

    def test_actual_complete_builder_and_bound_call(self):
        items=m.source_items();text=m.sources('proof')['src/proof.rs'].decode()
        self.assertIn('checked_bounds(fanout, height - 1)',text)
        self.assertIn('checked_build(fanout,height - 1,size,false,next,storage)',text)
        self.assertIn('storage.allocate_node(&node,fanout)',text)
        self.assertIn('fn build<K: HylixValue, V: HylixValue>',items['build'])
        self.assertIn('no physical owner',m.SCOPE)
        self.assertIn('cannot interfere',m.SCOPE)

    def test_original_and_checked_staging_are_independent(self):
        positive=m.sources('proof');negative=m.sources('negative');erasure=m.sources('erasure')
        self.assertEqual(positive['src/lib.rs'],negative['src/lib.rs'])
        self.assertEqual(positive['src/proof.rs'],negative['src/proof.rs'])
        self.assertNotEqual(positive['src/witness.rs'],negative['src/witness.rs'])
        self.assertEqual(positive['src/lib.rs'],erasure['src/lib.rs'])
        self.assertNotEqual(positive['src/proof.rs'],erasure['src/proof.rs'])

    def test_resealed_source_mutation_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder);self.stage(path)
            p=path/'src/lib.rs';p.write_bytes(p.read_bytes().replace(b'storage.allocate_node(&node,fanout)',b'0u64'))
            with self.assertRaisesRegex(RuntimeError,'canonical stage changed'):m.verify_stage(path,'proof')

    def test_same_byte_symlink_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder);self.stage(path)
            p=path/'src/proof.rs';target=path/'identical.rs';p.rename(target);p.symlink_to(target)
            with self.assertRaisesRegex(RuntimeError,'canonical stage changed'):m.verify_stage(path,'proof')

    def test_original_declaration_captures_full_environment(self):
        path=Path('/tmp/builder-admission-example');data=m.declaration('proof',path)
        m.verify_declaration(data,'proof',path)
        for key,value in [('environment',dict(data['environment'],RUSTFLAGS='--cfg false')),('cwd','/tmp/elsewhere'),('execution_profile',dict(data['execution_profile'],why3_seconds=90.0))]:
            wrong=copy.deepcopy(data);wrong[key]=value
            with self.assertRaisesRegex(RuntimeError,'canonical invocation changed'):m.verify_declaration(wrong,'proof',path)

    def test_actual_process_rejects_boolean_exit_and_timeout(self):
        path=Path('/tmp/builder-admission-example');data=m.declaration('proof',path)
        record={key:data[key] for key in ('command','cwd','environment')};record.update(timeout=None,returncode=0)
        self.assertEqual(m.verify_process(record,'run','proof',path),0)
        for key,value in [('returncode',True),('timeout',900),('command',['true'])]:
            wrong=copy.deepcopy(record);wrong[key]=value
            with self.assertRaisesRegex(RuntimeError,'canonical actual process changed'):m.verify_process(wrong,'run','proof',path)

    def test_source_inventory_has_builder_and_concrete_refinements(self):
        expected=m.EXPECTED
        self.assertEqual(expected['proof/checked_build/proof.json'],"vc_checked_build_S'0")
        self.assertEqual(expected['proof/checked_sizes/proof.json'],'vc_checked_sizes')
        self.assertEqual(expected['proof/witness/impl_Storage_for_WitnessStorage/allocate_node__refines/proof.json'],'refines')
        self.assertIn('proof/witness/reachable_different_shapes/proof.json',expected)

    def test_unchecked_proof_helper_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)
            for p in m.PROOFS.iterdir():(path/p.name).write_bytes(p.read_bytes())
            p=path/'model.rs';p.write_text(p.read_text()+'\n#[trusted] fn skipped(){}\n')
            with mock.patch.object(m,'PROOFS',path),self.assertRaisesRegex(RuntimeError,'unchecked helper'):m.audit_source()

if __name__=='__main__':unittest.main()
