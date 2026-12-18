"""Admission/source regressions, separate from the actual migration proof."""
from pathlib import Path
import json, os, tempfile, unittest
from unittest.mock import patch
import migration_reuse as m

class MigrationReuseAdmission(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(dir=m.kani.TEMP)
        self.addCleanup(temp.cleanup); self.out = Path(temp.name)
    def test_complete_production_builder_and_drain_retained(self):
        parts = m.source_items(); stage = m.sources('attempt')
        restored = stage['map/build.rs'].decode().replace('use crate::std;\n', '', 1)
        self.assertEqual(restored[:len(m.BUILD.read_text())], m.BUILD.read_text())
        self.assertIn('mod reuse_step', restored[len(m.BUILD.read_text()):])
        native = m.sources('native')['map/build.rs'].decode().replace('use crate::std;\n', '', 1)
        self.assertEqual(native, m.BUILD.read_text())
        self.assertIn(parts['leaf'], stage['main.rs'].decode())
        self.assertIn(parts['geometry'], stage['main.rs'].decode())
    def test_every_authored_helper_is_in_the_independent_inventory(self):
        m.register()
        counts = {suite: [len(v) for v in m.kani.kani_obligations.required(
            'migration-reuse-' + suite, hs, manifest=m.pin()).values()]
            for suite, hs in m.SUITES.items()}
        self.assertEqual(counts, {'release': [13], 'release-negative': [12],
                                  'mapper': [21], 'mapper-negative': [20],
                                  'attempt': [22], 'observer': [2], 'negative': [21]})
    def test_release_cut_uses_actual_next_and_stops_before_mapper(self):
        stage = m.sources('release')
        self.assertEqual(stage, m.sources('release-negative'))
        self.assertEqual(stage, m.sources('attempt'))
        build = stage['map/build.rs'].decode()
        cut = m.complete_item(build, 'fn source_release_at_separator(')
        handoff = m.complete_item(build, 'fn take_separator(')
        mapping = m.complete_item(build, 'fn source_release_then_map(')
        for path in (cut, mapping):
            self.assertEqual(path.count('completed_child(fields, added)'), 1)
            self.assertEqual(path.count('take_separator(&mut source, fields[2])'), 1)
        self.assertEqual(handoff.count('source.next()'), 1)
        self.assertNotIn('.allocate(', cut + handoff)
        self.assertNotIn('.deallocate(', cut + handoff)
        self.assertEqual(stage, m.sources('mapper'))
        self.assertNotIn('map_value(', cut + handoff)
        self.assertEqual(mapping.count('map_value('), 1)
        self.assertNotIn('source.next()', mapping)
        cases = (m.PROOFS / 'cases.rs').read_text()
        self.assertEqual(cases.count('source_release_at_separator('), 2)
        self.assertEqual(cases.count('source_release_then_map('), 2)
    def test_release_and_mapper_witnesses_and_designated_failures_are_mandatory(self):
        m.register()
        for suite, code in [('release', 0), ('release-negative', 1), ('mapper', 0), ('mapper-negative', 1)]:
            name, = m.SUITES[suite]
            key = 'migration-reuse-' + suite
            inventory = m.kani.kani_obligations.required(key, {name}, manifest=m.pin())
            checks = [item.check() for item in inventory[name]]
            if code:
                expected = m.RELEASE_NEGATIVE if suite == 'release-negative' else m.MAPPER_NEGATIVE
                marker, = [c for c in checks if c['description'].strip('"') == expected]
                marker['status'] = 'Failure'
            report = {
                'tools': {'kani': m.kani.PIN['version'], 'rustc': m.kani.PIN['rustc_version'],
                          'cbmc': m.kani.PIN['cbmc_version'] + ' synthetic'},
                'metadata': {'target': m.kani.PIN['target']},
                'verification_results': {
                    'results': [{'harness_id': name, 'status': 'Failure' if code else 'Success',
                                 'checks': checks}],
                    'summary': {'total_harnesses': 1, 'executed': 1, 'successful': 1 - code,
                                'failed': code, 'status': 'completed'}}}
            m.kani.validate_report(report, key, code, manifest=m.pin())
            if code:
                marker['status'] = 'Success'
                next(c for c in checks if c is not marker)['status'] = 'Failure'
            else:
                next(c for c in checks if c['category'] == 'cover')['status'] = 'Unsatisfied'
            with self.assertRaises(RuntimeError):
                m.kani.validate_report(report, key, code, manifest=m.pin())
    def test_actual_finished_source_release_cannot_be_resealed(self):
        m.stage(self.out, 'attempt'); p = self.out / 'map/build.rs'
        p.write_bytes(p.read_bytes().replace(b'storage.deallocate(finished.block)', b'storage.deallocate(Block::NULL)'))
        with self.assertRaisesRegex(RuntimeError, 'canonical complete stage differs'): m.verify_stage(self.out, 'attempt')
    def test_model_and_old_vector_are_explicit_pinned_inputs(self):
        self.assertIn(m.VECTOR, m.inputs())
        original = m.kani.sha
        for p in (m.VECTOR, m.PROOFS / 'support.rs'):
            with self.subTest(path=p), patch.object(m.kani, 'sha', side_effect=lambda x: '0' * 64 if x == p else original(x)):
                with self.assertRaisesRegex(RuntimeError, 'authored source/vector pins changed'): m.source_items()
    def test_environment_does_not_inherit_wrappers(self):
        selected = {k: 'known-' + k for k in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN')}
        with patch.object(m.kani, 'environment', return_value=selected):
            env = m.environment(self.out)
            with patch.dict(os.environ, {'RUSTC_WRAPPER': 'poison', 'RUSTFLAGS': 'poison'}): self.assertEqual(env, m.environment(self.out))
        self.assertNotIn('RUSTC_WRAPPER', env)
    def test_normal_kani_budget_and_safety_remain(self):
        cases = (m.PROOFS / 'cases.rs').read_text()
        for suite in ('release', 'release-negative', 'mapper', 'mapper-negative', 'attempt', 'negative'):
            command = m.command(self.out, suite)
            expected = '180s' if suite in ('mapper', 'mapper-negative') else '90s'
            self.assertEqual(command[command.index('--harness-timeout') + 1], expected)
            self.assertFalse(any(v.startswith('--no-') for v in command))
            name, = m.SUITES[suite]
            self.assertIn('#[kani::unwind(9)]\nfn ' + name.split('::')[-1] + '(', cases)
            self.assertEqual(command[-3:], ['--cbmc-args', '--unwindset', m.DRAIN_LOOP + ':3'])
    def test_common_admission_closure_is_captured(self):
        self.assertTrue(set(m.proof_admission.INPUTS) <= set(m.inputs()))
        self.assertTrue(set(m.recorded_process.INPUTS) <= set(m.inputs()))
        self.assertNotIn(m.ROOT / 'verification/tools/ashroot_planner.py', m.inputs())
    def test_cap_is_explicitly_unqualified_and_requires_real_timeout(self):
        name = next(iter(m.SUITES['attempt']))
        report = {'harness_metadata': [{'pretty_name': name}],
            'error_details': [{'harness_id': name, 'has_errors': True, 'error_type': 'unknown_failure', 'exit_status': 'timeout'}],
            'verification_results': {'results': [{'harness_id': name, 'status': 'Failure', 'duration_ms': 90001, 'checks': []}],
                'summary': {'total_harnesses': 1, 'executed': 1, 'successful': 0, 'failed': 1, 'status': 'completed'}}}
        (self.out / 'result.json').write_text(json.dumps(report))
        status = m.capped_result(self.out, 'attempt', 1)
        self.assertEqual(status['status'], 'UNQUALIFIED_HARNESS_CAP')
        self.assertIs(status['downstream_contract'], False)
        for suite in ('release', 'release-negative', 'mapper', 'mapper-negative'):
            with self.assertRaisesRegex(RuntimeError, 'joined-attempt exit'):
                m.capped_result(self.out, suite, 1)
        for code in [True, False, 0, 2, -15]:
            with self.subTest(code=code), self.assertRaises(RuntimeError): m.capped_result(self.out, 'attempt', code)
        report['error_details'][0]['exit_status'] = 'error'
        (self.out / 'result.json').write_text(json.dumps(report))
        with self.assertRaises(RuntimeError): m.capped_result(self.out, 'attempt', 1)
    def test_unknown_suite_is_rejected(self):
        with self.assertRaisesRegex(RuntimeError, 'unknown suite'): m.sources('unreviewed')

if __name__ == '__main__': unittest.main()
