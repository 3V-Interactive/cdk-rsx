"""Synthetic source-derived report fixtures exercise the actual admission gate."""
from contextlib import ExitStack
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import slab_embedding_native as native


def synthetic_report(suite,inventories):
    kani=native.kani
    if suite in native.WORDS:
        names=native.WORDS[suite][1];manifest=inventories.words.data
        kani.EXPECTED_HARNESSES[suite]=names
        if suite in native.NEGATIVES:kani.NEGATIVE_CONTROLS[suite]=native.NEGATIVES[suite]
    elif suite==native.GEOMETRY:
        names=native.slab_chain.SUITES[suite][1];manifest=inventories.geometry.data
        kani.EXPECTED_HARNESSES[suite]=names
    else:names=kani.EXPECTED_HARNESSES[suite];manifest=inventories.links.data
    required=kani.kani_obligations.required(suite,names,manifest=manifest)
    negative=suite.endswith('-negative')
    results=[]
    for name in sorted(names):
        checks=[item.check() for item in required[name]]
        if negative:
            for item in checks:
                if item['description'].strip('"')==kani.NEGATIVE_CONTROLS[suite]:item['status']='Failure'
        results.append({'harness_id':name,'status':'Failure' if negative else 'Success','checks':checks})
    return {'tools':{'kani':kani.PIN['version'],'rustc':kani.PIN['rustc_version'],
        'cbmc':kani.PIN['cbmc_version']+' (synthetic source fixture)'},'metadata':{'target':kani.PIN['target']},
        'verification_results':{'summary':{'status':'completed','executed':len(names),'total_harnesses':len(names),
            'successful':0 if negative else len(names),'failed':len(names) if negative else 0},'results':results}}


