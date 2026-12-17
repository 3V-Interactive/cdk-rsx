"""Admission, reachability and installed observation checks for IC service examples."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import app_kit
import ic_services as services


def line(cancel, trap):
    during, after = ('running', 'running') if cancel else ('stopping', 'stopped')
    return (f'<<"DESK", {str(cancel).upper()}, {str(trap).upper()}, '
            f'"{during}", "{after}", {1 if trap else 2}>>')


class Services(unittest.TestCase):
    def test_examples_are_exported_and_all_controls_check_a_named_law(self):
        files, _, _ = services.audit_source()
        kit = set((app_kit.TOOLS.parent / 'contracts/inputs.txt').read_text().splitlines())
        self.assertTrue({'tools/ic_services.toml', 'tools/ic_services.py'} <= kit)
        self.assertTrue({'proofs/app-kit/' + name for name in app_kit.LIBRARIES + app_kit.EXAMPLE} <= kit)
        counts = {}
        for module in app_kit.SERVICES:
            _, witnesses, controls = services.DESIGNS[module]
            cases = list(services.cases(module, files))
            self.assertEqual(len(set(n for n, *_ in cases)), len(cases))
            self.assertEqual(cases[0][::2], ('Safety', None))
            self.assertEqual({name for name, cfg, law in cases if name == law}, set(witnesses))
            for name, cfg, law in cases:
                if name in controls:
                    self.assertIn(f'Fault = "{name}"', cfg)
                    self.assertIn(law, app_kit.configuration(cfg)[0])
            counts[module] = len(cases)
        self.assertEqual(counts, dict(ManagementDesk=13, OutcallDesk=17, GatewayDesk=27,
                                      ContextDesk=14, StopDuringHttp=9))

    def test_missing_law_witness_or_variant_cannot_pass(self):
        files, *_ = services.audit_source()
        for suffix, term in [('cfg', 'Drains'), ('cfg', 'Fault = "None"'),
                             ('tla', 'NeverCancelled'), ('tla', 'DropOutstanding')]:
            key = 'StopDuringHttp.' + suffix
            changed = files[key].replace(term.encode(), b'Changed')
            with self.subTest(term=term), self.assertRaises(ValueError):
                list(services.cases(services.COMPOSED, {**files, key: changed}))

    def test_source_comparison_is_explicit_and_detects_drift(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            module = folder / 'source.rs'
            module.write_bytes(b'checked')
            manifest = folder / 'inputs.toml'
            manifest.write_text(f'[replica.sha256]\n"source.rs" = "{services.digest(module.read_bytes())}"')
            with patch.object(services, 'REFERENCES', manifest):
                self.assertEqual(services.verify_sources({'replica': None}), {})
                self.assertEqual(services.verify_sources({'replica': folder}), {'replica': 1})
                module.write_bytes(b'changed')
                with self.assertRaisesRegex(ValueError, 'source changed'):
                    services.verify_sources({'replica': folder})
                with self.assertRaisesRegex(ValueError, 'pin IC service'):
                    services.audit_source()

    def test_trace_needs_all_four_distinct_schedules(self):
        rows = [line(c, t) for c in (False, True) for t in (False, True)]
        self.assertEqual(len(services.projections('\n'.join(rows))), 4)
        for bad in [rows[:-1], [*rows, rows[0]], [*rows[:-1], rows[0]], [*rows, '<<"DESK", junk>>']]:
            with self.assertRaises(ValueError):
                services.projections('\n'.join(bad))

    def test_gateway_compares_executions_and_effects_separately(self):
        first, second = '<<"POST", 1, 1, 7>>', '<<"POST", 2, 1, 7>>'
        expected = services.gateway_projections(first + '\n' + second)
        services.compare(expected, [dict(row, caller=4) for row in expected])
        for change in (dict(effects=2), dict(updates=1), dict(received='claim=9')):
            with self.assertRaises(ValueError):
                services.compare(expected, [expected[0], {**expected[1], **change}])
        with self.assertRaises(ValueError):
            services.gateway_projections(first + '\n' + first)

    def test_installed_projection_rejects_bad_types_wrong_state_or_missing_rows(self):
        expected = services.projections('\n'.join(line(c, t) for c in (False, True) for t in (False, True)))
        services.compare(expected, expected[::-1])
        for bad in (None, expected[:3], expected[1:] + expected[1:2],
                    [{**expected[0], 'trap': 0}, *expected[1:]],
                    [{**expected[0], 'after': 'running'}, *expected[1:]],
                    [{**expected[0], 'marker': 1}, *expected[1:]]):
            with self.assertRaises(ValueError):
                services.compare(expected, bad)
