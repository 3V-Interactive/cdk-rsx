"""Source correspondence and exact control admission for stable authority."""
from contextlib import ExitStack
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import stable_authority as subject


class StableAuthorityAdmission(unittest.TestCase):
    def report(self, output, suite):
        manifest = subject.tomllib.loads(subject.MANIFEST.read_text())
        required = subject.kani.kani_obligations.required(subject.key(suite), subject.SUITES[suite][1], manifest=manifest)
        results = []
        for name, obligations in required.items():
            checks = [obligation.check() for obligation in obligations]
            if suite in subject.NEGATIVES:
                if suite == 'duplicate-negative':
                    source = (output / 'main.rs').read_text()
                    start = source.index(subject.LEASE_ASSERTION)
                    checks.append({'category': 'assertion', 'status': 'Failure',
                        'description': subject.NEGATIVES[suite],
                        'location': {'file': str(output / 'main.rs'),
                            'line': str(source.count('\n', 0, start) + 1), 'column': '9'}})
                else:
                    target = next(check for check in checks if subject.NEGATIVES[suite] in check['description'])
                    target['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if suite in subject.NEGATIVES else 'Success', 'checks': checks})
        count = len(results)
        report = {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
            'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'}, 'metadata': {'target': subject.kani.PIN['target']},
            'verification_results': {'summary': {'status': 'completed', 'executed': count, 'total_harnesses': count,
                'successful': 0 if suite in subject.NEGATIVES else count,
                'failed': count if suite in subject.NEGATIVES else 0}, 'results': results}}
        return report, manifest

    def test_complete_source_items_are_copied_and_staged_mutation_cannot_self_authorize(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            subject.stage(output, 'leases')
            subject.verify_stage(output, 'leases')
            source = (output / 'main.rs').read_text()
            actual = subject.complete_item(subject.PRODUCT.read_text(), 'impl<M: Memory> Arena<M>')
            for signature in ('pub fn hylix_memory(', 'pub fn into_memory('):
                self.assertIn(subject.complete_item(actual, signature), source)
            self.assertEqual(source.count('impl Drop for ProviderLease'), 1)
            (output / 'main.rs').write_text(source.replace(subject.LEASE_ASSERTION,
                subject.LEASE_ASSERTION.replace('!self.shared', 'self.shared')))
            with self.assertRaisesRegex(RuntimeError, 'exact selected source changed'):
                subject.verify_stage(output, 'leases')

    def test_identical_byte_staged_alias_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            subject.stage(output, 'leases')
            path = output / 'main.rs'
            real = output / 'same.rs'
            path.rename(real)
            path.symlink_to(real)
            with self.assertRaisesRegex(RuntimeError, 'exact selected source changed'):
                subject.verify_stage(output, 'leases')

    def test_every_suite_has_independent_reachable_source_obligations(self):
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            output = Path(directory)
            stack.enter_context(patch.dict(subject.kani.EXPECTED_HARNESSES))
            stack.enter_context(patch.dict(subject.kani.NEGATIVE_CONTROLS))
            subject.register()
            for suite in subject.SUITES:
                subject.stage(output, suite)
                report, manifest = self.report(output, suite)
                subject.kani.validate_report(report, subject.key(suite), 1 if suite in subject.NEGATIVES else 0, manifest=manifest)
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'].pop(0)
                with self.subTest(suite=suite), self.assertRaises(RuntimeError):
                    subject.kani.validate_report(changed, subject.key(suite), 1 if suite in subject.NEGATIVES else 0, manifest=manifest)

    def test_duplicate_failure_must_be_at_the_actual_sdk_assertion(self):
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            output = Path(directory)
            subject.stage(output, 'duplicate-negative')
            report, manifest = self.report(output, 'duplicate-negative')
            stack.enter_context(patch.dict(subject.kani.EXPECTED_HARNESSES))
            stack.enter_context(patch.dict(subject.kani.NEGATIVE_CONTROLS))
            subject.register()
            (output / 'result.json').write_text(json.dumps(report))
            (output / 'run.log').write_text('')
            subject.validate(output, 'duplicate-negative', 1, manifest)
            for field, value in (('line', '1'), ('column', '1'), ('file', str(output / 'other.rs'))):
                changed = copy.deepcopy(report)
                changed['verification_results']['results'][0]['checks'][-1]['location'][field] = value
                (output / 'result.json').write_text(json.dumps(changed))
                with self.subTest(field=field), self.assertRaisesRegex(RuntimeError, 'actual admission assertion'):
                    subject.validate(output, 'duplicate-negative', 1, manifest)

    def test_native_manifest_paths_relocate_without_changing_the_source(self):
        source = (subject.NATIVE / 'Cargo.toml').read_text()
        staged = subject.native_sources()
        self.assertEqual(staged['main.rs'], (subject.NATIVE / 'main.rs').read_bytes())
        self.assertEqual(staged['Cargo.lock'], (subject.NATIVE / 'Cargo.lock').read_bytes())
        self.assertEqual(staged['Cargo.toml'].decode().replace(str(subject.ROOT / 'cdk-rsx') + '/', '../../../../cdk-rsx/'), source)

    def test_physical_owner_compile_rejection_is_exact(self):
        with tempfile.TemporaryDirectory() as directory:
            project = Path(directory)
            (project / 'duplicate.rs').write_text('fn main() {\n drop(provider);\n}\n')
            message = {'reason': 'compiler-message', 'message': {'level': 'error', 'code': {'code': 'E0382'},
                'message': 'use of moved value: `provider`', 'spans': [{'is_primary': True,
                    'file_name': 'duplicate.rs', 'line_start': 2}]}}
            stderr = 'could not compile `stable-authority-native` (bin "stable-authority-duplicate") due to 1 previous error'
            subject.validate_duplicate_compile(json.dumps(message), stderr, 101, project)
            for changed in ('E0505', 'E0433'):
                mutant = copy.deepcopy(message)
                mutant['message']['code']['code'] = changed
                with self.assertRaisesRegex(RuntimeError, 'designated move'):
                    subject.validate_duplicate_compile(json.dumps(mutant), stderr, 101, project)
            with self.assertRaises(RuntimeError):
                subject.validate_duplicate_compile(json.dumps(message) + '\n' + json.dumps(message), stderr, 101, project)

    def test_dependency_inventory_records_all_files_and_rejects_external_aliases(self):
        with tempfile.TemporaryDirectory() as directory, patch.object(subject.kani, 'TEMP', Path(directory)):
            home = Path(directory) / 'product-cargo-home/registry/src/pinned/package'
            home.mkdir(parents=True)
            (home / 'Cargo.toml').write_text('package')
            (home / 'data.txt').write_text('compile-time data')
            project = Path(directory) / 'project'
            graph = {'packages': [{'id': 'project', 'manifest_path': str(project / 'Cargo.toml')},
                                  {'id': 'dependency', 'manifest_path': str(home / 'Cargo.toml')}],
                     'resolve': {'nodes': [{'id': 'project', 'deps': [{'pkg': 'dependency'}]},
                                            {'id': 'dependency', 'deps': []}]}}
            before = subject.native_sdk.dependency_snapshot(graph, Path(directory) / 'project')
            self.assertIn(str(home / 'data.txt'), before)
            (home / 'data.txt').write_text('changed')
            self.assertNotEqual(before, subject.native_sdk.dependency_snapshot(graph, Path(directory) / 'project'))
            (home / 'alias').symlink_to(subject.PRODUCT)
            with self.assertRaisesRegex(RuntimeError, 'Symlinked'):
                subject.native_sdk.dependency_snapshot(graph, Path(directory) / 'project')


if __name__ == '__main__': unittest.main()
