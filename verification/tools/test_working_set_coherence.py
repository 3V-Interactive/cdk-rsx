from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import unittest
import working_set_coherence as subject


class WorkingSetAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = subject.manifest()
        rows = subject.kani.kani_obligations.required('working-set-coherence-' + suite,
                   subject.SUITES[suite][1], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                         'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': 1,
                    'total_harnesses': 1, 'successful': 0 if negative else 1,
                    'failed': 1 if negative else 0}, 'results': results}}, manifest

    def test_production_prefix_and_all_selected_items_are_exact(self):
        body, fragments = subject.selected_source()
        original = subject.SOURCE.read_text()
        self.assertEqual(body, original[:original.index('pub(crate) struct WorkingSet<M: Memory> {')])
        for marker in subject.MARKERS:
            selected = subject.complete_item(original, marker)
            self.assertIn(selected, body)
            self.assertEqual(fragments[marker], subject.hashlib.sha256(selected.encode()).hexdigest())

    def test_every_staged_file_is_canonical_and_regular(self):
        for suite in subject.SUITES:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, suite)
                subject.verify_stage(output, suite)
                self.assertEqual(files, {path: subject.kani.sha(output / path) for path in files})
                path = output / 'working_set.rs'
                original = output / 'original.rs'
                path.rename(original)
                path.symlink_to(original)
                with self.assertRaises(RuntimeError): subject.verify_stage(output, suite)

    def test_resealed_algorithm_mutations_are_rejected(self):
        for old, new in (
            ('.set(position);', '.set(position + 1);'),
            ('self.dirty.swap_remove(position);', 'self.dirty.remove(position);'),
            ('segment.mark(start, end);', 'segment.clear_dirty();'),
        ):
            with self.subTest(old=old), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, 'remove-actual-research')
                path = output / 'working_set.rs'
                self.assertEqual(path.read_text().count(old), 1)
                path.write_text(path.read_text().replace(old, new))
                files['working_set.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'canonical source changed'):
                    subject.verify_stage(output, 'remove-actual-research')

    def test_every_authored_assertion_and_cover_is_required(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            code = int(suite in subject.NEGATIVES)
            subject.validate_report(report, suite, code, manifest)
            for index in range(len(report['verification_results']['results'][0]['checks'])):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, code, manifest)

    def test_positive_obligations_are_reachable(self):
        for suite in set(subject.SUITES) - set(subject.NEGATIVES):
            report, manifest = self.report(suite)
            for index, check in enumerate(report['verification_results']['results'][0]['checks']):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'][index]['status'] = (
                    'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable')
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, 0, manifest)

    def test_negative_fails_only_at_exact_semantic_assertion(self):
        report, manifest = self.report('position-negative')
        for mutation in ('line', 'safety'):
            changed = copy.deepcopy(report)
            checks = changed['verification_results']['results'][0]['checks']
            if mutation == 'line':
                next(c for c in checks if c['status'] == 'Failure')['location']['line'] = '1'
            else:
                checks.append({'category': 'pointer', 'status': 'Failure', 'description': 'bad pointer'})
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                subject.validate_report(changed, 'position-negative', 1, manifest)

    def test_complete_authored_and_source_input_closure(self):
        paths = subject.inputs()
        for path in (Path(subject.__file__), subject.MANIFEST, subject.SOURCE, *subject.MEMORY):
            self.assertIn(path, paths)
        for path in subject.PROOFS.rglob('*'):
            if path.is_file(): self.assertIn(path, paths)

    def test_no_assumption_stub_or_unreviewed_support(self):
        original = Path.read_text
        support = subject.PROOFS / 'kani/support.rs'
        for suffix in ('kani::assume(true);', '#[kani::stub(foo, bar)]', '#[kani::requires(true)]'):
            def changed(path, *args, **kwargs):
                return original(path, *args, **kwargs) + ('\n' + suffix if path == support else '')
            with self.subTest(suffix=suffix), patch.object(Path, 'read_text', changed):
                with self.assertRaisesRegex(RuntimeError, 'unchecked assumption/stub'): subject.manifest()
        digest = subject.kani.sha
        for target in subject.PROOFS.rglob('*.rs'):
            with self.subTest(target=target), patch.object(subject.kani, 'sha', side_effect=(
                    lambda path: '0' * 64 if path == target else digest(path))):
                with self.assertRaisesRegex(RuntimeError, 'proof/support pin changed'): subject.manifest()

    def test_exact_command_and_environment_are_required(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            _, settings = subject.proof_environment()
            metadata = {'command': subject.proof_command(output, 'mark'), 'environment': settings,
                        'manifest_sha256': subject.kani.sha(subject.MANIFEST)}
            subject.validate_proof_declaration(metadata, output, 'mark')
            for mutation in ('checks', 'cap', 'key', 'install', 'manifest'):
                changed = copy.deepcopy(metadata)
                if mutation == 'checks': changed['command'].append('--no-default-checks')
                if mutation == 'cap': changed['command'][changed['command'].index('90s')] = '180s'
                if mutation == 'key': changed['environment']['RUSTC_WRAPPER'] = 'foreign'
                if mutation == 'install': changed['environment']['RUSTUP_AUTO_INSTALL'] = '1'
                if mutation == 'manifest': changed['manifest_sha256'] = '0' * 64
                with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                    subject.validate_proof_declaration(changed, output, 'mark')

    def test_dirty_checkout_refuses_before_authentication(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'): subject.run('mark')
            capture.assert_not_called()


if __name__ == '__main__': unittest.main()
