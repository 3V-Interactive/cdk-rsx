"""Case controls must follow the real owning transitions and retain every fact."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import slab_embedding as slab


class SlabCaseControls(unittest.TestCase):
    cells = {
        'neighbor-class0-partial': 'class == 0usize && bump@ < 28',
        'neighbor-class0-full': 'class == 0usize && bump@ == 28',
        'neighbor-class15-full': 'class == 15usize && bump@ == 3',
    }
    lists = {'list-class0': 'class == 0usize', 'list-class15': 'class == 15usize'}

    def test_each_cell_guard_follows_release_reuse_and_all_original_frames(self):
        self.assertEqual(slab.CELL_CASES, self.cells)
        proof = slab.PROOF.read_text()
        for name, guard in self.cells.items():
            with self.subTest(control=name):
                changed = slab.mutate(proof, name)
                assertion = '    proof_assert!(!(' + guard + ') || neighbor_view[0]@ == Some(0u8));\n'
                self.assertEqual(changed.count(assertion), 1)
                self.assertEqual(changed.replace(assertion, ''), proof)
                body = slab.complete_item(changed, 'fn embedded_cells_witness(')
                at = body.index(assertion.strip())
                for step in ('heap.nonfinal_release_proof(', 'let reused = ',
                             'proof_assert!(reused == first_pointer',
                             'proof_assert!(padding0.inner', 'proof_assert!(padding1.inner',
                             'proof_assert!(bb.inner', 'proof_assert!(rest.inner',
                             'proof_assert!(heap_frame(*before_heap'):
                    self.assertLess(body.index(step), at)
                self.assertLess(at, body.index('drop(neighbor_view);'))
                self.assertIn('neighbor_view[0]@ == Some(0xa5u8)', body)
                self.assertEqual(slab.control_target(name), 'embedded_cells_witness')

    def test_each_list_guard_follows_all_steps_frames_and_ownership_return(self):
        self.assertEqual(slab.LIST_CASES, self.lists)
        proof = slab.PROOF.read_text()
        for name, guard in self.lists.items():
            with self.subTest(control=name):
                changed = slab.mutate(proof, name)
                assertion = '    proof_assert!(!(' + guard + ') || heap.partial_heads[0][class] == b);\n'
                self.assertEqual(changed.count(assertion), 1)
                self.assertEqual(changed.replace(assertion, ''), proof)
                body = slab.complete_item(changed, 'fn populated_list_witness(')
                at = body.index(assertion.strip())
                self.assertEqual(body.count('heap.unlink_slab_proof('), 3)
                self.assertEqual(body.count('heap.link_slab_import('), 1)
                for step in ('proof_assert!(heap_frame(*before',
                             'proof_assert!(payload_fields(*c_before',
                             'Perm::to_box(a, a_own)', 'Perm::to_box(b, b_own)',
                             'Perm::to_box(c, c_own)'):
                    self.assertLess(body.index(step), at)
                self.assertEqual(body[at:].strip(), assertion.strip() + '\n}')
                self.assertEqual(slab.control_target(name), 'populated_list_witness')

    def test_all_dispatches_every_case_once_and_threads_one_import_family(self):
        tokens = [object() for _ in range(1 + len(slab.CONTROLS))]
        with tempfile.TemporaryDirectory() as directory, \
                patch.object(slab.creusot, 'TEMP', Path(directory)), \
                patch.object(slab, 'run', side_effect=tokens) as run, \
                patch.object(slab, 'native') as native:
            slab.main(['all'])
        calls = run.call_args_list
        self.assertEqual([call.args[0] for call in calls], [None, *slab.CONTROLS])
        self.assertEqual(len(set(slab.CONTROLS)), len(slab.CONTROLS))
        for index, call in enumerate(calls):
            self.assertIs(call.kwargs['imports'], None if index == 0 else tokens[index - 1])
            self.assertFalse(call.kwargs['translate_only'])
        native.assert_called_once_with()

    def test_each_new_case_is_an_individual_cli_action(self):
        for name in (*self.cells, *self.lists):
            with self.subTest(control=name), tempfile.TemporaryDirectory() as directory, \
                    patch.object(slab.creusot, 'TEMP', Path(directory)), \
                    patch.object(slab, 'run') as run, patch.object(slab, 'native') as native:
                slab.main([name])
                run.assert_called_once_with(name, translate_only=False, imports=None)
                native.assert_not_called()


if __name__ == '__main__':
    unittest.main()
