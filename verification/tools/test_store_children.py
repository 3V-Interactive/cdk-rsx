from pathlib import Path
from unittest.mock import patch
import copy
import tempfile
import tomllib
import unittest
import store_children as subject


class StoreChildrenAdmission(unittest.TestCase):
    def setUp(self):
        self.enterContext(patch.dict(subject.kani.EXPECTED_HARNESSES))
        self.enterContext(patch.dict(subject.kani.NEGATIVE_CONTROLS))
        subject.register()

    def report(self, suite):
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        key = 'store-children-' + suite
        rows = subject.kani.kani_obligations.required(key, subject.kani.EXPECTED_HARNESSES[key], manifest=manifest)
        negative = suite in subject.NEGATIVES
        results = []
        for name, items in rows.items():
            checks = [item.check() for item in items]
            if negative:
                next(row for row in checks if subject.NEGATIVES[suite] in row['description'])['status'] = 'Failure'
            results.append({'harness_id': name, 'status': 'Failure' if negative else 'Success', 'checks': checks})
        return {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
            'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'}, 'metadata': {'target': subject.kani.PIN['target']},
            'verification_results': {'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1,
            'successful': 0 if negative else 1, 'failed': 1 if negative else 0}, 'results': results}}, manifest

    def test_actual_owner_and_slot_bodies_remain_complete(self):
        source, _ = subject.context()
        children = (subject.STORE / 'children.rs').read_text()
        for anchor in ('fn bind(', 'fn owner(', 'impl<M: ModuleMemory> ChildSlot<M>',
                       'impl<M: ModuleMemory> Drop for ChildSlot<M>'):
            self.assertIn(subject.complete_item(children, anchor), source)
        scope = (subject.STORE / 'scope.rs').read_text()
        for anchor in ('pub(crate) fn attach<M:', 'pub(crate) fn detach<M:',
                       'pub(crate) fn make_root<M:', "impl<'s> Scope<'s>"):
            self.assertIn(subject.complete_item(scope, anchor), source)
        self.assertIn(subject.complete_item((subject.STORE / 'backend.rs').read_text(), 'pub(crate) fn bind<M:'), source)
        self.assertNotIn('struct Core {', source)
        self.assertNotIn('physical containment outside supplied conversion seam', source)

    def test_allocator_and_helpers_are_captured(self):
        paths = set(subject.sources())
        for file in ('allocator.rs', 'backend.rs', 'observations.rs', 'support.rs'):
            self.assertIn(subject.PROOFS / 'kani' / file, paths)
        self.assertIn(Path(subject.lower.__file__), paths)
        self.assertIn(subject.lower.PROOFS / 'kani/carrier.rs', paths)
        self.assertIn(subject.SDK / 'cdk-rsx-memory-abi/src/rooted.rs', paths)
        manifest = tomllib.loads(subject.MANIFEST.read_text())
        self.assertEqual(set(manifest['files']),
            {str(path.relative_to(subject.ROOT / 'verification/proofs'))
             for path in (subject.PROOFS / 'kani').glob('*.rs')})

    def test_resealed_parent_and_pending_changes_reject(self):
        for old, new in (('            s.parent = owner;', '            s.parent = Identity::NONE;'),
                         ('        self.pending.borrow_mut().retain(|p| p.identity != id);',
                          '        self.pending.borrow_mut().clear();')):
            with self.subTest(old=old), tempfile.TemporaryDirectory() as name:
                output = Path(name)
                files, _ = subject.stage(output, 'ownership')
                path = output / 'main.rs'
                source = path.read_text()
                if source.count(old) != 1:
                    source = source.replace(old, new, 1)
                else:
                    source = subject.replace_once(source, old, new)
                path.write_text(source)
                files['main.rs'] = subject.kani.sha(path)
                subject.run_receipt.verify_staged(output, files)
                with self.assertRaisesRegex(RuntimeError, 'exact selected source changed'):
                    subject.verify_stage(output, 'ownership')

    def test_identical_staged_symlink_rejects(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name)
            subject.stage(output, 'observer')
            path = output / 'main.rs'
            original = output / 'original.rs'
            path.rename(original)
            path.symlink_to(original)
            with self.assertRaises(RuntimeError): subject.verify_stage(output, 'observer')

    def test_every_authored_obligation_is_required_and_reachable(self):
        for suite in subject.SUITES:
            report, manifest = self.report(suite)
            code = 1 if suite in subject.NEGATIVES else 0
            subject.validate_report(report, suite, code, manifest)
            checks = report['verification_results']['results'][0]['checks']
            for index in range(len(checks)):
                omitted = copy.deepcopy(report)
                del omitted['verification_results']['results'][0]['checks'][index]
                with self.assertRaises(RuntimeError): subject.validate_report(omitted, suite, code, manifest)
                unreachable = copy.deepcopy(report)
                unreachable['verification_results']['results'][0]['checks'][index]['status'] = 'Unreachable'
                with self.assertRaises(RuntimeError): subject.validate_report(unreachable, suite, code, manifest)

    def test_negative_must_fail_at_exact_property(self):
        suite = 'pending-negative'
        report, manifest = self.report(suite)
        check = next(row for row in report['verification_results']['results'][0]['checks'] if row['status'] == 'Failure')
        check['location']['line'] = str(int(check['location']['line']) + 1)
        with self.assertRaises(RuntimeError): subject.validate_report(report, suite, 1, manifest)


if __name__ == '__main__': unittest.main()
