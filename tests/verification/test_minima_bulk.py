"""Authored source/dependency/admission tests; synthetic reports prove no runtime."""
from pathlib import Path
from contextlib import nullcontext
import copy
import json
import tempfile
import unittest
from unittest.mock import patch
import minima_bulk as s

class BulkAdmission(unittest.TestCase):
    def report(self,suite):
        s.register()
        rows=s.kani.kani_obligations.required(s.PREFIX+suite,{'proofs::'+s.SUITES[suite]},manifest=s.manifest())
        results=[]
        for harness,obligations in rows.items():
            checks=[{'category':o.category,'description':o.description[0] if o.category=='cover' else ', '.join(o.description),
                'location':{'file':o.file,'line':str(o.line),'column':str(o.column)},'status':'Satisfied' if o.category=='cover' else 'Success'} for o in obligations]
            if suite=='negative':next(c for c in checks if s.NEGATIVE in c['description'])['status']='Failure'
            results.append({'harness_id':harness,'status':'Failure' if suite=='negative' else 'Success','checks':checks})
        negative=suite=='negative'
        return {'tools':{'kani':s.kani.PIN['version'],'rustc':s.kani.PIN['rustc_version'],'cbmc':s.kani.PIN['cbmc_version']+' pinned'},'metadata':{'target':s.kani.PIN['target']},'verification_results':{'summary':{'status':'completed','executed':1,'total_harnesses':1,'successful':0 if negative else 1,'failed':1 if negative else 0},'results':results}}

    def test_complete_bulk_and_clear_source_and_real_geometry_are_unchanged(self):
        actual=s.complete_item(s.lower.minima_owner.PRODUCT.read_text(),'impl<M: Memory> Shared<M>')
        stage=s.files('linear')['main.rs'].decode()
        for anchor in ('fn clear(', 'fn claim_pages('):
            self.assertEqual(s.complete_item(stage,anchor),s.complete_item(actual,anchor))
        for anchor in ('impl PageSink for PageDirectory','impl PageSink for RetainedVec<Page>'):
            self.assertEqual(s.complete_item(stage,anchor),s.complete_item(s.lower.minima_owner.PRODUCT.read_text(),anchor))
        self.assertIn('pub const BLOCK_BYTES: u64 = 65_536;',stage)
        self.assertIn('point-query Memory projection',s.SCOPE)

    def test_all_authored_semantic_obligations_and_covers_are_mandatory(self):
        for suite in s.SUITES:
            r=self.report(suite);code=1 if suite=='negative' else 0
            s.validate_report(r,suite,code)
            for index in range(len(r['verification_results']['results'][0]['checks'])):
                bad=copy.deepcopy(r);del bad['verification_results']['results'][0]['checks'][index]
                with self.assertRaises(RuntimeError):s.validate_report(bad,suite,code)
                bad=copy.deepcopy(r);bad['verification_results']['results'][0]['checks'][index]['status']='Unreachable'
                with self.assertRaises(RuntimeError):s.validate_report(bad,suite,code)

    def test_negative_rejects_wrong_location_or_unrelated_safety_failure(self):
        r=self.report('negative');c=next(c for c in r['verification_results']['results'][0]['checks'] if c['status']=='Failure')
        c['location']['column']=str(int(c['location']['column'])+1)
        with self.assertRaises(RuntimeError):s.validate_report(r,'negative',1)
        r=self.report('negative');r['verification_results']['results'][0]['checks'].append({'category':'pointer_dereference','description':'unrelated safety failure','location':{'file':'compiler','line':'1','column':'1'},'status':'Failure'})
        with self.assertRaises(RuntimeError):s.validate_report(r,'negative',1)

    def test_implicit_unreachable_safety_check_is_retained(self):
        r=self.report('linear');r['verification_results']['results'][0]['checks'].append({'category':'pointer_dereference','description':'forbidden failed-IO path','location':{'file':'compiler','line':'1','column':'1'},'status':'Unreachable'})
        s.validate_report(r,'linear',0)

    def test_precise_shape_permit_rejects_domain_change_or_duplicate_even_rehashed(self):
        admission=s.kani.kani_obligations.proof_admission
        policy=admission.parse_policy(admission.POLICY.read_text());source=(s.PROOFS/'kani/resources.rs').read_text()
        with tempfile.TemporaryDirectory(dir=s.kani.TEMP) as name:
            root=Path(name);path=root/'minima-bulk/kani/resources.rs';path.parent.mkdir(parents=True)
            path.write_text(source);admission.audit_file(path,policy=policy,proof_root=root)
            exact='kani::assume(bytes.len() == 5 * BLOCK_BYTES as usize);'
            for changed in (source.replace(exact,exact.replace('5 *','4 *')),source.replace(exact,exact+'\n'+exact)):
                path.write_text(changed)
                with self.assertRaises(RuntimeError):admission.audit_file(path,policy=policy,proof_root=root)

    def test_every_helper_macro_must_be_in_the_manifest_union(self):
        data=s.manifest();helper='minima-bulk/kani/support.rs::mixed'
        for harnesses in data['suites'].values():
            for selectors in harnesses.values():
                if helper in selectors:selectors.remove(helper)
        with self.assertRaisesRegex(RuntimeError,'lack explicit helper registration'):
            s.kani.kani_obligations.manifest_obligations(data)

    def test_every_source_and_product_pin_is_checked(self):
        original=s.pin()
        for group in ('files','products'):
            for name in original[group]:
                bad=copy.deepcopy(original);bad[group][name]='0'*64
                with patch.object(s,'pin',return_value=bad),self.assertRaises(RuntimeError):s.manifest()

    def test_resealed_actual_fresh_arithmetic_mutation_is_rejected(self):
        expected=s.files('linear');changed=s.control_files()
        self.assertNotEqual(expected,changed)
        self.assertIn(b'let physical = slots.len() as u64;',changed['main.rs'])
        with tempfile.TemporaryDirectory(dir=s.kani.TEMP) as name:
            out=Path(name)
            for n,data in changed.items():(out/n).write_bytes(data)
            s.run_receipt.verify_staged(out,{n:s.kani.sha(out/n) for n in changed})
            with self.assertRaisesRegex(RuntimeError,'canonical stage differs'):s.verify_stage(out,'linear')

    def test_equal_content_stage_symlink_is_rejected(self):
        with tempfile.TemporaryDirectory(dir=s.kani.TEMP) as name:
            out=Path(name)
            for n,data in s.files('linear').items():(out/n).write_bytes(data)
            (out/'copy.rs').write_bytes((out/'main.rs').read_bytes());(out/'main.rs').unlink();(out/'main.rs').symlink_to(out/'copy.rs')
            with self.assertRaises(RuntimeError):s.verify_stage(out,'linear')

    def test_lower_role_requires_positive_proof_and_exact_guard_dependency(self):
        with tempfile.TemporaryDirectory(dir=s.kani.TEMP) as name:
            out=Path(name);guard=out/'guard';proof=out/'proof';guard.mkdir();proof.mkdir()
            law={'guard':{'output':str(guard),'seal':'a'*64},'proof':{'output':str(proof),'seal':'b'*64}}
            good={'suite':'positive','guardProducer':law['guard']}
            with patch.object(s.creusot,'cache_lease',side_effect=lambda:nullcontext()),patch.object(s.byte_lower,'audit') as audit:
                (proof/'inputs.json').write_text(json.dumps(good));self.assertEqual(s.law_audit(law),law);self.assertEqual(audit.call_count,2)
                for bad in ({**good,'suite':'origin'},{**good,'guardProducer':{**law['guard'],'seal':'c'*64}}):
                    (proof/'inputs.json').write_text(json.dumps(bad))
                    with self.assertRaises(RuntimeError):s.law_audit(law)

    def test_closed_environment_and_existing_profile_are_explicit(self):
        with patch.object(s.byte_lower.minima_wrappers,'proof_environment',return_value=({'ONLY':'closed'},{})):
            self.assertEqual(s.environment(Path('/owned')),{'ONLY':'closed','CARGO_HOME':str(s.kani.TEMP/'minima-bulk-kani-cargo-home')})
        self.assertIn('90s',s.command(Path('/owned'),'linear'))
        self.assertFalse(any(x.startswith('--no-') for x in s.command(Path('/owned'),'linear')))
        self.assertIn('#[kani::unwind(40)]',(s.PROOFS/'kani/positive.rs').read_text())
        seen={}
        with patch.dict(s.os.environ,{'CODEX_TOOL_CALL_ID':'changing','RUSTFLAGS':'ambient'},clear=True),patch.object(s.sys,'argv',['minima_bulk.py','native']),patch.object(s.byte_lower,'native',side_effect=lambda:seen.update(s.os.environ)):
            s.main()
        self.assertEqual(seen,s.byte_lower.minima_wrappers.BASE_ENVIRONMENT)

    def test_transitive_law_gate_lexer_and_native_inputs_are_captured(self):
        names={str(p.relative_to(s.ROOT)) for p in s.inputs()}
        for name in ('minima_mapping.py','minima_bytes.py','minima_publication.py','minima_bulk.py','proof_admission.py','proof_admission.toml','rust_source.py','recorded_process.py','native_sdk.py'):
            self.assertIn('verification/tools/'+name,names)
        self.assertIn('verification/proofs/minima-mapping/creusot/image.rs',names)
        self.assertIn('no full Memory/provider',s.SCOPE)

if __name__=='__main__':unittest.main()
