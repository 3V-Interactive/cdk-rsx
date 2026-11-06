"""Fail-closed source/obligation and native/model handoff tests."""
from pathlib import Path
from unittest.mock import patch
from contextlib import ExitStack
from tempfile import TemporaryDirectory
import copy
import hashlib
import json
import unittest

import bin_live_count
import global_bins
import kani
import verus
from test_kani import report as native_report


def report(negative=None):
    names = set(global_bins.PROOFS) | ({global_bins.NEGATIVES[negative][0]} if negative else set())
    return {'verus': {'profile':'release','version':verus.PIN['version'],'commit':verus.PIN['revision'],
        'platform':{'os':'linux','arch':'x86_64'},
        'toolchain':verus.PIN['rust_toolchain']+' (overridden by environment variable RUSTUP_TOOLCHAIN)'},
        'verification-results':{'is-verifying-entire-crate':True,'encountered-vir-error':False,
            'success':not bool(negative),'encountered-error':bool(negative),
            'verified':len(global_bins.PROOFS),'errors':1 if negative else 0},
        'func-details':{'global_bins::'+name:{'failed_proof_notes':[]} for name in names}}


class GlobalBinAdmission(unittest.TestCase):
    def test_each_omitted_local_theorem_is_rejected_even_with_green_summary(self):
        for name in global_bins.PROOFS:
            value=report();del value['func-details']['global_bins::'+name]
            with self.subTest(name=name),self.assertRaisesRegex(RuntimeError,'Missing local'):
                global_bins.validate_model(value,0)

    def test_incomplete_changed_counts_and_failed_notes_are_rejected(self):
        for mutation in ('partial','bool-counter','missing-obligation','failed-note'):
            value=report()
            if mutation=='partial':value['verification-results']['is-verifying-entire-crate']=False
            elif mutation=='bool-counter':value['verification-results']['verified']=True
            elif mutation=='missing-obligation':value['verification-results']['verified']-=1
            else:value['func-details']['global_bins::'+global_bins.PROOFS[0]]['failed_proof_notes']=['failed']
            with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):global_bins.validate_model(value,0)

    def test_source_inventory_matches_every_actual_proof_declaration(self):
        global_bins.audit(global_bins.PROOF.read_text())
        source=global_bins.PROOF.read_text().replace('pub proof fn '+global_bins.PROOFS[-1]+'(',
            'pub proof fn unchecked_replacement(')
        with self.assertRaisesRegex(RuntimeError,'inventory'):global_bins.audit(source)

    def test_source_model_contract_change_requires_review(self):
        with patch.object(kani,'sha',return_value='0'*64):
            with self.assertRaisesRegex(RuntimeError,'postconditions changed'):global_bins.audit(global_bins.PROOF.read_text())

    def test_unchecked_assumption_is_refused(self):
        source=global_bins.PROOF.read_text().replace('pub proof fn empty_bins','// assume(false);\npub proof fn empty_bins')
        with self.assertRaisesRegex(RuntimeError,'Unchecked'):global_bins.audit(source)

    def test_release_fragment_retains_added_source_instructions_and_rejects_anchors(self):
        source=(kani.PLATFORM/'transient.rs').read_bytes()
        original=b'            (*page).live_spans -= 1;'
        extra=b'            (*page).band = 1;\n'
        wrapper,metadata=bin_live_count.stage(source.replace(original,extra+original))
        self.assertIn(extra+original,wrapper)
        with self.assertRaises(RuntimeError):bin_live_count.stage(source.replace(original,original+b'\n'+original))
        with self.assertRaises(RuntimeError):bin_live_count.stage(source.replace(b'    unsafe fn rebin_page(',b'    unsafe fn changed_rebin('))

    def test_both_actual_policies_require_the_same_shared_contract_clauses(self):
        names=kani.EXPECTED_HARNESSES['buddy-bins']
        self.assertEqual(len(names),6)
        obligations=kani.kani_obligations.required('buddy-bins',names)
        for operation in ('link','unlink','rebin'):
            hinted='transient::proofs::page_'+operation+'_exact_local_contract'
            ordinary='transient::proofs::page_'+operation+'_heap'
            self.assertIn(ordinary,names)
            self.assertEqual(set(obligations[hinted]),set(obligations[ordinary]))
        history=bin_live_count.EXPECTED['buddy-live-count']
        proof=kani.kani_obligations.required('buddy-live-count',history)
        self.assertEqual(set(proof['transient::proofs::actual_three_page_bin_history']),
            set(proof['transient::proofs::actual_three_page_heap_history']))

    def test_exact_negative_identity_is_required(self):
        from tempfile import TemporaryDirectory
        with TemporaryDirectory(dir=kani.TEMP) as directory:
            source=Path(directory)/'global_bins.rs'
            for negative,(name,body,assertion) in global_bins.NEGATIVES.items():
                source.write_text(body);line=body.splitlines().index(assertion)+1
                stderr=f'error: assertion failed\n --> {source}:{line}:5\n{assertion}\nerror: aborting due to 1 previous error\n'
                global_bins.validate_negative(stderr,source,negative)
                with self.assertRaises(RuntimeError):global_bins.validate_negative(stderr.replace(str(source),'wrong.rs'),source,negative)
                with self.assertRaises(RuntimeError):global_bins.validate_negative(stderr.replace('assertion failed','precondition not satisfied'),source,negative)
                global_bins.validate_model(report(negative),1,negative)

    def test_missing_native_producer_is_rejected_before_consumption(self):
        with self.assertRaisesRegex(RuntimeError,'Missing source'):
            global_bins.verify_producers({}, {}, [], {}, '', '')


