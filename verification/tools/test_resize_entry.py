"""Source admission and precise control boundaries; no solver invocation."""
from pathlib import Path
import json
import tempfile
import unittest

import creusot
import creusot_report as reports
import resize_entry as resize
from test_compile_diagnostics import FATAL


class ResizeEntry(unittest.TestCase):
    def test_source_derived_fallback_and_both_owning_receivers(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary)
            staged = resize.stage(output)
            target = (output / 'src/lib.rs').read_text()
            proof = (output / 'src/resize_entry.rs').read_text()
            sdk = resize.SDK.read_text()
            for signature in ('fn small_class(', 'fn run_geometry('):
                self.assertIn(resize.provider_resource.complete_item(sdk, signature), target)
            heap = resize.provider_resource.complete_item(sdk, 'pub struct AllocatorHeap<')
            self.assertIn(heap.replace('    partial:', '    partial_heads:'), target)
            self.assertIn('AllocatorHeap<BANDS, PAGE_BANDS>', target)
            self.assertIn('AllocatorHeap<2, 1>', proof)
            self.assertIn('AllocatorHeap<3, 2>', proof)
            self.assertIn('MaybeUninit<u8>', proof)
            self.assertEqual((output / 'src/resize_entry.rs').read_bytes(), resize.PROOF.read_bytes())
            self.assertEqual(staged, {str(path.relative_to(output)): creusot.sha(path)
                                     for path in output.rglob('*') if path.is_file()})
            self.assertEqual(len(resize.EXPECTED), 12)
            for name in ('owning_images', 'ordinary_owning_images', 'hinted_owning_images', 'page_alignment'):
                self.assertIn(name + '/proof.json', resize.EXPECTED)
            self.assertIn('NOT full entry/dispatch', resize.SCOPE)

    def test_admission_rejects_changed_producers_and_trust_boundary(self):
        source, proof = resize.SDK.read_text(), resize.PROOF.read_text()
        for changed_source, changed_proof in (
            (source.replace('layout.align() > 32', 'layout.align() > 65536'), proof),
            (source.replace('let count = bytes / PAGE;', 'let count = bytes / PAGE + 1;'), proof),
            (source.replace('const BANDS: usize = 3;', 'const BANDS: usize = 2;'), proof),
            (source.replace('previous.is_some() && previous == next', 'previous.is_none() && previous == next'), proof),
            (source, proof.replace('core::ptr::copy_nonoverlapping(source, destination, count)',
                                  'core::ptr::copy_nonoverlapping(source, destination, count - 1)')),
            (source, proof.replace('const fn div_ceil(self, rhs: usize)',
                                  '#[ensures(result == 0usize)] const fn div_ceil(self, rhs: usize)')),
            (source, proof + '\nfn leak() { source.allocate_pages(2, 1); }'),
            (source, proof + '\n#[trusted] fn bypass() {}'),
            (source, proof + '\n#[creusot_std::prelude::trusted] fn qualified_bypass() {}'),
            (source, proof + '\nfn opaque_owner() { let token = Ghost::<()>::conjure(); }'),
            (source, proof + '\n#[creusot_std::prelude::requires(false)] fn qualified_empty_domain() {}'),
            (source, proof + '\n#[requires(false)] fn empty_domain() {}'),
        ):
            with self.subTest(source_changed=changed_source != source), self.assertRaises(RuntimeError):
                resize.audit(changed_source, changed_proof)

    def test_false_internal_claims_preserve_exported_contracts_and_predecessors(self):
        proof = resize.PROOF.read_text()
        for control in resize.CONTROLS:
            changed = resize.mutate(proof, control)
            self.assertNotEqual(changed, proof)
            # Logical controls leave every exported contract intact, so the
            # actual owning clients still consume the valid producer interface.
            self.assertEqual([line for line in changed.splitlines() if line.lstrip().startswith(('#[requires(', '#[ensures('))],
                             [line for line in proof.splitlines() if line.lstrip().startswith(('#[requires(', '#[ensures('))])
            self.assertEqual(changed.count('#[trusted]'), 4)
        self.assertIn('previous != None || next != None', resize.mutate(proof, 'wrong-guard'))
        self.assertIn('[36] == replacement_before[36]', resize.mutate(proof, 'wrong-prefix'))
        self.assertIn('key((**caps).old_live) != None', resize.mutate(proof, 'wrong-retirement'))
        self.assertEqual(resize.NEGATIVE_REPORTS['wrong-guard'], 'guard_selection_proof/proof.json')
        with self.assertRaises(RuntimeError): resize.mutate(proof, 'future-control')
        with self.assertRaises(RuntimeError): resize.mutate(proof.replace('previous == None && next == None', 'true'), 'wrong-guard')

    def test_erasure_control_requires_the_exact_generic_method_and_diagnostic(self):
        target = 'resize::<impl AllocatorHeap<BANDS, PAGE_BANDS>>::resize_proof'
        diagnostic = ('error: failed #[erasure] check for ' + target + '\n'
                      'error: aborting due to 1 previous error\nError: Compilation failed\n')
        creusot.require_erasure_rejection(diagnostic, 1, target)
        for extra in (*FATAL, 'error: unrelated failure\n'):
            with self.subTest(extra=extra), self.assertRaises(RuntimeError):
                creusot.require_erasure_rejection(diagnostic + extra, 1, target)
        with self.assertRaises(RuntimeError):
            creusot.require_erasure_rejection(diagnostic.replace(target, 'other_method'), 1, target)

    def test_owner_controls_follow_original_frames_and_real_loan_rejoin(self):
        proof = resize.PROOF.read_text()
        body = creusot.function_body(proof, 'owning_images')
        for control, guard in zip(resize.OWNER_CONTROLS, ('refuse', '!refuse')):
            with self.subTest(control=control), tempfile.TemporaryDirectory() as temporary:
                output = Path(temporary)
                resize.stage(output, control)
                changed_proof = (output / 'src/resize_entry.rs').read_text()
                changed = creusot.function_body(changed_proof, 'owning_images')
                assertion = '    proof_assert!(' + guard + ' ==> states(old_image@).len() != PAGE@);\n'
                self.assertEqual(changed.count(assertion), 1)
                self.assertEqual(changed.replace(assertion, ''), body)
                self.assertEqual(changed_proof.replace(assertion, ''), proof)
                position = changed.index(assertion)
                for step in ('Perm::from_mut(old_image)', 'Perm::from_mut(new_image)',
                             'return None;', 'heap.resize_proof(',
                             'assert!(source.old_live && !source.new_live',
                             'assert!(!source.old_live && source.new_live',
                             'drop(caps);', 'drop(old_token);', 'drop(new_token);',
                             'drop(old_permission);', 'drop(new_permission);',
                             'proof_assert!(image_outcome('):
                    self.assertLess(changed.index(step), position)
                self.assertLess(position, changed.index('Some(!result.is_null())'))
                self.assertEqual(resize.NEGATIVE_REPORTS[control], 'owning_images/proof.json')
        for control in resize.OWNER_CONTROLS:
            with self.subTest(control=control), self.assertRaisesRegex(RuntimeError, 'owner control anchor changed'):
                resize.mutate(proof.replace('    Some(!result.is_null())', '    Some(true)'), control)

    def owner_reports(self, root):
        inventory = {}
        for name, main in resize.EXPECTED.items():
            inventory[name] = {main, 'vc_import'}
            node = {'prover': 'z3', 'time': 0.01}
            checked = {'tactic': 'split_vc', 'children': [node, None]} if name == 'owning_images/proof.json' else node
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps({'profile': [], 'proofs': {'Coma': {main: checked, 'vc_import': node}}}))
        return inventory

    def test_owner_controls_keep_complete_strict_report_gate(self):
        for control in resize.OWNER_CONTROLS:
            with self.subTest(control=control), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                inventory = self.owner_reports(root)
                designated = resize.NEGATIVE_REPORTS[control]
                result = reports.validate_negative_directory(root, inventory, resize.EXPECTED, designated)
                self.assertEqual(result, {'files': 12, 'goal_count': 24, 'prover_leaves': 24, 'open_goals': 1})
                for name, goal, node in (
                    (designated, resize.EXPECTED[designated], {'prover': 'z3', 'time': 0.01}),
                    (designated, resize.EXPECTED[designated], {'tactic': 'split_vc', 'children': [None, None]}),
                    (designated, 'vc_import', None),
                    ('ordinary_owning_images/proof.json', 'vc_ordinary_owning_images', None),
                    (resize.RESIZE_REPORT, resize.EXPECTED[resize.RESIZE_REPORT], None),
                ):
                    self.owner_reports(root)
                    path = root / name
                    data = json.loads(path.read_text())
                    data['proofs']['Coma'][goal] = node
                    path.write_text(json.dumps(data))
                    with self.subTest(report=name, goal=goal), self.assertRaises(RuntimeError):
                        reports.validate_negative_directory(root, inventory, resize.EXPECTED, designated)
                self.owner_reports(root)
                (root / resize.RESIZE_REPORT).unlink()
                with self.assertRaisesRegex(RuntimeError, 'negative proof files'):
                    reports.validate_negative_directory(root, inventory, resize.EXPECTED, designated)


if __name__ == '__main__': unittest.main()
