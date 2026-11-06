from pathlib import Path
import tempfile
import unittest

import physical_theory_comparison as comparison


class CompleteRawTheoryComparison(unittest.TestCase):
    def test_imported_contract_and_whitespace_changes_are_not_normalized(self):
        with tempfile.TemporaryDirectory() as directory:
            left, right = Path(directory) / 'old', Path(directory) / 'new'
            left.mkdir(); right.mkdir()
            for name in ('client.why', 'imported-support.why'):
                (left / name).write_bytes(b'theory Coma\n  axiom imported: true\nend\n')
                (right / name).write_bytes((left / name).read_bytes())
            (right / 'imported-support.why').write_bytes(b'theory Coma\n  axiom imported: false\nend\n')
            result = comparison.compare(left, right)
            self.assertEqual(result['unchanged'], ['client.why'])
            self.assertEqual(comparison.differences(result), {'imported-support.why'})
            (right / 'client.why').write_bytes((left / 'client.why').read_bytes() + b'\n')
            self.assertEqual(comparison.differences(comparison.compare(left, right)),
                             {'client.why', 'imported-support.why'})

    def test_complete_tree_includes_new_and_removed_originals_outside_selected_scope(self):
        with tempfile.TemporaryDirectory() as directory:
            left, right = Path(directory) / 'old', Path(directory) / 'new'
            left.mkdir(); right.mkdir()
            for root in (left, right):
                (root / 'selected.why').write_bytes(b'same')
            (left / 'old-derived.why').write_bytes(b'old')
            (right / 'new-core.why').write_bytes(b'new')
            result = comparison.compare(left, right)
            self.assertEqual(set(result['removed']), {'old-derived.why'})
            self.assertEqual(set(result['added']), {'new-core.why'})
            self.assertEqual(comparison.differences(result), {'old-derived.why', 'new-core.why'})

    def test_symlinked_printed_input_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'real.why').write_bytes(b'theory')
            (root / 'alias.why').symlink_to('real.why')
            with self.assertRaisesRegex(RuntimeError, 'Symlink in printed'):
                comparison.manifest(root, '.why')


if __name__ == '__main__':
    unittest.main()