class NativeProducerProvenance(unittest.TestCase):
    """Complete synthetic reports exercise the real consumer, without a solver.

    Only installed-tool authentication is mocked; all artifact hashes, exact
    SDK staging, source inventories and per-harness report checks remain real.
    """
    def setUp(self):
        self.stack=ExitStack();self.addCleanup(self.stack.close)
        temp=Path(self.stack.enter_context(TemporaryDirectory(dir=kani.TEMP)))
        self.stack.enter_context(patch.object(kani,'TEMP',temp))
        self.stack.enter_context(patch.dict(kani.EXPECTED_HARNESSES,bin_live_count.EXPECTED))
        self.stack.enter_context(patch.dict(kani.NEGATIVE_CONTROLS,
            {'buddy-live-count-negative':'NEGATIVE_CONTROL_LIVE_DOUBLE_DECREMENT'}))
        self.tool={'synthetic':'installed authentication is mocked'}
        self.auth=self.stack.enter_context(patch.object(kani.kani_install,'verify'))
        self.paths=global_bins.producer_inputs()
        self.before={str(p.relative_to(global_bins.ROOT)):kani.sha(p) for p in self.paths}
        self.sdk=kani.git(global_bins.ROOT/'cdk-rsx','rev-parse','HEAD')
        self.factory=kani.git(global_bins.ROOT,'rev-parse','HEAD')
        self.records={}
        for suite in (*global_bins.NATIVE_SUITES,*global_bins.COUNTER_SUITES):
            output=temp/'runs'/suite;output.mkdir(parents=True)
            staged,prefix,fragment=global_bins.producer_staging(suite)
            for name,content in staged.items():(output/name).write_bytes(content)
            digests={name:hashlib.sha256(content).hexdigest() for name,content in staged.items()}
            sources={str(p.relative_to(global_bins.ROOT)):kani.sha(p) for p in global_bins.producer_paths(suite)}
            meta={'factory':self.factory,'sdk':self.sdk,'sdkStatus':'','sources':sources,'toolIdentity':self.tool}
            if suite in global_bins.NATIVE_SUITES:
                meta.update(staged=digests,exactProductionPrefixBytes=prefix)
            else:meta.update(staged=digests,sourceFragment=fragment)
            (output/'inputs.json').write_text(json.dumps(meta))
            (output/'result.json').write_text(json.dumps(native_report(suite)))
            (output/'run.log').write_text('')
            self.records[suite]={'output':str(output),
                'exit_code':int(suite.endswith('-negative')),'result_sha256':kani.sha(output/'result.json'),
                'log_sha256':kani.sha(output/'run.log'),
                'inputs_sha256':kani.sha(output/'inputs.json'),'staged_sha256':digests}

    def verify(self,records=None):
        global_bins.verify_producers(self.records if records is None else records,self.before,
            self.paths,self.tool,self.sdk,self.factory)

    def test_complete_fresh_records_are_admitted_through_real_report_checks(self):
        self.verify()
        self.auth.assert_called_once_with(self.tool,kani.TEMP)

    def test_fixed_bin_family_reuses_complete_record_admission_and_keeps_full_gate_strict(self):
        bins={suite:self.records[suite] for suite in global_bins.NATIVE_SUITES}
        global_bins.verify_bins(bins,self.before,self.paths,self.tool,self.sdk,self.factory)
        self.auth.assert_called_once_with(self.tool,kani.TEMP)
        with self.assertRaisesRegex(RuntimeError,'Missing source'):
            self.verify(bins)

    def test_bin_family_rejects_missing_extra_and_duplicate_suite_collections(self):
        bins={suite:self.records[suite] for suite in global_bins.NATIVE_SUITES}
        missing=dict(bins);missing.pop(global_bins.NATIVE_SUITES[-1])
        duplicate=list(bins.items())+[next(iter(bins.items()))]
        class DuplicatingDict(dict):
            def items(self): return [*super().items(),next(iter(super().items()))]
        for records in (missing,self.records,duplicate,DuplicatingDict(bins)):
            with self.subTest(kind=type(records).__name__),self.assertRaisesRegex(RuntimeError,'source bin producer'):
                global_bins.verify_bins(records,self.before,self.paths,self.tool,self.sdk,self.factory)
        self.auth.assert_not_called()

    def test_bin_only_family_retains_required_hash_source_stage_and_obligation_checks(self):
        bins={suite:self.records[suite] for suite in global_bins.NATIVE_SUITES}
        for suite in global_bins.NATIVE_SUITES:
            changed=copy.deepcopy(bins);changed[suite]['result_sha256']=None
            with self.subTest(suite=suite),self.assertRaises(RuntimeError):
                global_bins.verify_bins(changed,self.before,self.paths,self.tool,self.sdk,self.factory)
        positive=Path(bins['buddy-bins']['output'])
        data=json.loads((positive/'result.json').read_text())
        # A complete green-looking report with one omitted independent check
        # must fail the same native validator through the new fixed-family gate.
        harness=data['verification_results']['results'][0]
        harness['checks']=harness['checks'][1:]
        (positive/'result.json').write_text(json.dumps(data))
        bins['buddy-bins']['result_sha256']=kani.sha(positive/'result.json')
        with self.assertRaises(RuntimeError):
            global_bins.verify_bins(bins,self.before,self.paths,self.tool,self.sdk,self.factory)

    def test_every_expected_digest_is_a_required_typed_64_hex_value(self):
        for suite in self.records:
            for field in ('result_sha256','log_sha256','inputs_sha256',*global_bins.STAGED_FILES):
                for invalid in (None,False,True,0,'','0'*63,'g'*64,{'sha256':'0'*64}):
                    records=copy.deepcopy(self.records)
                    target=records[suite]['staged_sha256'] if field in global_bins.STAGED_FILES else records[suite]
                    target[field]=invalid
                    with self.subTest(suite=suite,field=field,value=invalid),self.assertRaisesRegex(RuntimeError,'Incomplete source'):
                        self.verify(records)

    def test_all_metadata_staged_report_and_log_drift_is_rejected_after_sealing(self):
        for suite,record in self.records.items():
            for name in ('inputs.json','main.rs','transient.rs','result.json','run.log'):
                path=Path(record['output'])/name;original=path.read_bytes()
                try:
                    path.write_bytes(original+b'\n ')
                    with self.subTest(suite=suite,name=name),self.assertRaises(RuntimeError):self.verify()
                finally:path.write_bytes(original)

    def test_equal_content_symlinks_and_missing_files_are_rejected(self):
        for suite,record in self.records.items():
            for name in ('inputs.json','main.rs','transient.rs','result.json','run.log'):
                path=Path(record['output'])/name;original=path.read_bytes()
                replacement=kani.TEMP/'replacement';replacement.write_bytes(original)
                path.unlink()
                try:
                    with self.subTest(suite=suite,name=name,mode='missing'),self.assertRaises(RuntimeError):self.verify()
                    path.symlink_to(replacement)
                    with self.subTest(suite=suite,name=name,mode='symlink'),self.assertRaisesRegex(RuntimeError,'symlinked'):
                        self.verify()
                finally:
                    if path.is_symlink():path.unlink()
                    path.write_bytes(original);replacement.unlink()

    def test_resealed_metadata_still_requires_full_source_and_configuration_admission(self):
        for suite,record in self.records.items():
            path=Path(record['output'])/'inputs.json';original=path.read_bytes()
            mutations=('empty-sources','missing-source','extra-source','changed-source','sdk','sdkStatus',
                       'factory','toolIdentity','staging-contract')
            try:
                for mutation in mutations:
                    meta=json.loads(original)
                    if mutation=='empty-sources':meta['sources']={}
                    elif mutation=='missing-source':meta['sources'].pop(next(iter(meta['sources'])))
                    elif mutation=='extra-source':meta['sources']['unrelated.rs']='0'*64
                    elif mutation=='changed-source':meta['sources'][next(iter(meta['sources']))]='0'*64
                    elif mutation=='staging-contract':
                        if suite in global_bins.NATIVE_SUITES:meta['exactProductionPrefixBytes']-=1
                        else:meta['sourceFragment']['sha256']='0'*64
                    else:meta[mutation]={'unexpected':'identity'}
                    path.write_text(json.dumps(meta));records=copy.deepcopy(self.records)
                    records[suite]['inputs_sha256']=kani.sha(path)
                    with self.subTest(suite=suite,mutation=mutation),self.assertRaisesRegex(RuntimeError,'metadata/source/configuration'):
                        self.verify(records)
            finally:path.write_bytes(original)

    def test_resealed_staging_cannot_change_compiled_main_or_actual_sdk_bytes(self):
        for suite,record in self.records.items():
            for name in global_bins.STAGED_FILES:
                path=Path(record['output'])/name;original=path.read_bytes()
                try:
                    path.write_bytes(original+b'\n// replaced after the source proof\n')
                    records=copy.deepcopy(self.records)
                    records[suite]['staged_sha256'][name]=kani.sha(path)
                    with self.subTest(suite=suite,name=name),self.assertRaisesRegex(RuntimeError,'exact source/configuration'):
                        self.verify(records)
                finally:path.write_bytes(original)

    def test_duplicate_metadata_keys_are_rejected_even_when_resealed(self):
        for suite,record in self.records.items():
            path=Path(record['output'])/'inputs.json';original=path.read_bytes()
            try:
                path.write_bytes(b'{"sdk":"discarded",'+original[1:])
                records=copy.deepcopy(self.records);records[suite]['inputs_sha256']=kani.sha(path)
                with self.subTest(suite=suite),self.assertRaisesRegex(RuntimeError,'Duplicate JSON'):self.verify(records)
            finally:path.write_bytes(original)

    def test_record_exit_status_location_and_shapes_are_strict(self):
        suite=global_bins.NATIVE_SUITES[0]
        for mutation in ('bool-exit','wrong-exit','extra-record','missing-staged','extra-staged','outside-run'):
            records=copy.deepcopy(self.records);record=records[suite]
            if mutation=='bool-exit':record['exit_code']=False
            elif mutation=='wrong-exit':record['exit_code']=1
            elif mutation=='extra-record':record['unreviewed']=True
            elif mutation=='missing-staged':record['staged_sha256'].pop('main.rs')
            elif mutation=='extra-staged':record['staged_sha256']['extra.rs']='0'*64
            else:record['output']=str(kani.TEMP/'runs'/suite/'..'/suite)
            with self.subTest(mutation=mutation),self.assertRaises(RuntimeError):self.verify(records)

    def test_expected_checkout_identities_cannot_be_replaced(self):
        for name in ('sdk','factory'):
            arguments={'sdk':self.sdk,'factory':self.factory};arguments[name]='0'*40
            with self.subTest(identity=name),self.assertRaisesRegex(RuntimeError,'checkout identity'):
                global_bins.verify_producers(self.records,self.before,self.paths,self.tool,**arguments)


if __name__=='__main__':unittest.main()
