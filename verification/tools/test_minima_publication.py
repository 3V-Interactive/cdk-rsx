from contextlib import ExitStack
from pathlib import Path
import copy, tempfile, tomllib, unittest
from unittest.mock import patch
import minima_publication as subject


class PublicationSourceAndReports(unittest.TestCase):
    def test_complete_actual_clear_and_claim_pages_bodies_are_unchanged(self):
        source = subject.complete_item(subject.minima_owner.PRODUCT.read_text(), 'impl<M: Memory> Shared<M>')
        context, fragments = subject.context()
        for signature in ('fn clear(', 'fn claim_pages('):
            exact = subject.complete_item(source, signature)
            self.assertIn(exact, context)
            self.assertIn(exact, fragments)
        self.assertNotIn('fn claim(&self)', context)
        self.assertNotIn('fn claim_into(', context)

    def test_both_actual_destination_implementations_are_preserved(self):
        source = subject.minima_owner.PRODUCT.read_text(); context, _ = subject.context()
        for signature in ('trait PageSink {', 'impl PageSink for PageDirectory', 'impl PageSink for RetainedVec<Page>'):
            self.assertIn(subject.complete_item(source, signature), context)
        self.assertIn('struct Shared<M>(core::marker::PhantomData<M>);', context)
        self.assertIn('use std::alloc::Global as Nyxus;', context)

    def test_memory_model_is_explicitly_call_only_and_source_zero_is_checked(self):
        support = (subject.PROOFS / 'kani/support.rs').read_text()
        self.assertIn('struct MemoryCalls', support)
        self.assertNotIn('bytes:', support)
        self.assertNotIn('copy_nonoverlapping', support)
        self.assertNotIn('write_bytes', support)
        self.assertIn('assert!(input[index] == 0', support)
        self.assertNotIn('assume(input[', support)
        self.assertIn('byte effects and physical authority remain imported Memory laws', subject.SCOPE)

    def test_observer_records_before_delegating_the_actual_sink(self):
        source = (subject.PROOFS / 'kani/support.rs').read_text()
        method = subject.complete_item(source, 'fn push_page(')
        self.assertLess(method.index('self.writes_at_push = self.writes.get();'), method.index('self.sink.push_page(page);'))
        self.assertIn('self.sink.reserve_pages(additional);', source)

    def test_full_byte_experiment_is_named_research_and_not_default(self):
        self.assertNotIn('byte-clear-research', subject.CORE)
        self.assertIn('byte-clear-research', subject.RESEARCH)
        self.assertIn('full three-page-image', subject.RESEARCH_SCOPE)
        self.assertNotIn('no physical bytes', subject.RESEARCH_SCOPE)
        files, _ = subject.staged('byte-clear-research')
        self.assertIn(b'byte-support.rs', files['main.rs'])
        files, _ = subject.staged('clear')
        self.assertNotIn(b'byte-support.rs', files['main.rs'])

    def test_changed_clear_offset_fails_even_after_staged_rehash(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name); subject.stage(output, 'clear'); subject.verify_stage(output, 'clear')
            path = output / 'main.rs'; source = path.read_text()
            source = source.replace('physical * BLOCK_BYTES + node * NODE_BYTES as u64', 'physical * BLOCK_BYTES + (node + 1) * NODE_BYTES as u64')
            path.write_text(source)
            with self.assertRaisesRegex(RuntimeError, 'exact source changed'): subject.verify_stage(output, 'clear')

    def test_unchanged_byte_staged_symlink_is_refused(self):
        with tempfile.TemporaryDirectory() as name:
            output = Path(name); subject.stage(output, 'linear')
            path = output / 'main.rs'; other = output / 'other.rs'; path.rename(other); path.symlink_to(other)
            with self.assertRaisesRegex(RuntimeError, 'exact source changed'): subject.verify_stage(output, 'linear')

    def test_every_suite_requires_full_authored_harness_and_helper_inventory(self):
        with ExitStack() as stack:
            stack.enter_context(patch.dict(subject.kani.EXPECTED_HARNESSES))
            stack.enter_context(patch.dict(subject.kani.NEGATIVE_CONTROLS)); subject.register()
            manifest = tomllib.loads(subject.MANIFEST.read_text())
            for suite, (_, names) in subject.SUITES.items():
                expected = subject.kani.kani_obligations.required('minima-publication-' + suite, names, manifest=manifest)
                for name, items in expected.items():
                    checks = [item.check() for item in items]
                    subject.kani.kani_obligations.validate(checks, items, name)
                    with self.subTest(suite=suite), self.assertRaises(RuntimeError):
                        subject.kani.kani_obligations.validate(checks[:-1], items, name)
                    if suite == 'rejected':
                        self.assertFalse(any(item.file.endswith('/support.rs') for item in items))
                    else:
                        self.assertTrue(any('source position' in str(item.description) or 'selected position' in str(item.description) for item in items))

    def test_negative_failure_is_exact_authored_location(self):
        with ExitStack() as stack:
            stack.enter_context(patch.dict(subject.kani.EXPECTED_HARNESSES))
            stack.enter_context(patch.dict(subject.kani.NEGATIVE_CONTROLS)); subject.register()
            manifest = tomllib.loads(subject.MANIFEST.read_text())
            for suite, (_, marker) in subject.NEGATIVES.items():
                required = subject.kani.kani_obligations.required('minima-publication-' + suite, subject.SUITES[suite][1], manifest=manifest)
                rows = []
                for name, items in required.items():
                    checks = [item.check() for item in items]
                    next(check for check in checks if marker in check['description'])['status'] = 'Failure'
                    rows.append({'harness_id': name, 'status': 'Failure', 'checks': checks})
                report = {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'], 'cbmc': subject.kani.PIN['cbmc_version'] + ' pinned'},
                    'metadata': {'target': subject.kani.PIN['target']},
                    'verification_results': {'summary': {'status': 'completed', 'executed': 1, 'total_harnesses': 1, 'successful': 0, 'failed': 1}, 'results': rows}}
                subject.validate_report(report, suite, 1, manifest)
                changed = copy.deepcopy(report); checks = changed['verification_results']['results'][0]['checks']
                target = next(check for check in checks if marker in check['description']); target['status'] = 'Success'
                false = copy.deepcopy(target); false['status'] = 'Failure'; false['location']['line'] = '1'; checks.append(false)
                with self.subTest(suite=suite), self.assertRaisesRegex(RuntimeError, 'designated source assertion'):
                    subject.validate_report(changed, suite, 1, manifest)

    def test_native_fixture_checks_all_bytes_and_both_real_destinations(self):
        source = (subject.PROOFS / 'native/main.rs').read_text()
        self.assertIn('owner.ensure_nodes(&mut arena, NODES_PER_BLOCK)', source)
        self.assertIn('linear.grow_to(BLOCK_BYTES)', source)
        self.assertEqual(source.count('read.iter().all(|&byte| byte == 0)'), 2)
        self.assertEqual(source.count('read.iter().all(|&byte| byte == 0x71)'), 2)
        paths = subject.inputs()
        self.assertIn(subject.PROOFS / 'native/domain.rs', paths)
        self.assertIn(subject.PROOFS / 'native/Cargo.lock', paths)


if __name__ == '__main__': unittest.main()
