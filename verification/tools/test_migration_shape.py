from copy import deepcopy
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kani_obligations
import migration_shape as subject


class MigrationShapeAdmission(unittest.TestCase):
    def test_selected_helpers_and_reversible_bound_exposure(self):
        original = subject.source_items()
        selected = subject.specialized_source()
        restored = selected.replace(subject.SPECIALIZED, subject.SIGNATURE).replace('{\n', '{\n' + subject.BOUND_LINE, 1)
        self.assertEqual(restored, original['child_sizes'])
        self.assertIn('.map(|index| base + u64::from((index as u64) < extra))', selected)
        self.assertIn('.collect()', selected)
        self.assertIn('stable sorted-builder shape', selected)

    def test_nonroot_node_minimum_and_distinct_nonroot_constructor_are_explicit(self):
        self.assertIn('#[ensures(!root ==> fanout@ / 2 <= result@.len())]',
                      (subject.PROOFS / 'vector.attrs').read_text())
        self.assertIn('sum_with_separators(32, 255, false, 15, 31)',
                      (subject.PROOFS / 'clients.rs').read_text())

    def test_all_production_fanouts_have_exact_positive_harnesses(self):
        subject.audit_proofs()
        self.assertEqual(subject.FANOUTS, tuple(range(4, 33, 2)))
        self.assertEqual(len(subject.KANI_SUITES['height']), 15)
        required = kani_obligations.required('migration-shape-height',
            {'proofs::' + name for name in subject.KANI_SUITES['height']}, manifest=subject.manifest('height'))
        for assertions in required.values():
            self.assertEqual(sum(o.category == 'assertion' for o in assertions), 4)
            self.assertEqual(sum(o.category == 'cover' for o in assertions), 2)

    def test_source_drift_refused_even_for_unrelated_builder_code(self):
        with tempfile.TemporaryDirectory() as name:
            changed = Path(name) / 'map_build.rs'
            changed.write_text(subject.PRODUCT.read_text() + '\n// changed source\n')
            with patch.object(subject, 'PRODUCT', changed), self.assertRaisesRegex(RuntimeError, 'production source changed'):
                subject.source_items()

    def test_checked_helpers_cannot_hide_assumptions_after_resealing(self):
        for attribute in ('#[trusted]', '#[creusot_std::prelude::ignore]', '#[cfg_attr(test, trusted)]'):
            with self.subTest(attribute=attribute), tempfile.TemporaryDirectory() as name:
                proof = Path(name)
                for source in subject.PROOFS.iterdir():
                    if source.is_file():
                        (proof / source.name).write_bytes(source.read_bytes())
                client = proof / 'clients.rs'
                client.write_text(client.read_text() + '\n' + attribute + '\nfn extra() {}\n')
                cfg = deepcopy(subject.pin())
                cfg['proof_files']['clients.rs'] = subject.kani.sha(client)
                with patch.object(subject, 'PROOFS', proof), patch.object(subject, 'pin', return_value=cfg), \
                     self.assertRaisesRegex(RuntimeError, 'unchecked proof helper'):
                    subject.audit_proofs()

    def test_changed_fanout_coverage_refused_after_file_resealing(self):
        with tempfile.TemporaryDirectory() as name:
            proof = Path(name)
            for source in subject.PROOFS.iterdir():
                if source.is_file():
                    (proof / source.name).write_bytes(source.read_bytes())
            file = proof / 'height.rs'
            file.write_text(file.read_text().replace('check_height(4, 31);', 'check_height(4, 30);'))
            cfg = deepcopy(subject.pin())
            cfg['proof_files']['height.rs'] = subject.kani.sha(file)
            with patch.object(subject, 'PROOFS', proof), patch.object(subject, 'pin', return_value=cfg), \
                 self.assertRaisesRegex(RuntimeError, 'case coverage changed'):
                subject.audit_proofs()

    def test_std_law_changes_refused_with_generic_pin_resealed(self):
        with tempfile.TemporaryDirectory() as name:
            proof = Path(name)
            for source in subject.PROOFS.iterdir():
                if source.is_file():
                    (proof / source.name).write_bytes(source.read_bytes())
            file = proof / 'stdlib.rs'
            file.write_text(file.read_text().replace('self@ + rhs@ - 1', 'self@ + rhs@'))
            cfg = deepcopy(subject.pin())
            cfg['proof_files']['stdlib.rs'] = subject.kani.sha(file)
            with patch.object(subject, 'PROOFS', proof), patch.object(subject, 'pin', return_value=cfg), \
                 self.assertRaisesRegex(RuntimeError, 'standard leaf changed'):
                subject.audit_proofs()

    def test_semantic_controls_preserve_complete_original_targets(self):
        ordinary = subject.sources('distribution')
        for control in ('remainder', 'occupancy', 'separators'):
            with self.subTest(control=control):
                changed = subject.sources(control)
                self.assertEqual(changed['src/lib.rs'], ordinary['src/lib.rs'])
                self.assertEqual(changed['src/stdlib.rs'], ordinary['src/stdlib.rs'])
                self.assertIn(subject.sources('distribution')['src/proof.rs'].split(b'pub fn checked', 1)[1].split(b'use creusot_std', 1)[0],
                              changed['src/proof.rs'])

    def test_erasure_control_changes_only_checked_remainder_expression(self):
        ordinary = subject.sources('distribution')
        changed = subject.sources('erasure')
        self.assertEqual(ordinary['src/lib.rs'], changed['src/lib.rs'])
        self.assertEqual(ordinary['src/proof.rs'], changed['src/proof.rs'].replace(
            b'base + u64::from((index as u64) <= extra)', b'base + u64::from((index as u64) < extra)'))

    def test_canonical_source_gate_refuses_resealed_stage_or_same_byte_symlink(self):
        for symlink in (False, True):
            with self.subTest(symlink=symlink), tempfile.TemporaryDirectory() as name:
                out = Path(name)
                subject.stage(out, 'distribution')
                path = out / 'src/lib.rs'
                if symlink:
                    target = out / 'original.rs'
                    path.rename(target)
                    path.symlink_to(target)
                else:
                    path.write_text(path.read_text().replace('payload % children as u64', 'payload / children as u64'))
                with self.assertRaisesRegex(RuntimeError, 'canonical stage changed'):
                    subject.verify_stage(out, 'distribution')

    def test_missing_or_unreachable_source_assertions_and_covers_reject(self):
        key = 'migration-shape-wrong-height'
        required = kani_obligations.required(key, {'proofs::wrong_height'}, manifest=subject.manifest('wrong-height'))['proofs::wrong_height']
        false = next(o for o in required if o.description == ('"NEGATIVE_SHAPE_WRONG_HEIGHT"',))
        checks = [o.check('Failure' if o == false else None) for o in required]
        subject.register('wrong-height')
        report = {'tools': {'kani': subject.kani.PIN['version'], 'rustc': subject.kani.PIN['rustc_version'],
                           'cbmc': subject.kani.PIN['cbmc_version'] + ' fixture'},
                  'metadata': {'target': subject.kani.PIN['target']},
                  'verification_results': {'summary': {'status': 'completed', 'executed': 1,
                      'total_harnesses': 1, 'successful': 0, 'failed': 1},
                      'results': [{'harness_id': 'proofs::wrong_height', 'status': 'Failure', 'checks': checks}]}}
        subject.kani.validate_report(report, key, 1, manifest=subject.manifest('wrong-height'))
        for index in range(len(checks)):
            with self.subTest(index=index):
                for change in ('remove', 'unreachable'):
                    changed = deepcopy(report)
                    selected = changed['verification_results']['results'][0]['checks']
                    if change == 'remove':
                        del selected[index]
                    else:
                        selected[index]['status'] = 'Unreachable'
                    with self.assertRaises(RuntimeError):
                        subject.kani.validate_report(changed, key, 1, manifest=subject.manifest('wrong-height'))

    def test_entire_imported_tool_support_closure_is_captured(self):
        captured = set(subject.inputs())
        tools = subject.ROOT / 'verification/tools'
        for name in ('buddy_fragments.py', 'equality_bridge.py', 'standard_contracts.py',
                     'kani_install.toml', 'creusot.nix'):
            self.assertIn(tools / name, captured)
        self.assertTrue(all(path.suffix in ('.py', '.toml', '.nix', '.patch') for path in
                            captured if path.parent == tools))

    def test_audit_prints_exact_raw_copy_without_original_reports(self):
        with tempfile.TemporaryDirectory() as name:
            directory = Path(name)
            out = directory / 'producer'
            original = out / 'verif/page_pool_creusot_rlib'
            for function in subject.EXPECTED:
                target = original / 'proof' / function.replace('/proof.json', '.coma')
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text('raw checked ' + function)
                report = original / 'proof' / function
                report.parent.mkdir(parents=True, exist_ok=True)
                report.write_text('{"original":true}')
            before = {p.relative_to(out): p.read_bytes() for p in out.rglob('*') if p.is_file()}
            scratch = directory / 'fresh'
            def consume(proof_root, expected, tool, **kwargs):
                self.assertEqual(proof_root, scratch / 'translation/proof')
                self.assertEqual(expected, subject.EXPECTED)
                self.assertFalse(any(kwargs['translation_root'].rglob('proof.json')))
                for relative, content in before.items():
                    if relative.suffix == '.coma':
                        raw = relative.relative_to('verif/page_pool_creusot_rlib')
                        self.assertEqual((scratch / 'translation' / raw).read_bytes(), content)
                return 'fresh-independent-inventory'
            with patch.object(subject.creusot_report, 'goal_inventory', side_effect=consume):
                self.assertEqual(subject.inventory(out, scratch=scratch), 'fresh-independent-inventory')
            self.assertEqual(before, {p.relative_to(out): p.read_bytes() for p in out.rglob('*') if p.is_file()})

    def test_kani_commands_keep_cap_safety_and_exact_populations(self):
        for suite in subject.KANI_SUITES:
            command = subject.kani_command(Path('/tmp/shape-fixture'), suite)
            self.assertIn('90s', command)
            self.assertIn('--exact', command)
            self.assertFalse(any('no-' in arg and 'overflow' in arg for arg in command))
            self.assertEqual(command.count('--harness'), len(subject.KANI_SUITES[suite]))


if __name__ == '__main__':
    unittest.main()
