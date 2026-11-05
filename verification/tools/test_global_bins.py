"""Fail-closed source/obligation and native/model handoff tests."""
from pathlib import Path
from unittest.mock import patch
import unittest

import bin_live_count
import global_bins
import kani
import verus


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
            global_bins.verify_producers({}, {}, [], {})


if __name__=='__main__':unittest.main()