class SlabImportAdmission(unittest.TestCase):
    def setUp(self):
        self.stack=ExitStack();self.addCleanup(self.stack.close)
        temp=Path(self.stack.enter_context(tempfile.TemporaryDirectory(dir=native.kani.TEMP)))
        self.stack.enter_context(patch.object(native.kani,'TEMP',temp))
        self.stack.enter_context(patch.dict(native.kani.EXPECTED_HARNESSES))
        self.stack.enter_context(patch.dict(native.kani.NEGATIVE_CONTROLS))
        self.checkout={'factory':'synthetic factory','sdk':'synthetic sdk','factory_status':'','sdk_status':''}
        self.stack.enter_context(patch.object(native.run_receipt,'checkout',return_value=self.checkout))
        self.tool={'synthetic':'installed tool authentication is mocked'}
        self.auth=self.stack.enter_context(patch.object(native.kani.kani_install,'verify'))
        self.before={str(p.relative_to(native.ROOT)):native.kani.sha(p) for p in native.inputs()}
        self.inventory=native.capture_manifests(self.before)
        self.records={}
        for suite in native.SUITES:
            output=temp/'runs'/suite;output.mkdir(parents=True)
            staged,_,_=native.staging(suite)
            for name,value in staged.items():(output/name).write_bytes(value)
            sources={str(p.relative_to(native.ROOT)):native.kani.sha(p) for p in native.producer_paths(suite)}
            hashes={name:native.kani.sha(output/name) for name in staged}
            meta=native.expected_metadata(suite,self.checkout,self.tool,hashes,sources)
            (output/'inputs.json').write_text(json.dumps(meta))
            (output/'run.log').write_text('')
            (output/'result.json').write_text(json.dumps(synthetic_report(suite,self.inventory)))
            self.records[suite]=native.record(output,suite,int(suite.endswith('-negative')))

    def verify(self,records=None):
        native.verify(self.records if records is None else records,self.before,self.checkout,self.tool,self.inventory)

    def reseal(self,suite,name):
        entry=self.records[suite];entry['hashes'][name]=native.kani.sha(Path(entry['output'])/name)

    def test_complete_closed_family_uses_real_report_and_original_obligations(self):
        self.verify();self.auth.assert_called_once_with(self.tool,native.kani.TEMP)

    def test_missing_extra_duplicate_or_subclass_family_is_refused(self):
        missing=dict(self.records);missing.pop(native.SUITES[-1])
        extra=dict(self.records);extra['extra']=next(iter(extra.values()))
        class Subclass(dict):pass
        for records in (missing,extra,list(self.records.items()),Subclass(self.records)):
            with self.assertRaisesRegex(RuntimeError,'family'):self.verify(records)

    def test_resealed_metadata_still_requires_correct_current_protocol_and_sources(self):
        suite=native.GEOMETRY;p=Path(self.records[suite]['output'])/'inputs.json';original=p.read_bytes()
        for mutation in ('sdk_status','factory_status','source','old-schema','duplicate'):
            meta=json.loads(original)
            if mutation in ('sdk_status','factory_status'):meta[mutation]=' M source'
            elif mutation=='source':meta['sources'][next(iter(meta['sources']))]='0'*64
            elif mutation=='old-schema':meta['sdkStatus']=meta.pop('sdk_status')
            raw=json.dumps(meta)
            if mutation=='duplicate':raw=raw[:-1]+',"sdk_status":""}'
            p.write_text(raw);self.reseal(suite,'inputs.json')
            with self.assertRaises(RuntimeError):self.verify()
            p.write_bytes(original);self.reseal(suite,'inputs.json')

    def test_resealed_staging_must_match_exact_sdk_and_main_bytes(self):
        for suite,name in (('slab-links','transient.rs'),(native.GEOMETRY,'main.rs'),('slab-embedding-words','main.rs')):
            p=Path(self.records[suite]['output'])/name;original=p.read_bytes()
            p.write_bytes(original+b'\n// changed compiled source\n');self.reseal(suite,name)
            with self.assertRaisesRegex(RuntimeError,'stage differs'):self.verify()
            p.write_bytes(original);self.reseal(suite,name)

    def test_artifact_hashes_and_symlinks_are_not_relearned(self):
        suite='slab-embedding-words';p=Path(self.records[suite]['output'])/'result.json';original=p.read_bytes()
        p.write_bytes(original+b' ')
        with self.assertRaisesRegex(RuntimeError,'Changed slab native artifact'):self.verify()
        p.write_bytes(original)
        target=p.with_name('same-result.json');p.rename(target);p.symlink_to(target)
        with self.assertRaisesRegex(RuntimeError,'Changed slab native artifact'):self.verify()

    def test_resealed_green_report_cannot_omit_a_source_obligation_or_cover(self):
        suite='slab-embedding-words';p=Path(self.records[suite]['output'])/'result.json';original=p.read_bytes()
        for category in ('assertion','cover'):
            report=json.loads(original);checks=report['verification_results']['results'][0]['checks']
            checks.remove(next(c for c in checks if c['category']==category))
            p.write_text(json.dumps(report));self.reseal(suite,'result.json')
            with self.assertRaisesRegex(RuntimeError,'required'):self.verify()
            p.write_bytes(original);self.reseal(suite,'result.json')

    def test_resealed_diagnostics_and_negative_false_assertion_identity_stay_strict(self):
        suite='slab-embedding-word-read-negative';directory=Path(self.records[suite]['output'])
        log=directory/'run.log';log.write_text('error: unrelated tool failure\n');self.reseal(suite,'run.log')
        with self.assertRaises(RuntimeError):self.verify()
        log.write_text('');self.reseal(suite,'run.log')
        result=directory/'result.json';data=json.loads(result.read_text())
        failure=next(c for c in data['verification_results']['results'][0]['checks'] if c['status']=='Failure')
        failure['description']='unrelated false assertion';result.write_text(json.dumps(data));self.reseal(suite,'result.json')
        with self.assertRaises(RuntimeError):self.verify()


    def test_copied_negative_marker_at_wrong_site_cannot_replace_the_true_failure(self):
        for suite in native.NEGATIVES:
            with self.subTest(suite=suite):
                p=Path(self.records[suite]['output'])/'result.json'
                original=p.read_bytes();data=json.loads(original)
                checks=data['verification_results']['results'][0]['checks']
                designated=next(c for c in checks if c['status']=='Failure')
                designated['status']='Success'
                copied=copy.deepcopy(designated);copied['status']='Failure'
                copied['location']['line']=str(int(copied['location']['line'])+1)
                checks.append(copied);p.write_text(json.dumps(data));self.reseal(suite,'result.json')
                with self.assertRaisesRegex(RuntimeError,'unique authored source marker'):self.verify()
                p.write_bytes(original);self.reseal(suite,'result.json')

    def test_all_retained_manifests_are_parsed_once_and_bound_before_authentication(self):
        retained=(self.inventory.words,self.inventory.geometry,self.inventory.links)
        parse=native.tomllib.loads
        def no_reparse(text):
            if text in {entry.raw.decode('utf-8') for entry in retained}:
                raise AssertionError('must reuse retained native manifest parse')
            return parse(text)
        with patch.object(native.tomllib,'loads',side_effect=no_reparse):
            self.verify();self.verify()
        for number,entry in enumerate(retained):
            with self.subTest(manifest=entry.path.name):
                temp=Path(next(iter(self.records.values()))['output'])/('manifest-'+str(number)+'.toml')
                raw=entry.raw;temp.write_bytes(raw)
                expected={str(temp.relative_to(native.ROOT)):native.hashlib.sha256(raw).hexdigest()}
                def race(text):
                    temp.write_bytes(raw+b'\n# concurrent modification\n')
                    return parse(text)
                self.auth.reset_mock()
                with patch.object(native.tomllib,'loads',side_effect=race):
                    with self.assertRaisesRegex(RuntimeError,'retained-byte/source binding'):
                        native.capture_manifest(temp,expected)
                with self.assertRaisesRegex(RuntimeError,'captured source bytes'):
                    native.capture_manifest(temp,expected)
                self.auth.assert_not_called()
                entry.data['files']['invented']='0'*64
                with self.assertRaisesRegex(RuntimeError,'Retained parsed'):self.verify()
                del entry.data['files']['invented']


if __name__=='__main__':unittest.main()
