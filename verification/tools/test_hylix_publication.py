"""Hylix source binding, complete obligations and independent negative controls."""
import copy
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch
import kani
import hylix_publication as hylix


def manifest(): return tomllib.loads(hylix.MANIFEST.read_text())


def report(key):
    negative=key in kani.NEGATIVE_CONTROLS
    names=kani.EXPECTED_HARNESSES[key]
    obligations=kani.kani_obligations.required(key,names,manifest=manifest())
    results=[]
    for name in sorted(names):
        checks=[item.check() for item in obligations[name]]
        if negative:
            for item in checks:
                if item['description'].strip('"')==kani.NEGATIVE_CONTROLS[key]: item['status']='Failure'
        results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
    return {'tools':{'kani':kani.PIN['version'],'rustc':kani.PIN['rustc_version'],
                    'cbmc':kani.PIN['cbmc_version']+' (synthetic fixture)'},
            'metadata':{'target':kani.PIN['target']},
            'verification_results':{'summary':{'status':'completed','executed':len(names),
                'total_harnesses':len(names),'successful':0 if negative else len(names),
                'failed':len(names) if negative else 0},'results':results}}


def validate(data,key,code): return kani.validate_report(data,key,code,manifest=manifest())


class HylixPublication(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(kani.NEGATIVE_CONTROLS))
        hylix.register()

    def test_full_actual_source_prefixes_and_complete_storage_fragments(self):
        for suite in (*hylix.SUITES,'native'):
            with self.subTest(suite=suite),tempfile.TemporaryDirectory() as temporary:
                output=Path(temporary);files,fragments=hylix.stage(output,suite)
                for source,target in ((hylix.WORKING,'working_set.rs'),(hylix.CONTEXT,'context.rs')):
                    original=source.read_bytes()
                    self.assertEqual((output/target).read_bytes()[:len(original)],original)
                self.assertEqual((output/'memory.rs').read_bytes(),hylix.COMPONENTS[0].read_bytes())
                for source in hylix.COMPONENTS[1:]:
                    self.assertEqual((output/'memory'/source.name).read_bytes(),source.read_bytes())
                for marker in hylix.STORAGE_ITEMS:
                    item=hylix.complete_item(hylix.ARENA.read_text(),marker)
                    self.assertIn(item,(output/'storage.rs').read_text())
                    self.assertEqual(fragments[marker],hylix.hashlib.sha256(item.encode()).hexdigest())
                self.assertEqual(files,{name:kani.sha(output/name) for name in files})

    def test_missing_or_ambiguous_source_fragment_is_refused(self):
        original=hylix.ARENA.read_text()
        item=hylix.complete_item(original,'pub trait Storage {')
        for changed in (original.replace('pub trait Storage {','pub trait Removed {'),original+'\n'+item):
            with tempfile.TemporaryDirectory() as temporary:
                source=Path(temporary)/'arena.rs';source.write_text(changed)
                with patch.object(hylix,'ARENA',source),self.assertRaises(RuntimeError):hylix.storage_source()

    def test_complete_semantic_and_cover_inventory_required(self):
        for suite in hylix.SUITES:
            key='hylix-publication-'+suite;original=report(key);code=int(suite in hylix.NEGATIVES)
            validate(original,key,code)
            for ri,result in enumerate(original['verification_results']['results']):
                for ci in range(len(result['checks'])):
                    changed=copy.deepcopy(original)
                    changed['verification_results']['results'][ri]['checks'].pop(ci)
                    with self.subTest(suite=suite,check=ci),self.assertRaises(RuntimeError):
                        validate(changed,key,code)

    def test_unreachable_assertion_and_unsatisfied_cover_refused(self):
        for suite in ('context','dirty'):
            key='hylix-publication-'+suite;original=report(key)
            for ri,result in enumerate(original['verification_results']['results']):
                for ci in range(len(result['checks'])):
                    changed=copy.deepcopy(original)
                    check=changed['verification_results']['results'][ri]['checks'][ci]
                    check['status']='Unreachable' if check['category']=='assertion' else 'Unsatisfiable'
                    with self.subTest(suite=suite,check=ci),self.assertRaises(RuntimeError):
                        validate(changed,key,0)

    def test_only_the_exact_designated_negative_can_fail(self):
        for suite in hylix.NEGATIVES:
            key='hylix-publication-'+suite;original=report(key)
            for mode in ('unrelated','extra','missing'):
                changed=copy.deepcopy(original)
                checks=changed['verification_results']['results'][0]['checks']
                fault=next(c for c in checks if c['status']=='Failure')
                if mode=='unrelated':fault['description']='other failure'
                elif mode=='extra':checks.append({**fault,'description':'unrelated safety fault'})
                else:fault['status']='Success'
                with self.subTest(suite=suite,mode=mode),self.assertRaises(RuntimeError):
                    validate(changed,key,1)

    def test_dirty_factory_refused_before_tools_or_staging(self):
        with patch.object(hylix.run_receipt,'checkout',side_effect=RuntimeError('dirty factory')), \
             patch.object(kani.kani_install,'capture') as capture,patch.object(hylix,'stage') as stage:
            with self.assertRaisesRegex(RuntimeError,'dirty factory'):hylix.run('context',90)
            capture.assert_not_called();stage.assert_not_called()
        with patch.object(hylix.run_receipt,'checkout',side_effect=RuntimeError('dirty factory')), \
             patch.object(hylix.native_witness,'compiler_identity') as compiler:
            with self.assertRaisesRegex(RuntimeError,'dirty factory'):hylix.native()
            compiler.assert_not_called()

    def test_local_manifest_is_explicit_and_source_bound(self):
        current=kani.kani_obligations.MANIFEST
        hylix.register()
        self.assertEqual(kani.kani_obligations.MANIFEST,current)
        before=hylix.snapshot()
        self.assertEqual(hylix.local_manifest(before),manifest())
        before[str(hylix.MANIFEST.relative_to(hylix.ROOT))]='0'*64
        with self.assertRaisesRegex(RuntimeError,'manifest changed'):hylix.local_manifest(before)
        key='hylix-publication-context'
        with self.assertRaisesRegex(RuntimeError,'no qualified source inventory'):
            kani.validate_report(report(key),key,0)

    def test_input_closure_captures_whole_sdk_and_authored_helper_sources(self):
        inputs=hylix.inputs()
        for source in (*hylix.COMPONENTS,hylix.WORKING,hylix.CONTEXT,hylix.ARENA,hylix.NATIVE,
                       hylix.MANIFEST,Path(hylix.__file__),Path(kani.__file__),Path(hylix.run_receipt.__file__)):
            self.assertIn(source,inputs)
        self.assertTrue(set(hylix.PROOFS.glob('*.rs'))<=set(inputs))
        self.assertEqual(kani.result_status('hylix-publication-cold-research'),'EXPERIMENTAL_UNQUALIFIED')


if __name__=='__main__':unittest.main()
