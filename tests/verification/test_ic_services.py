"""Admission, reachability and installed observation checks for IC service examples."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import app_kit
import ic_coverage as coverage
import ic_probes
import ic_services as services


def line(cancel, trap):
    during, after = ('running', 'running') if cancel else ('stopping', 'stopped')
    return (f'<<"DESK", {str(cancel).upper()}, {str(trap).upper()}, '
            f'"{during}", "{after}", {1 if trap else 2}>>')


class Services(unittest.TestCase):
    def test_examples_are_exported_and_all_controls_check_a_named_law(self):
        files, _, _ = services.audit_source()
        kit = set((app_kit.TOOLS.parent / 'contracts/inputs.txt').read_text().splitlines())
        self.assertTrue({'tools/ic_services.toml', 'tools/ic_services.py', 'tools/ic_coverage.py', 'tools/ic_probes.py'} <= kit)
        self.assertTrue({p.relative_to(app_kit.TOOLS.parent).as_posix() for p in app_kit.inputs('ic')} <= kit)
        counts = {}
        for module in services.SERVICES:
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
        self.assertEqual(counts, dict(
            ManagementDesk=13, OutcallDesk=17, GatewayDesk=27, ContextDesk=14, StopDuringHttp=9,
            ApiDesk=11, BuilderDesk=15, CertifiedDesk=25, IngressDesk=24, QueryDesk=30, WakeDesk=27,
            UpgradeDesk=18, SnapshotDesk=18, ChunkDesk=18, ClockDesk=11, ResourceDesk=28,
            StableDesk=22, ProvisionDesk=22, DrawDesk=17, EnvelopeDesk=18,
            FlexibleDesk=27, KeyDesk=28, VisibilityDesk=24, ImageDesk=25, FleetDesk=28))

    def test_installed_projection_selection_retains_all_safety_checks(self):
        files, _, _ = services.audit_source()
        count = 0
        for module in services.PROBES:
            cases = list(services.cases(module, files))
            self.assertEqual(ic_probes.select(cases, 'full', None), cases)
            self.assertEqual(ic_probes.select(cases, 'projection', 'binary'), [cases[0]])
            self.assertIn('INVARIANT Trace', cases[0][1])
            count += len(cases)
        self.assertEqual(count, 178)
        for subset, binary in ((cases, None), (cases[1:], 'binary'), (cases * 2, 'binary')):
            with self.assertRaises(ValueError):
                ic_probes.select(subset, 'projection', binary)

    def test_probe_binds_every_script_and_refuses_previous_or_changed_evidence(self):
        with tempfile.TemporaryDirectory() as work, patch.object(ic_probes, 'ROOT', Path(work)):
            root = Path(work)
            probe = root / 'probe'
            probe.mkdir()
            binary = root / 'server'
            inputs = dict(serverSha256=binary, watSha256=probe / 'desk.wat', runnerSha256=probe / 'run.mjs',
                          helperSha256=root / 'ic-probe.mjs', sessionSha256=root / 'session.mjs')
            for path in inputs.values():
                path.write_bytes(path.name.encode())
            hashes = {key: services.digest(path.read_bytes()) for key, path in inputs.items()}
            contents = dict(hashes, wasmSha256='wasm', observations=[])

            def save(command, **options):
                command[-1].write_text(json.dumps(contents))

            receipt = root / 'installed.json'
            with patch.object(ic_probes.subprocess, 'run', side_effect=save) as launch:
                report, summary = ic_probes.observe(binary, root, 'probe')
                self.assertEqual(report, contents)
                self.assertEqual(summary, dict(hashes, wasmSha256='wasm',
                                               receiptSha256=services.digest(receipt.read_bytes())))
                with self.assertRaisesRegex(ValueError, 'fresh'):
                    ic_probes.observe(binary, root, 'probe')
                launch.assert_called_once()
                for key in hashes:
                    receipt.unlink()
                    with self.subTest(key=key), patch.dict(contents, {key: 'wrong'}), \
                            self.assertRaisesRegex(ValueError, 'probe changed'):
                        ic_probes.observe(binary, root, 'probe')
                receipt.unlink()

                def change_session(command, **options):
                    save(command)
                    inputs['sessionSha256'].write_text('drift')

                launch.side_effect = change_session
                with self.assertRaisesRegex(ValueError, 'probe changed'):
                    ic_probes.observe(binary, root, 'probe')

    def test_selected_checks_must_exist_in_the_requested_mode(self):
        for selected, jobs, binary in [
                (['ApiDesk'], 1, 'pocket-ic'), (['ApiDesk', 'ApiDesk'], 1, None),
                (['Typo'], 1, None), ([], 0, None)]:
            with self.assertRaisesRegex(ValueError, 'distinct designs'):
                services.run(None, None, {}, binary, jobs, selected)

    def test_management_methods_are_classified_once(self):
        self.assertEqual(len(coverage.methods()), 45)
        self.assertEqual(sum(map(len, coverage.PROJECTED.values())), 38)
        self.assertEqual(set(coverage.OPEN), {'bitcoin', 'provisional'})
        self.assertLessEqual(coverage.PROJECTED.keys(), services.DESIGNS.keys())
        with patch.dict(coverage.OPEN, {'extra': ('deposit_cycles',)}), self.assertRaises(ValueError):
            coverage.methods()

    def test_safety_projections_are_required_and_unambiguous(self):
        files, *_ = services.audit_source()
        for module, (_, parse) in services.PROBES.items():
            with self.subTest(module=module):
                key = module + '.tla'
                changed = files[key].replace(b'Trace ==', b'Absent ==')
                with self.assertRaisesRegex(ValueError, 'projection'):
                    list(services.cases(module, {**files, key: changed}))
                with self.assertRaises(ValueError):
                    parse('Model checking completed.')
                safety, *others = list(services.cases(module, files))
                self.assertIn('INVARIANT Trace', safety[1])
                self.assertFalse(any('INVARIANT Trace' in config for _, config, _ in others))

    def test_matrix_requires_every_cell_and_the_reviewed_classification(self):
        lines = ['<<"IMPORT", "call_new", "U", 64, "listed">>',
                 '<<"IMPORT", "call_new", "C", 64, "trap">>']
        expected = b'[["call_new", "C", 64, "trap"], ["call_new", "U", 64, "listed"]]'
        pins = {'matrix': services.digest(expected)}
        with patch.object(coverage, 'CELLS', 2):
            self.assertEqual(coverage.matrix('\n'.join(lines), pins)['cells'], 2)
            for bad in [lines[:1], lines[:1] * 2, lines + [lines[0]],
                        [lines[0], lines[1].replace('trap', 'listed')], lines + ['<<"IMPORT", bogus>>']]:
                with self.assertRaises(ValueError):
                    coverage.matrix('\n'.join(bad), pins)

    def test_spec_parser_preserves_start_width_and_undefined_query_context(self):
        with tempfile.TemporaryDirectory() as work:
            base = Path(work) / 'ic-interface-spec'
            base.mkdir()
            methods = base / 'management-canister.md'
            methods.write_text(''.join(f'### IC method `{m}`\n' for m in coverage.methods()))
            table = base / 'canister-interface.md'
            table.write_text('### Overview of imports\n    ic0.time : () -> i64; // *\n'
                             '    ic0.msg_deadline : () -> i64; // U Q\n'
                             'The following System API functions are only available if ...\n'
                             '    ic0.stable_read : (...) -> (); // * s\nThe comment after each')
            rows = set(coverage.table(Path(work)))
            self.assertIn(('msg_deadline', 'NRQ', 64, 'ambiguous'), rows)
            self.assertIn(('time', 's', 64, 'trap'), rows)
            self.assertIn(('stable_read', 's', 64, 'absent'), rows)
            self.assertIn(('stable_read', 's', 32, 'listed'), rows)
            methods.write_text(methods.read_text() + '### IC method `new_method`\n')
            with self.assertRaisesRegex(ValueError, 'inventory'):
                coverage.table(Path(work))

    def test_restoring_a_desk_cannot_erase_the_peer_or_rewind_the_timer(self):
        log = '\n'.join(['<<"BACKUP", "pending", 0, 0, 3, 0, 0>>',
                         '<<"BACKUP", "paid", 1, 1, 4, 1, 1>>',
                         '<<"BACKUP", "restored", 0, 0, 4, 1, 1>>',
                         '<<"BACKUP", "replayed", 1, 1, 4, 2, 1>>'])
        rows = services.snapshot_projections(log)
        for change in (dict(timer=3), dict(effects=0), dict(stable=1)):
            with self.assertRaises(ValueError):
                services.compare(rows, rows[:2] + [rows[2] | change, rows[3]])
        with self.assertRaises(ValueError):
            services.snapshot_projections(log.replace('"paid"', '"pending"'))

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
