"""Admission tests for the Takt retry producer. Synthetic reports never qualify a run."""
import copy
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import takt_retry as t


class TaktRetry(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.manifest = t.audit_source()

    def test_exact_engine_decisions_and_memory_fields(self):
        staged, fragments = t.source(), t.fragments()
        for path, signatures in (
            (t.ENGINE, ('fn retry_candidate(', 'pub fn resume(', 'fn resume_node(', 'fn replay_allowed(',
                        'fn consume<F:', 'fn start_call<F:', 'fn expire_attempt<F:', 'fn fail<F:',
                        'fn shared_failure(', 'fn exit_physical(', 'fn wake_node(',
                        'fn apply_reply_to<const', 'pub(crate) fn resolution_task(', 'pub fn resolve(',
                        'pub(crate) fn apply_resolution(', 'pub fn attach_address(', 'pub fn clear_address(')),
            (t.TYPES, ('impl Backoff {', 'impl Request {')),
            (t.MEMORY, ('pub(crate) struct Task<', 'pub(crate) struct SavedRequest {',
                        'pub(crate) enum StoredOption<T>', 'impl<T> StoredOption<T> {')),
        ):
            for signature in signatures:
                with self.subTest(signature=signature):
                    self.assertEqual(staged.count(t.complete_item(path.read_text(), signature)), 1)
        for key in ('PREPARE', 'RETAIN', 'BIND'):
            self.assertIn(fragments[key], t.ENGINE.read_text())
            self.assertEqual(staged.count(fragments[key]), 1)
        self.assertIn('if !Self::replay_allowed(&n, now)', fragments['PREPARE'])
        self.assertIn('request.retain()', fragments['RETAIN'])
        self.assertIn('task.attempt != target.attempt', fragments['BIND'])
        self.assertNotIn('// SDK_', staged)

    def test_reviewed_inventory_rejects_edit_or_lost_harness(self):
        original = t.kani.sha
        for path in (*t.PRODUCTS, *t.PROOFS.glob('*.rs')):
            self.assertIn(path, t.inputs())
            with self.subTest(path=path), patch.object(t.kani, 'sha', side_effect=lambda p: '0' * 64 if p == path else original(p)):
                with self.assertRaisesRegex(RuntimeError, 'Takt retry .* changed'):
                    t.audit_source()
        shortened = {**t.SUITES, 'positive': t.SUITES['positive'][:-1]}
        with patch.object(t, 'SUITES', shortened), self.assertRaisesRegex(RuntimeError, 'harness/source'):
            t.audit_source()

    def report(self, suite):
        names = t.SUITES[suite]
        key = t.register(suite)
        inventory = t.kani.kani_obligations.required(key, set(names), manifest=self.manifest)
        code = int(suite in t.NEGATIVES)
        rows = []
        for name, obligations in inventory.items():
            checks = [item.check() for item in obligations]
            if code:
                marker, = [row for row in checks if row['description'].strip('"') == t.NEGATIVES[suite]]
                marker['status'] = 'Failure'
            rows.append({'harness_id': name, 'status': 'Failure' if code else 'Success', 'checks': checks})
        report = {
            'tools': {'kani': t.kani.PIN['version'], 'rustc': t.kani.PIN['rustc_version'],
                      'cbmc': t.kani.PIN['cbmc_version'] + ' fixture'},
            'metadata': {'target': t.kani.PIN['target']},
            'verification_results': {
                'results': rows, 'summary': {'total_harnesses': len(names), 'executed': len(names),
                'successful': len(names) - code, 'failed': code, 'status': 'completed'}}}
        t.kani.validate_report(report, key, code, manifest=self.manifest)
        return report

    def test_positive_requires_exact_expiry_covers_and_all_assertions(self):
        report = self.report('positive')
        rows = report['verification_results']['results']
        self.assertEqual({row['harness_id']: (len(row['checks']), sum(c['category'] == 'cover'
                          for c in row['checks'])) for row in rows},
                         {'manual_admission': (8, 5), 'automatic_admission': (11, 7),
                          'saved_retry': (12, 3), 'reconcile': (8, 2), 'address_binding': (9, 2)})
        for category, status in (('cover', 'Unsatisfied'), ('assertion', 'Unreachable')):
            bad = copy.deepcopy(report)
            checks = bad['verification_results']['results'][0]['checks']
            next(item for item in checks if item['category'] == category)['status'] = status
            with self.assertRaises(RuntimeError):
                t.kani.validate_report(bad, t.register('positive'), 0, manifest=self.manifest)
        rows.pop()
        with self.assertRaises(RuntimeError):
            t.kani.validate_report(report, t.register('positive'), 0, manifest=self.manifest)

    def test_negative_requires_the_exact_counterexample_and_successful_setup(self):
        for suite in t.NEGATIVES:
            for change in ('wrong_site', 'bad_setup', 'timeout'):
                with self.subTest(suite=suite, change=change):
                    report = self.report(suite)
                    run = report['verification_results']
                    checks = run['results'][0]['checks']
                    self.assertEqual(len(checks), 2)
                    if change == 'wrong_site':
                        checks[0]['status'], checks[1]['status'] = checks[1]['status'], checks[0]['status']
                    elif change == 'bad_setup':
                        next(c for c in checks if c['status'] == 'Success')['status'] = 'Unreachable'
                    else:
                        run['summary']['status'] = 'timeout'
                    with self.assertRaises(RuntimeError):
                        t.kani.validate_report(report, t.register(suite), 1, manifest=self.manifest)

    def test_revalidation_replays_diagnostics_manifest_and_sealed_inputs(self):
        with tempfile.TemporaryDirectory() as name:
            out = Path(name)
            (out / 'main.rs').write_text(t.source())
            (out / 'result.json').write_text(json.dumps(self.report('positive')))
            (out / 'run.log').write_text('')
            inputs = {'factory': 'factory', 'sdk': 'sdk', 'binaries': {}, 'suite': 'positive',
                      'staged': {'main.rs': t.kani.sha(out / 'main.rs')}}
            (out / 'inputs.json').write_text(json.dumps(inputs))
            result = t.qualify(out, 'positive', 0)
            digest = t.checkpoint_seal.capture(out, kind='takt-retry', qualification=result)
            with patch.object(t, 'declaration', return_value=inputs):
                self.assertEqual(t.revalidate(out, 'positive', digest), result)
                with self.assertRaisesRegex(RuntimeError, 'checkpoint seal'):
                    t.revalidate(out, 'positive', '0' * 64)
                (out / 'run.log').write_text('error: incomplete check\n')
                with self.assertRaisesRegex(RuntimeError, 'Checkpoint artifact'):
                    t.revalidate(out, 'positive', digest)
                (out / t.checkpoint_seal.NAME).unlink()
                resealed = t.checkpoint_seal.capture(out, kind='takt-retry', qualification=result)
                with self.assertRaisesRegex(RuntimeError, 'Fatal verifier diagnostic'):
                    t.revalidate(out, 'positive', resealed)

    def test_all_harnesses_use_isolated_pinned_toolchain_and_default_checks(self):
        out = Path('/fixture')
        for suite, harnesses in t.SUITES.items():
            args = t.command(out, suite)
            selected = tuple(args[i + 1] for i, flag in enumerate(args) if flag == '--harness')
            self.assertEqual(selected, harnesses)
            self.assertIn('--exact', args)
            self.assertEqual(args[args.index('--harness-timeout') + 1],
                             '360s' if suite == 'positive' else '180s')
            self.assertFalse(any(flag.startswith('--no-') for flag in args))
        selected = {k: k for k in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN')}
        with patch.object(t.kani, 'environment', return_value={**selected, 'LD_PRELOAD': 'ambient'}):
            env = t.environment(out)
        self.assertNotIn('LD_PRELOAD', env)
        for key in ('CARGO_HOME', 'CARGO_TARGET_DIR', 'TMPDIR'):
            self.assertTrue(Path(env[key]).is_relative_to(out))
