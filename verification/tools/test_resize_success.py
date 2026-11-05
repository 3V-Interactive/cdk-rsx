"""Source admission and negative-control validation; no solver invocation."""
import copy
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

import creusot
import kani
import resize_copy
import resize_success as resize
from test_compile_diagnostics import FATAL


class ResizeSuccess(unittest.TestCase):
    def test_selected_bodies_and_receiver_are_source_derived(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            staged = resize.stage(output)
            source = (output / 'src/lib.rs').read_text()
            sdk = resize.SDK.read_text()
            for anchor in ('let Some((count, alignment)) = run_geometry(layout) else {',
                           'let (count, _) = run_geometry(layout).expect(',
                           'let result = unsafe { self.allocate(source, new, priority) };'):
                self.assertEqual(source.count(anchor), 1)
            heap = resize.provider_resource.complete_item(sdk, 'pub struct AllocatorHeap<')
            self.assertIn(heap.replace('    partial:', '    partial_heads:'), source)
            self.assertEqual((output / 'src/resize_success.rs').read_bytes(), resize.PROOF.read_bytes())
            self.assertEqual(staged, {str(path.relative_to(output)): creusot.sha(path)
                                     for path in output.rglob('*') if path.is_file()})
            self.assertEqual(set(resize.ORIGINAL_GOALS.values()), {('refines',)})
            self.assertEqual(len(resize.EXPECTED), 10)

    def test_source_admission_refuses_changed_class_guard_geometry_and_raw_primitive(self):
        source, proof = resize.SDK.read_text(), resize.PROOF.read_text()
        for changed_source, changed_proof in (
            (source.replace('layout.align() > 32', 'layout.align() > 65536'), proof),
            (source.replace('pub type Heap = AllocatorHeap<2, 1>;', 'pub type Heap = AllocatorHeap<3, 2>;'), proof),
            (source.replace('let count = bytes / PAGE;', 'let count = bytes / PAGE + 1;'), proof),
            (source, proof.replace('core::ptr::copy_nonoverlapping(source, destination, count)',
                                  'core::ptr::copy_nonoverlapping(source, destination, count - 1)')),
            (source, proof + '\nfn leak() { source.allocate_pages(2, 1); }'),
            (source, proof + '\nfn leak() { <ResizeSource as PageSource>::release_pages(source, base, 1); }'),
            (source, proof + '\n#[trusted] fn bypass() {}'),
        ):
            with self.subTest(source=changed_source != source), self.assertRaises(RuntimeError):
                resize.audit(changed_source, changed_proof)

    def test_independent_controls_change_only_one_named_claim_or_erased_body(self):
        proof = resize.PROOF.read_text()
        for control in resize.CONTROLS:
            changed = resize.mutate(proof, control)
            self.assertNotEqual(changed, proof)
            # The separately checked producer and all representation premises survive.
            prefix = proof.index('    #[erasure(super::DirectPath::resize)]')
            self.assertEqual(changed[:prefix], proof[:prefix])
            self.assertEqual(changed.count('#[requires('), proof.count('#[requires('))
        self.assertIn('if i < 36 {', resize.mutate(proof, 'wrong-prefix'))
        self.assertIn('#[ensures(key((^*caps).returned_old) == None)]', resize.mutate(proof, 'wrong-retirement'))
        self.assertIn('min(new.size()) - 1,', resize.mutate(proof, 'erasure'))
        with self.assertRaises(RuntimeError): resize.mutate(proof, 'unreviewed')
        with self.assertRaises(RuntimeError): resize.mutate(proof.replace('if i < 37 {', 'if i < 38 {'), 'wrong-prefix')

    def test_erasure_control_refuses_unrelated_failure_crash_and_wrong_method(self):
        target = 'resize::<impl AllocatorHeap<2, 1>>::resize_proof'
        diagnostic = ('error: failed #[erasure] check for ' + target + '\n'
                      'error: aborting due to 1 previous error\nError: Compilation failed\n')
        creusot.require_erasure_rejection(diagnostic, 1, target)
        for mutation in (*FATAL, 'error: unrelated failure\n'):
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                creusot.require_erasure_rejection(diagnostic + mutation, 1, target)
        for code in (0, 2, -11, True):
            with self.assertRaises(RuntimeError): creusot.require_erasure_rejection(diagnostic, code, target)
        with self.assertRaises(RuntimeError):
            creusot.require_erasure_rejection(diagnostic.replace(target, 'other_method'), 1, target)

    def test_local_copy_manifest_requires_every_semantic_assertion_and_cover(self):
        manifest = tomllib.loads(resize_copy.MANIFEST.read_text())
        with patch.dict(kani.EXPECTED_HARNESSES, resize_copy.EXPECTED), \
             patch.dict(kani.NEGATIVE_CONTROLS, resize_copy.NEGATIVE):
            for suite, harnesses in resize_copy.EXPECTED.items():
                required = kani.kani_obligations.required(suite, harnesses, manifest=manifest)
                rows = []
                for name in harnesses:
                    checks = [obligation.check() for obligation in required[name]]
                    for check in checks:
                        if check['description'].strip('"') == resize_copy.NEGATIVE.get(suite):
                            check['status'] = 'Failure'
                    rows.append({'harness_id': name, 'status': 'Failure' if suite in resize_copy.NEGATIVE else 'Success',
                                 'checks': checks})
                negative = int(suite in resize_copy.NEGATIVE)
                report = {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                                   'cbmc': kani.PIN['cbmc_version'] + ' (synthetic test fixture)'},
                          'metadata': {'target': kani.PIN['target']},
                          'verification_results': {'summary': {'status': 'completed', 'executed': len(rows),
                              'total_harnesses': len(rows), 'successful': len(rows) - negative, 'failed': negative},
                              'results': rows}}
                kani.validate_report(report, suite, negative, manifest=manifest)
                for index in range(len(rows[0]['checks'])):
                    missing = copy.deepcopy(report)
                    missing['verification_results']['results'][0]['checks'].pop(index)
                    with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                        kani.validate_report(missing, suite, negative, manifest=manifest)
                if negative:
                    unrelated = copy.deepcopy(report)
                    next(check for check in unrelated['verification_results']['results'][0]['checks']
                         if check['status'] == 'Failure')['description'] = 'unrelated error'
                    with self.assertRaises(RuntimeError):
                        kani.validate_report(unrelated, suite, 1, manifest=manifest)


if __name__ == '__main__': unittest.main()
