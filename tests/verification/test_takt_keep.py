"""Source and report admission tests for the two-call KEEP check."""
from pathlib import Path
import unittest
from unittest.mock import patch

import takt_keep as t


class TaktKeep(unittest.TestCase):
    def test_complete_engine_and_reactor_checks_and_runtime_guards(self):
        staged = t.source()
        for path, signature in (
            (t.ENGINE, 'pub(crate) fn pending_upgrade('),
            (t.ENGINE, 'fn key(namespace:'),
            (t.ENGINE, 'fn work(e:'),
            (t.TRANSPORT, 'pub fn check_queued_reply_upgrade('),
            (t.TRANSPORT, "fn check_queued_replies<'a>("),
            (t.TRANSPORT, 'fn has_outbound_or_event_work('),
        ):
            with self.subTest(signature=signature):
                self.assertEqual(staged.count(t.complete_item(path.read_text(), signature)), 1)
        guards = t.fragments()
        runtime = t.RUNTIME.read_text()
        self.assertIn(guards['DRAIN'], runtime)
        for line in guards['ACCOUNTING'].splitlines():
            self.assertIn(line, runtime)
        self.assertIn(guards['PAUSE'].replace('!paused', '!cdk_rsx::dispatch::is_paused()'), runtime)
        self.assertNotIn('// SDK_', staged)

    def test_sdk_and_fixture_pins_are_enforced(self):
        t.audit_source()
        original = t.kani.sha
        for path in (*t.PRODUCTS, *t.PROOFS.glob('*.rs')):
            self.assertIn(path, t.inputs())
            with self.subTest(path=path), patch.object(t.kani, 'sha', side_effect=lambda p: '0' * 64 if p == path else original(p)):
                with self.assertRaisesRegex(RuntimeError, 'Takt KEEP .* changed'):
                    t.audit_source()

    def test_reports_require_every_cover_and_the_designated_negative(self):
        manifest = t.audit_source()
        for suite, code in [('positive', 0), ('negative', 1)]:
            name, key = t.SUITES[suite], t.register(suite)
            inventory = t.kani.kani_obligations.required(key, {name}, manifest=manifest)
            checks = [item.check() for item in inventory[name]]
            self.assertEqual(sum(row['category'] == 'cover' for row in checks), 0 if code else 6)
            self.assertEqual(sum(row['category'] == 'assertion' for row in checks), 2 if code else 1)
            if code:
                marker, = [row for row in checks if row['description'].strip('"') == t.NEGATIVE]
                marker['status'] = 'Failure'
            report = {
                'tools': {'kani': t.kani.PIN['version'], 'rustc': t.kani.PIN['rustc_version'],
                          'cbmc': t.kani.PIN['cbmc_version'] + ' fixture'},
                'metadata': {'target': t.kani.PIN['target']},
                'verification_results': {
                    'results': [{'harness_id': name, 'status': 'Failure' if code else 'Success', 'checks': checks}],
                    'summary': {'total_harnesses': 1, 'executed': 1, 'successful': 1 - code,
                                'failed': code, 'status': 'completed'}}}
            t.kani.validate_report(report, key, code, manifest=manifest)
            summary = report['verification_results']['summary']
            summary['status'] = 'timeout'
            with self.assertRaises(RuntimeError):
                t.kani.validate_report(report, key, code, manifest=manifest)
            summary['status'] = 'completed'
            if code:
                marker['status'] = 'Success'
                next(row for row in checks if row is not marker)['status'] = 'Failure'
            else:
                next(row for row in checks if row['category'] == 'cover')['status'] = 'Unsatisfied'
            with self.assertRaises(RuntimeError):
                t.kani.validate_report(report, key, code, manifest=manifest)

    def test_isolated_invocation_preserves_safety_checks_and_timeout(self):
        out = Path('/fixture')
        for suite, name in t.SUITES.items():
            command = t.command(out, suite)
            self.assertEqual(command[command.index('--harness') + 1], name)
            self.assertEqual(command[command.index('--harness-timeout') + 1], '90s')
            self.assertEqual(command[-2:], ['--unwindset', 'memcmp.0:65'])
            self.assertFalse(any(flag.startswith('--no-') for flag in command))
        selected = {k: k for k in ('KANI_HOME', 'RUSTUP_HOME', 'RUSTC', 'CARGO', 'RUSTUP_TOOLCHAIN')}
        with patch.object(t.kani, 'environment', return_value={**selected, 'RUSTC_WRAPPER': 'unexpected'}):
            env = t.environment(out)
        self.assertNotIn('RUSTC_WRAPPER', env)
        for key in ('CARGO_HOME', 'CARGO_TARGET_DIR', 'TMPDIR'):
            self.assertTrue(Path(env[key]).is_relative_to(out))
