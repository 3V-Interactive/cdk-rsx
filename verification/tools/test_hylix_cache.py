from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import hylix_cache as subject


class HylixCacheAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        rows = subject.kani.kani_obligations.required('hylix-cache-' + suite,
                    subject.SUITES[suite][1], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(c for c in checks if subject.NEGATIVES[suite][1] in c['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        count = len(results)
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                         'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                'metadata': {'target': subject.kani.PIN['target']},
                'verification_results': {'summary': {'status': 'completed', 'executed': count,
                    'total_harnesses': count, 'successful': 0 if negative else count,
                    'failed': count if negative else 0}, 'results': results}}, manifest

    def test_every_selected_production_item_is_unchanged(self):
        body, fragments = subject.selected_arena()
        original = subject.ARENA.read_text()
        for marker in subject.DECLARATIONS + subject.METHODS:
            selected = subject.complete_item(original, marker)
            self.assertIn(selected, body)
            self.assertEqual(fragments[marker], subject.hashlib.sha256(selected.encode()).hexdigest())
        self.assertIn('const DESCRIPTOR_CACHE_ENTRIES: usize = 16;', body)
        self.assertIn('const HEADER_CACHE_ENTRIES: usize = 16;', body)

    def test_each_staged_file_is_canonical_and_regular(self):
        for suite in subject.SUITES:
            with self.subTest(suite=suite), tempfile.TemporaryDirectory() as name:
                out = Path(name)
                files, _ = subject.stage(out, suite)
                subject.verify_stage(out, suite)
                self.assertEqual(files, {path: subject.kani.sha(out / path) for path in files})
                self.assertEqual((out / 'working_set.rs').read_bytes(),
                                 (subject.PROOFS / 'kani/provider.rs').read_bytes())

    def test_resealed_changed_selected_key_invalidation_and_eviction_refused(self):
        for old, new in (
            ('if *cached == block {', 'if cached.generation == block.generation {'),
            ('*entry = None;', 'let _ = entry;'),
            ('self.flush_slab(slot);', 'let _ = slot;'),
        ):
            with self.subTest(old=old), tempfile.TemporaryDirectory() as name:
                out = Path(name)
                files, _ = subject.stage(out, 'header_exact_keys_invalidation_reuse_and_save')
                path = out / 'arena.rs'
                self.assertEqual(path.read_text().count(old), 1)
                path.write_text(path.read_text().replace(old, new))
                files['arena.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(out, files)
                with self.assertRaisesRegex(RuntimeError, 'canonical source changed'):
                    subject.verify_stage(out, 'header_exact_keys_invalidation_reuse_and_save')

    def test_same_byte_staged_symlink_refused(self):
        with tempfile.TemporaryDirectory() as name:
            out = Path(name)
            subject.stage(out, 'slab_codec_round_trip')
            path = out / 'arena.rs'
            original = out / 'original.rs'
            path.rename(original)
            path.symlink_to(original)
            with self.assertRaises(RuntimeError): subject.verify_stage(out, 'slab_codec_round_trip')

    def test_every_authored_obligation_is_required(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            subject.validate_report(report, suite, int(suite in subject.NEGATIVES), manifest)
            for index in range(len(report['verification_results']['results'][0]['checks'])):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'].pop(index)
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, int(suite in subject.NEGATIVES), manifest)

    def test_semantic_assertions_and_covers_must_be_reachable(self):
        for suite in set(subject.SUITES) - set(subject.NEGATIVES):
            report, manifest = self.report(suite)
            for index, check in enumerate(report['verification_results']['results'][0]['checks']):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'][index]['status'] = (
                    'Unsatisfiable' if check['category'] == 'cover' else 'Unreachable')
                with self.subTest(suite=suite, index=index), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, 0, manifest)

    def test_each_negative_is_pinned_to_its_exact_authored_failure(self):
        for suite in subject.NEGATIVES:
            report, manifest = self.report(suite)
            for mutate in ('location', 'extra-safety-failure'):
                changed = copy.deepcopy(report)
                checks = changed['verification_results']['results'][0]['checks']
                if mutate == 'location':
                    next(c for c in checks if c['status'] == 'Failure')['location']['line'] = '1'
                else:
                    checks.append({'category': 'pointer', 'status': 'Failure', 'description': 'bad pointer'})
                with self.subTest(suite=suite, mutate=mutate), self.assertRaises(RuntimeError):
                    subject.validate_report(changed, suite, 1, manifest)

    def test_supplied_backing_and_algorithm_scope_are_separate(self):
        provider = (subject.PROOFS / 'kani/provider.rs').read_text()
        support = (subject.PROOFS / 'kani/support.rs').read_text()
        self.assertIn('bytes: Box<[u8; 8192]>', support)
        self.assertIn('self.bytes.get_mut(start..end)', support)
        self.assertIn('bytes.copy_from_slice(input)', support)
        self.assertNotIn('kani::assume', provider + support)
        self.assertNotIn('Clone for Image', support)
        self.assertIn('no actual WorkingSet', subject.SCOPE)

    def test_source_closure_contains_all_authored_inputs_and_originals(self):
        paths = subject.inputs()
        for path in (Path(subject.__file__), subject.MANIFEST, subject.ARENA, subject.LIB, *subject.MEMORY):
            self.assertIn(path, paths)
        for path in subject.PROOFS.rglob('*'):
            if path.is_file(): self.assertIn(path, paths)

    def test_dirty_checkout_refuses_before_tool_execution(self):
        with patch.object(subject.run_receipt, 'checkout', side_effect=RuntimeError('dirty checkout')), \
             patch.object(subject.kani.kani_install, 'capture') as capture:
            with self.assertRaisesRegex(RuntimeError, 'dirty checkout'):
                subject.run('slab_codec_round_trip')
            capture.assert_not_called()


if __name__ == '__main__': unittest.main()
