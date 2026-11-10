from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import physical_theory_comparison as comparison


class CompleteRawTheoryComparison(unittest.TestCase):
    def test_source_stage_classification_is_symmetric_and_bridge_receipt_stays_complete(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            names = ('src/lib.rs', 'Cargo.toml', 'Cargo.lock', 'why3find.json',
                     'creusot-expand.log', 'creusot-expanded.rs', 'equality-bridge.json',
                     'kani-expand.log', 'kani-expanded.rs', 'production-expand.log', 'production-expanded.rs')
            for name in names:
                path = root / name; path.parent.mkdir(parents=True, exist_ok=True); path.write_text(name)
            previous = {name: comparison.creusot.sha(root / name) for name in names}
            current = {name: digest for name, digest in previous.items()
                       if name.startswith('src/') or name in ('Cargo.toml', 'Cargo.lock', 'why3find.json')}
            comparison.staged_source_match(current, previous)
            comparison.run_receipt.verify_staged(root, previous)
            for changed in ({**current, 'src/lib.rs': 'changed'}, {**current, 'src/new.rs': 'new'},
                            {name: value for name, value in current.items() if name != 'Cargo.lock'}):
                with self.assertRaisesRegex(RuntimeError, 'source/contract bytes'):
                    comparison.staged_source_match(changed, previous)
            (root / 'equality-bridge.json').write_text('changed native evidence')
            with self.assertRaisesRegex(RuntimeError, 'Staged input changed'):
                comparison.run_receipt.verify_staged(root, previous)

    def test_reused_query_rejects_any_changed_captured_rust_runner_or_config_input(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            names = ('proof.rs', 'runner.py', 'why3find.json')
            for name in names:(root / name).write_text(name)
            metadata = {'sdk': 'qualified-sdk', 'binaries': {'tool': 'qualified'},
                        'sources': {name: comparison.creusot.sha(root / name) for name in names}}
            with patch.object(comparison, 'ROOT', root):
                comparison.query_inputs_match(metadata, 'qualified-sdk', {'tool': 'qualified'})
                for name in names:
                    original = (root / name).read_bytes(); (root / name).write_bytes(original + b'changed')
                    with self.assertRaisesRegex(RuntimeError, 'Captured query proof input differs'):
                        comparison.query_inputs_match(metadata, 'qualified-sdk', {'tool': 'qualified'})
                    (root / name).write_bytes(original)
                with self.assertRaisesRegex(RuntimeError, 'SDK/tool/input identity'):
                    comparison.query_inputs_match(metadata, 'other-sdk', {'tool': 'qualified'})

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
