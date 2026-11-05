"""Lowering capture must preserve the existing diagnostic and authenticated files."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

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


class CandidateDiagnostic(unittest.TestCase):
    def setUp(self):
        self.harness = 'transient::proofs::byte_header_and_typed_heap'
        source = str(Path('authored-fixture.rs').resolve())
        self.obligations = [triage.kani.kani_obligations.Obligation(source, 1, 1, 'assertion',
                             triage.kani.kani_obligations.normalized('"main assertion"')),
                            triage.kani.kani_obligations.Obligation(source, 2, 1, 'cover', ('witness',))]
        def item(prop, description, status, line, category):
            return {'property': prop, 'description': description, 'status': status,
                    'sourceLocation': {'file': source, 'line': str(line), 'column': '1',
                                       'propertyClass': category}}
        self.raw = [
            item('h.reachability_check.1', 'KANI_CHECK_ID_main_0', 'FAILURE', 1, 'reachability'),
            item('h.assertion.1', '[KANI_CHECK_ID_main_0] "main assertion"', 'SUCCESS', 1, 'assertion'),
            item('h.reachability_check.2', 'KANI_CHECK_ID_main_1', 'FAILURE', 2, 'reachability'),
            item('h.cover.1', '[KANI_CHECK_ID_main_1] witness', 'FAILURE', 2, 'cover')]
        self.mock = patch.object(triage.kani.kani_obligations, 'required',
                                 return_value={self.harness: self.obligations})
        self.mock.start()
        self.addCleanup(self.mock.stop)

    def run_report(self):
        return triage.candidate_checks([{'result': self.raw}, {'cProverStatus': 'failure'}],
                                       self.harness, 10)

    def test_cover_and_reachability_failures_are_witnesses(self):
        self.assertEqual(self.run_report()['semanticObligations'], 2)

    def test_required_assertion_must_be_reachable_and_present(self):
        self.raw[0]['status'] = 'SUCCESS'
        with self.assertRaisesRegex(RuntimeError, 'not reachable'):
            self.run_report()
        self.raw[0]['status'] = 'FAILURE'
        self.raw.pop(1)
        with self.assertRaisesRegex(RuntimeError, 'required assertion'):
            self.run_report()

    def test_cover_and_its_reachability_are_both_required(self):
        self.raw[-1]['status'] = 'SUCCESS'
        with self.assertRaisesRegex(RuntimeError, 'cover not reached'):
            self.run_report()
        self.raw[-1]['status'] = 'FAILURE'
        self.raw.pop(2)
        with self.assertRaisesRegex(RuntimeError, 'assertion reachability'):
            self.run_report()

    def test_actual_assertion_or_unrelated_safety_failure_refuses(self):
        self.raw[1]['status'] = 'FAILURE'
        with self.assertRaises(RuntimeError):
            self.run_report()
        self.raw[1]['status'] = 'SUCCESS'
        self.raw.append({'property': 'h.pointer_check.1', 'description': 'pointer check', 'status': 'FAILURE',
                         'sourceLocation': {'file': 'authored-fixture.rs', 'line': '3', 'column': '1',
                                            'propertyClass': 'pointer check'}})
        with self.assertRaisesRegex(RuntimeError, 'safety check failed'):
            self.run_report()


if __name__ == '__main__':
    unittest.main()
