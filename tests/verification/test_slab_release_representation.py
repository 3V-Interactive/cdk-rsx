"""Corrected representation diagnostics require exact false controls and binaries."""
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import kani
import slab_release_representation as subject


def report():
    clauses = kani.kani_obligations.required(subject.SUITE, subject.EXPECTED)
    results = []
    for name, obligations in clauses.items():
        negative = name in subject.EXPECTED_FAILURES
        checks = [o.check('Failure' if negative and o.category == 'assertion' else None)
                  for o in obligations]
        results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
    return {'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                     'cbmc': kani.PIN['cbmc_version'] + ' pinned'},
            'metadata': {'target': kani.PIN['target']},
            'verification_results': {'summary': {'status': 'completed', 'executed': 6,
                'total_harnesses': 6, 'successful': 3, 'failed': 3}, 'results': results}}


class RepresentationGateTests(unittest.TestCase):
    def test_exact_diagnostic_pattern_is_recognized_without_a_proof_ticket(self):
        self.assertIsNone(subject.validate(report(), 1))

    def test_green_or_incomplete_runs_need_reassessment(self):
        for mutation in ('green', 'omitted', 'exit', 'version'):
            data = report()
            code = 1
            if mutation == 'green':
                data['verification_results']['summary'].update(successful=6, failed=0)
            elif mutation == 'omitted':
                data['verification_results']['results'].pop()
            elif mutation == 'exit':
                code = 2
            else:
                data['tools']['rustc'] = 'different compiler'
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                subject.validate(data, code)

    def test_other_memory_failure_is_refused(self):
        data = report()
        bad = data['verification_results']['results'][0]
        bad['checks'].append({'category': 'safety_check', 'description': 'pointer outside live object', 'status': 'Failure'})
        with self.assertRaises(RuntimeError):
            subject.validate(data, 1)

    def test_missing_assertion_or_unreachable_cover_is_refused(self):
        for mutation in ('assertion', 'cover'):
            data = report()
            first = data['verification_results']['results'][0]
            if mutation == 'assertion':
                first['checks'] = [c for c in first['checks'] if c['category'] != 'assertion']
            else:
                next(c for c in first['checks'] if c['category'] == 'cover')['status'] = 'Unsatisfiable'
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                subject.validate(data, 1)

    def test_unrelated_counterexample_is_refused(self):
        data = report()
        bad = next(r for r in data['verification_results']['results']
                   if r['harness_id'] in subject.EXPECTED_FAILURES)
        next(c for c in bad['checks'] if c['category'] == 'assertion')['description'] = 'unrelated assertion'
        with self.assertRaises(RuntimeError):
            subject.validate(data, 1)

    def test_old_mixed_false_theorem_matrix_is_refused(self):
        data = report()
        for result in data['verification_results']['results']:
            name = result['harness_id']
            if name.endswith('::byte_header_and_typed_heap'):
                result['status'] = 'Failure'
                next(c for c in result['checks'] if c['category'] == 'assertion')['status'] = 'Failure'
            elif name.endswith('::false_property_byte_header_and_typed_heap'):
                result['status'] = 'Success'
                next(c for c in result['checks'] if c['category'] == 'assertion')['status'] = 'Success'
        # Totals remain three/three: population alone must not admit the old bug.
        with self.assertRaisesRegex(RuntimeError, 'Representation status changed'):
            subject.validate(data, 1)


class NativeArtifactGateTests(unittest.TestCase):
    def pipeline(self, root, mutation=None):
        production = root / 'rustc'
        native = root / 'tool/toolchain/bin/rustc'
        native.parent.mkdir(parents=True)
        for compiler in (production, native):
            compiler.write_bytes(b'compiler')
            compiler.chmod(0o755)
        output = root / 'out'
        output.mkdir()
        executed = []

        def execute(argv, **kwargs):
            compiler = Path(argv[0])
            if '--version' in argv:
                version = 'production rustc' if compiler == production else kani.PIN['rustc_version']
                return subprocess.CompletedProcess(argv, 0, stdout=version + '\n')
            if '-o' in argv:
                artifact = Path(argv[argv.index('-o') + 1])
                artifact.write_bytes(b'native executable')
                artifact.chmod(0o755)
                if mutation == 'compile-symlink':
                    saved = artifact.with_name('saved')
                    artifact.rename(saved)
                    artifact.symlink_to(saved)
                elif mutation == 'compile-nonexecutable':
                    artifact.chmod(0o644)
                elif mutation == 'later-compiler' and compiler == native:
                    (output / 'production/native').write_bytes(b'replaced during second compiler')
                return subprocess.CompletedProcess(argv, 0)
            mode = argv[1] if len(argv) > 1 else 'positive'
            executed.append((compiler.parent.name, mode))
            if mode == 'positive':
                kwargs['stdout'].write(subject.SENTINEL)
                code = 0
            else:
                marker = dict(zip(('false-typed', 'false-mixed', 'false-byte'),
                    ('FALSE_PROPERTY_TYPED_BIN_RETAINED', 'FALSE_PROPERTY_MIXED_BIN_RETAINED',
                     'FALSE_PROPERTY_BYTE_BIN_RETAINED')))[mode]
                kwargs['stderr'].write('panic: ' + marker + '\n')
                code = 101
            if mutation == mode:
                compiler.write_bytes(b'replaced executable')
            elif mutation == mode + '-symlink':
                saved = compiler.with_name('saved')
                compiler.rename(saved)
                compiler.symlink_to(saved)
            return subprocess.CompletedProcess(argv, code)

        identity = {'path': str(production), 'sha256': kani.sha(production), 'version': 'production rustc'}
        with patch.object(subject.kani, 'KANI', root / 'tool'), \
             patch.object(subject.native_witness, 'compiler_identity', return_value=identity), \
             patch.object(subject.native_witness, 'environment', return_value={}), \
             patch.object(subject.subprocess, 'run', side_effect=execute):
            result = subject.native(output)
        return result, executed

    def test_both_compilers_execute_all_four_controls_and_seal_the_original_binary(self):
        with tempfile.TemporaryDirectory() as folder:
            records, executed = self.pipeline(Path(folder))
            self.assertEqual(len(executed), 8)
            self.assertEqual(set(records), {'production', 'kani-native'})
            for name, record in records.items():
                self.assertEqual(record['files']['native'], kani.sha(Path(folder) / 'out' / name / 'native'))
                self.assertEqual(set(record['false_property_exits'].values()), {101})

    def test_artifact_substitution_is_refused_before_execution_and_after_every_phase(self):
        for mutation in ('compile-symlink', 'compile-nonexecutable', 'positive',
                         'positive-symlink', 'false-typed', 'false-mixed', 'false-byte',
                         'false-byte-symlink', 'later-compiler'):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as folder:
                with self.assertRaisesRegex(RuntimeError, 'native executable|Native executable'):
                    self.pipeline(Path(folder), mutation)


if __name__ == '__main__':
    unittest.main()
