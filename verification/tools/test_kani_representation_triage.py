"""Lowering capture must preserve the existing diagnostic and authenticated files."""
from pathlib import Path
import tempfile
import unittest

import kani_representation_triage as triage


class LoweringTriage(unittest.TestCase):
    def test_flags_retain_stages_without_disabling_safety(self):
        args = [str(x) for x in triage.arguments(Path('/scratch'), 90)]
        self.assertIn('--keep-temps', args)
        self.assertIn('--gen-c', args)
        self.assertIn('--export-json', args)
        self.assertFalse(any(arg.startswith('--no-') for arg in args))
        self.assertNotIn('--prove-safety-only', args)
        self.assertEqual(args[args.index('--harness-timeout') + 1], '90s')

    def test_complete_artifact_capture_refuses_changed_and_same_content_symlink(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            artifact = folder / 'stage.goto'
            artifact.write_bytes(b'retained stage')
            expected = triage.files(folder)
            triage.verify_files(folder, expected)
            artifact.write_bytes(b'changed stage')
            with self.assertRaisesRegex(RuntimeError, 'Changed lowering artifact'):
                triage.verify_files(folder, expected)
            artifact.write_bytes(b'retained stage')
            extra = folder / 'unsealed.goto'
            extra.write_bytes(b'new stage')
            with self.assertRaisesRegex(RuntimeError, 'Changed lowering artifact'):
                triage.verify_files(folder, expected)
            extra.unlink()
            backup = folder / 'elsewhere'
            artifact.rename(backup)
            artifact.symlink_to(backup)
            with self.assertRaisesRegex(RuntimeError, 'Changed lowering artifact'):
                triage.verify_files(folder, expected)

    def test_capture_closure_includes_original_matrix_and_shared_admission(self):
        paths = triage.source_paths()
        self.assertIn(triage.comparison.PROOF, paths)
        self.assertIn(Path(triage.comparison.__file__), paths)
        self.assertIn(Path(triage.run_receipt.__file__), paths)
        self.assertEqual(len(paths), len(set(paths)))


if __name__ == '__main__':
    unittest.main()
