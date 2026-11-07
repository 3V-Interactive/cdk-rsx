from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import unittest
import hylix_histories as subject


class HylixGraphAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self,suite):
        manifest=subject.manifest()
        rows=subject.kani.kani_obligations.required('hylix-histories-'+suite,subject.SUITES[suite][1],manifest=manifest)
        negative=suite in subject.NEGATIVES;results=[]
        for name,items in rows.items():
            checks=[item.check() for item in items]
            if negative:next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status']='Failure'
            results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
        return {'tools':{'kani':subject.kani.PIN['version'],'rustc':subject.kani.PIN['rustc_version'],'cbmc':subject.kani.PIN['cbmc_version']+' pinned'},
            'metadata':{'target':subject.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,
            'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}},manifest

    def test_all_selected_actual_source_bodies_and_layouts_remain(self):
        body,fragments=subject.selected_arena();source=subject.ARENA.read_text()
        for marker in subject.DECLARATIONS+subject.METHODS:
            original=subject.complete_item(source,marker)
            self.assertIn(original,body)
            self.assertEqual(fragments[marker],subject.hashlib.sha256(original.encode()).hexdigest())
        self.assertIn('DESCRIPTOR_CACHE_ENTRIES: usize = 16;',body)
        self.assertIn('allocator.descriptor_cursor += DESCRIPTOR_BYTES;',body)

    def test_canonical_staging_refuses_resealed_source_mutation(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);files,_=subject.stage(output,'graph');subject.verify_stage(output,'graph')
            path=output/'arena.rs';source=path.read_text()
            self.assertEqual(source.count('after.before = at;'),1)
            path.write_text(source.replace('after.before = at;','after.before = slab.before;'))
            files['arena.rs']=subject.kani.sha(path);subject.run_receipt.verify_staged(output,files)
            with self.assertRaisesRegex(RuntimeError,'canonical source changed'):subject.verify_stage(output,'graph')

    def test_every_source_assertion_and_cover_is_required(self):
        for suite in subject.SUITES:
            report,manifest=self.report(suite);code=int(suite in subject.NEGATIVES)
            subject.validate_report(report,suite,code,manifest)
            for index in range(len(report['verification_results']['results'][0]['checks'])):
                changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite,index=index),self.assertRaises(RuntimeError):subject.validate_report(changed,suite,code,manifest)

    def test_positive_assertions_and_covers_are_reachable(self):
        report,manifest=self.report('graph')
        for index,check in enumerate(report['verification_results']['results'][0]['checks']):
            changed=copy.deepcopy(report);changed['verification_results']['results'][0]['checks'][index]['status']='Unsatisfiable' if check['category']=='cover' else 'Unreachable'
            with self.subTest(index=index),self.assertRaises(RuntimeError):subject.validate_report(changed,'graph',0,manifest)

    def test_negative_is_one_exact_semantic_failure(self):
        report,manifest=self.report('edge-negative')
        for mutation in ('line','safety'):
            changed=copy.deepcopy(report);checks=changed['verification_results']['results'][0]['checks']
            if mutation=='line':next(c for c in checks if c['status']=='Failure')['location']['line']='1'
            else:checks.append({'category':'pointer','status':'Failure','description':'bad pointer'})
            with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):subject.validate_report(changed,'edge-negative',1,manifest)

    def test_one_real_image_and_protected_descriptor_namespace_are_explicit(self):
        source=(subject.PROOFS/'kani/support.rs').read_text()
        self.assertIn('bytes: Box<[u8;8192]>',source)
        self.assertNotIn('Clone for Image',source)
        self.assertNotIn('kani::assume',source)
        self.assertIn('const ISLAND_END:u64=4608;',source)
        self.assertIn('descriptor_cursor:FRESH,descriptor_limit:ISLAND_END',source)
        self.assertIn('base:4608,span:512',source)
        self.assertIn('base:5120,span:512',source)
        self.assertIn('base:5632,span:512',source)
        self.assertIn('not actual WorkingSet',subject.SCOPE)

    def test_full_environment_command_cwd_target_and_budget_are_canonical(self):
        with tempfile.TemporaryDirectory() as name:
            output=Path(name);_,env=subject.proof_environment(output)
            original={'command':subject.proof_command(output,'graph'),'environment':env,'cwd':str(subject.ROOT),
                'manifest_sha256':subject.kani.sha(subject.MANIFEST),'scope':subject.SCOPE,'target':subject.kani.PIN['target'],
                'harness_timeout_seconds':90,'helper_environment':dict(subject.BASE_ENVIRONMENT)}
            subject.validate_proof_declaration(original,output,'graph')
            for mutation in ('cwd','scope','target','env','cap','checks'):
                metadata=copy.deepcopy(original)
                if mutation=='cwd':metadata['cwd']=str(output)
                if mutation=='scope':metadata['scope']='whole allocator'
                if mutation=='target':metadata['target']='other'
                if mutation=='env':metadata['environment']['LD_PRELOAD']='foreign'
                if mutation=='cap':metadata['command'][metadata['command'].index('90s')]='180s'
                if mutation=='checks':metadata['command'].append('--no-default-checks')
                with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):subject.validate_proof_declaration(metadata,output,'graph')

    def test_source_closure_and_dirty_refusal_precede_authentication(self):
        paths=subject.inputs()
        for path in (Path(subject.__file__),subject.MANIFEST,subject.ARENA,subject.LIB,*subject.MEMORY):self.assertIn(path,paths)
        for path in subject.PROOFS.rglob('*'):
            if path.is_file():self.assertIn(path,paths)
        with patch.object(subject.run_receipt,'checkout',side_effect=RuntimeError('dirty checkout')),patch.object(subject.kani.kani_install,'capture') as capture:
            with self.assertRaisesRegex(RuntimeError,'dirty checkout'):subject.run('graph')
            capture.assert_not_called()


if __name__=='__main__':unittest.main()
