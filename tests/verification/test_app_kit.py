"""Source, staging and result controls for the design-first TLA+ runner."""
import contextlib
from io import StringIO
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import app_kit as kit
import checks
import ic_market


class AppKit(unittest.TestCase):
    def setUp(self):
        run = tempfile.TemporaryDirectory()
        self.addCleanup(run.cleanup)
        self.path = Path(run.name)
        self.model = self.path / 'Market.tla'
        for name in kit.target_spec('ic')['starter']:
            shutil.copyfile(kit.TOOLS.parent / name, self.path / Path(name).name)

    def test_inventory_and_obligations(self):
        checks.audit('app-kit')
        files, _ = kit.audit_source()
        cfg = files['Market.cfg'].decode()
        cases = [*kit.cases(cfg, ic_market.WITNESSES), *ic_market.controls(cfg, kit.configuration(cfg)[0])]
        rows = {name: (text, fail) for name, text, fail in cases}
        self.assertEqual(len(rows), 15)
        self.assertEqual(rows['Safety'], (cfg, None))
        for name in ic_market.WITNESSES:
            self.assertEqual(rows[name], (cfg + f'\nINVARIANT {name}\n', name))
        for name, target in ic_market.CONTROLS.items():
            self.assertEqual(rows[name][0].replace(f'"{name}"', '"None"'), cfg)
            self.assertEqual(rows[name][1], target)
        for name in ic_market.PREFLIGHT:
            self.assertNotEqual(ic_market.sources(files, name), ic_market.sources(files, 'Safety'))

    def test_no_stale_sdk_or_shadow_modules(self):
        modules, _, name, _ = kit.design(self.model, None)
        self.assertEqual(name, 'Market')
        for file in ('ICCall.tla', 'MarketReducers.tla', *kit.libraries()):
            self.assertIn(file, modules)
        for name in ('ICRules', 'TaktRemote', 'TLC', 'Sequences', 'DeliveryCluster',
                     *(Path(file).stem for file in kit.libraries())):
            path = self.path / (name + '.tla')
            path.write_text(f'---- MODULE {name} ----\n====\n')
            with self.assertRaisesRegex(ValueError, 'shadows'):
                kit.design(self.model, None)
            path.unlink()
        (self.path / 'Alias.tla').write_text(self.model.read_text())
        with self.assertRaisesRegex(ValueError, 'disagree'):
            kit.design(self.model, None)
        lib = self.path / 'app-kit'
        root = kit.TOOLS.parent
        shutil.copytree(root / 'proofs/app-kit', lib)
        for suffix in ('.tla', '.cfg'):
            shutil.copy(root / 'targets/ic/examples' / ('RecoveryDesk' + suffix), lib)
        _, _, name, _ = kit.design(lib / 'RecoveryDesk.tla', None)
        self.assertEqual(name, 'RecoveryDesk')
        (lib / 'Rechain.tla').write_text('---- MODULE Rechain ----\n====\n')
        with self.assertRaisesRegex(ValueError, 'shadows'):
            kit.design(lib / 'RecoveryDesk.tla', None)

    def export(self, target):
        folder = self.path / 'export'
        for path in kit.inputs(target):
            dst = folder / path.relative_to(kit.TOOLS.parent)
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dst)
        (folder / 'contracts/selected-target.txt').write_text(target + '\n')
        return folder

    def test_portable_export_is_standalone(self):
        folder = self.export('portable')
        self.assertFalse((folder / 'targets/ic').exists())
        self.assertFalse((folder / 'tools/async_delivery.py').exists())
        with patch.object(kit, 'TOOLS', folder / 'tools'):
            self.assertEqual(kit.target_name(), 'portable')
            self.assertEqual(kit.libraries(), {'Rechain.tla', 'OwnerLaws.tla', 'Recovery.tla',
                                               'OwnerOrdered.tla', 'OwnerIndexes.tla', 'OwnerSequences.tla',
                                               'OwnerTurns.tla', 'TaktRemote.tla', 'ReactorFrame.tla'})
            files, _, name, _ = kit.design(None, None)
            self.assertEqual(name, 'Notices')
            self.assertEqual(set(files), kit.libraries() | {'Notices.tla', 'NoticeRules.tla'})
            with self.assertRaisesRegex(ValueError, 'exported for target'):
                kit.audit_source('ic')
            with self.assertRaisesRegex(ValueError, 'does not support'):
                kit.design(self.model, None, standards=['icrc'])
            marker = folder / 'contracts/selected-target.txt'
            for data in ('portable', 'PORTABLE\n', 'ic\nportable\n', 'other\n'):
                marker.write_text(data)
                with self.assertRaisesRegex(ValueError, 'marker'):
                    kit.audit_source()
            marker.unlink()
            with self.assertRaisesRegex(ValueError, 'marker'):
                kit.audit_source()

    def test_another_target_can_add_rules_without_runner_edits(self):
        folder = self.export('portable')
        platform = folder / 'targets/test-host'
        (platform / 'examples').mkdir(parents=True)
        rule = platform / 'Tick.tla'
        rule.write_text('---- MODULE Tick ----\nEXTENDS Naturals\nInc(n) == n + 1\n====\n')
        model = platform / 'examples/Counter.tla'
        model.write_text("---- MODULE Counter ----\nEXTENDS Tick\nVARIABLE x\nInit == x = 0\n"
                         "Next == x' = IF x = 0 THEN Inc(x) ELSE x\nSmall == x <= 1\n"
                         "NeverOne == x # 1\n====\n")
        cfg = model.with_suffix('.cfg')
        cfg.write_text('INIT Init NEXT Next INVARIANT Small\n')
        (platform / 'kit.toml').write_text(
            f'[libraries]\n"targets/test-host/Tick.tla" = "{kit.digest(rule.read_bytes())}"\n'
            f'[examples]\n"targets/test-host/examples/Counter.tla" = "{kit.digest(model.read_bytes())}"\n'
            f'"targets/test-host/examples/Counter.cfg" = "{kit.digest(cfg.read_bytes())}"\n')
        contracts = folder / 'contracts'
        (contracts / 'selected-target.txt').write_text('test-host\n')
        with (contracts / 'targets.toml').open('a') as catalog:
            catalog.write('\n[target.test-host]\ndescription = "Counter"\ninclude = ["targets/test-host/"]\n'
                          'starter = ["targets/test-host/examples/Counter.tla", '
                          '"targets/test-host/examples/Counter.cfg"]\nwitness = "NeverOne"\n'
                          'installed = false\nstandards = []\n')
        with patch.object(kit, 'TOOLS', folder / 'tools'):
            files, _, name, _ = kit.design(None, None)
            self.assertEqual(name, 'Counter')
            self.assertTrue({'Tick.tla', 'Rechain.tla', 'Counter.tla'} <= files.keys())
            self.assertFalse({'Notices.tla', 'ICRules.tla'} & files.keys())
            self.assertEqual(kit.target_spec()['witness'], 'NeverOne')
            catalog = contracts / 'targets.toml'
            explicit = '"targets/test-host/kit.toml", "targets/test-host/Tick.tla", "targets/test-host/examples/"'
            catalog.write_text(catalog.read_text().replace('"targets/test-host/"', explicit))
            self.assertEqual(kit.design(None, None)[0], files)

    def test_ic_catalog_witness_must_be_exercised(self):
        folder = self.export('ic')
        catalog = folder / 'contracts/targets.toml'
        catalog.write_text(catalog.read_text().replace('NeverSettled', 'NeverTypo'))
        jar = folder / 'test.jar'
        jar.write_bytes(b'fake verifier')
        files, _ = kit.audit_source('ic')
        with (patch.object(kit, 'TOOLS', folder / 'tools'),
              patch.object(kit, 'audit_source', return_value=(files, kit.digest(jar.read_bytes()))),
              self.assertRaisesRegex(ValueError, 'starter witness')):
            kit.run(jar, folder / 'result')
        self.assertFalse((folder / 'result').exists())

    def test_target_inventory_and_source_pins(self):
        self.assertEqual(kit.target_name(), 'ic')
        for bad in ('../ic', '', 'unknown', 'IC'):
            with self.assertRaisesRegex(ValueError, 'target'):
                kit.design(None, None, target=bad)
        folder = self.export('ic')
        with patch.object(kit, 'TOOLS', folder / 'tools'):
            kit.audit_source()
            for path in ('targets/ic/Extra.tla', 'proofs/app-kit/Extra.tla',
                         'targets/ic/ICClock.tla', 'proofs/app-kit/Rechain.tla',
                         'proofs/async-delivery/ReactorFrame.tla', 'targets/ic/examples/Market.tla'):
                file = folder / path
                before = file.read_bytes() if file.exists() else None
                file.write_bytes(b'changed')
                with self.subTest(path=path), self.assertRaisesRegex(ValueError, 'inventory'):
                    kit.audit_source()
                if before is None:
                    file.unlink()
                else:
                    file.write_bytes(before)

    def test_app_owned_imports_are_explicit_and_unambiguous(self):
        sibling = self.path / 'MarketReducers.tla'
        self.assertEqual(kit.design(self.model, None), kit.design(self.model, None, [sibling]))
        for repeated in ([sibling, sibling], [self.model]):
            with self.assertRaisesRegex(ValueError, 'shadows'):
                kit.design(self.model, None, repeated)
        peer = self.path / 'peer'
        peer.mkdir()
        rule = peer / 'Rules.tla'
        rule.write_text('---- MODULE Rules ----\nLimit == 42\n====\n')
        (peer / 'Unrelated.tla').write_text('not a module')
        with self.assertRaisesRegex(ValueError, 'need --model'):
            kit.design(None, None, [rule])
        files, *_ = kit.design(self.model, None, [rule])
        self.assertEqual(files[rule.name], rule.read_bytes())
        self.assertNotIn('Unrelated.tla', files)
        with self.assertRaisesRegex(ValueError, 'shadows'):
            kit.design(self.model, None, [rule, rule])
        for name in ('ICRules.tla', 'marketreducers.tla', 'Rules.txt', 'Bad.tla'):
            conflict = peer / name
            conflict.write_bytes(rule.read_bytes())
            with self.assertRaises(ValueError):
                kit.design(self.model, None, [conflict])

    def test_configuration_scope(self):
        cfg = 'INIT Start NEXT Step\nCONSTANTS Orders = {1, 2} Crash = TRUE\nINVARIANTS Paid Once'
        self.assertEqual(kit.configuration(cfg + '\nPROPERTY Live'), (['Paid', 'Once'], ['Live']))
        for unexpected in ('\nCONSTRAINT Small', '\nCHECK_DEADLOCK FALSE', '\nSYMMETRY Swap',
                           '\nVIEW One', '\nACTION_CONSTRAINT Cheap', '\nPaid'):
            with self.assertRaises(ValueError):
                kit.configuration(cfg + unexpected)
        for bad in (cfg.replace('Paid Once', ''), cfg.replace('= TRUE', '<- FALSE')):
            with self.assertRaises(ValueError):
                kit.configuration(bad)
        for names in (['Paid'], ['Never../wrong'], ['NeverSold'] * 2):
            with self.assertRaises(ValueError):
                list(kit.cases(cfg, names))

    def test_constants_cannot_replace_checks(self):
        cfg = 'INIT Start NEXT Step CONSTANTS Mode = "Paid" Crash = FALSE INVARIANT Paid PROPERTY Live'
        self.assertEqual(len(list(kit.cases(cfg, ['NeverSold']))), 2)
        for name in ('Start', 'Step', 'Paid', 'Live', 'NeverSold', 'Mode'):
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, 'overriding'):
                list(kit.cases(cfg.replace('Crash', name), ['NeverSold']))
        with self.assertRaisesRegex(ValueError, 'overriding'):
            kit.configuration('SPECIFICATION Spec CONSTANT Spec = TRUE INVARIANT Paid')

    def test_constant_blocks_can_precede_the_behavior(self):
        prefix = 'CONSTANTS Keys = {1, 2}\nCONSTANT Reset = FALSE\n'
        cfg = 'INIT Start NEXT Step CONSTANT Mode = "normal" INVARIANT Paid PROPERTY Live'
        self.assertEqual(kit.configuration(prefix + cfg), (['Paid'], ['Live']))
        self.assertEqual(kit.configuration(prefix + 'SPECIFICATION Spec INVARIANT OK'), (['OK'], []))
        for name in ['Keys', 'Mode', 'Start', 'Step', 'Paid', 'Live', 'NeverPaid']:
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, 'overriding'):
                kit.configuration(f'CONSTANT {name} = TRUE\n' + prefix + cfg, ['NeverPaid'])
        for directive in ['CONSTANT Start <- Ban', 'CONSTRAINT Restrict', 'CHECK_DEADLOCK FALSE']:
            with self.assertRaises(ValueError):
                kit.configuration(directive + '\n' + prefix + cfg)

    def test_edge_stream_has_local_ids_full_coverage_and_digest(self):
        path = self.path / 'edges.ndjson'
        first = {'from': None, 'to': 0, 'action': 'Init', 'observation': None}
        step = {'from': 0, 'to': 1, 'action': 'Pay', 'observation': [1, 'ok']}
        loop = {'from': 1, 'to': 1, 'action': 'Done', 'observation': False}
        census = dict(statesGenerated=4, distinctStates=2)

        def replay(*rows):
            path.write_text(''.join(json.dumps(row) + '\n' for row in rows))
            return kit.edge_summary(path, 'Project', census)

        report = replay(first, step, dict(step, action='Other'), loop)
        self.assertEqual((report['rows'], report['initialRows'], report['transitions']), (4, 1, 3))
        self.assertEqual(report['sha256'], kit.digest(path.read_bytes()))
        self.assertEqual(replay(first, first, step, loop)['initialRows'], 2)
        path.write_bytes(path.read_bytes().rstrip())
        with self.assertRaisesRegex(ValueError, 'Incomplete'):
            kit.edge_summary(path, 'Project', census)
        for bad in (dict(step, to=2), dict(step, to=True), dict(step, observation=None),
                    {**step, 'from': False}, {**step, 'from': 1}, dict(step, extra=0), {}):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                replay(first, bad, step, loop)
        for rows in ((first, step, loop), (first, step, first, loop), (first, step, loop, step),
                     (first, step, step, step), (first, first, first, first)):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                replay(*rows)

    def test_edge_export_only_publishes_after_source_recheck(self):
        jar = self.path / 'test.jar'
        jar.write_bytes(b'fake verifier')
        output = self.path / 'run'
        for model, name in ((None, 'Show'), (self.model, 'Foo(x)'), (self.model, '../X')):
            with self.assertRaisesRegex(ValueError, '--edges'):
                kit.run(jar, output, model, edges=name)
        success = ('Semantic processing of module Market\n'
                   'Model checking completed. No error has been found.\n'
                   '3 states generated, 2 distinct states found, 0 states left on queue.\n')

        def export(stage, *_):
            (stage / 'edges.ndjson').write_text('provisional')
            self.model.write_text(self.model.read_text() + '\n')
            return {}

        files, _ = kit.audit_source()
        with (patch.object(kit, 'audit_source', return_value=(files, kit.digest(jar.read_bytes()))),
              patch.object(kit, 'execute', return_value=(0, success)),
              patch.object(kit, 'export_edges', side_effect=export),
              contextlib.redirect_stdout(StringIO()),
              self.assertRaisesRegex(ValueError, 'changed during execution')):
            kit.run(jar, output, self.model, edges='Show')
        self.assertFalse((output / 'summary.json').exists())
        self.assertFalse((output / 'edges.ndjson').exists())

    def test_standard_selection_keeps_app_modules_independent(self):
        helpers = {'ICRCLedger.tla', 'ICRCHistory.tla'}
        self.assertTrue(helpers.isdisjoint(kit.design(self.model, None)[0]))
        for names in (['unknown'], ['../icrc'], ['icrc', 'icrc']):
            with self.subTest(names=names), self.assertRaises(ValueError):
                kit.design(self.model, None, standards=names)
        with self.assertRaisesRegex(ValueError, 'needs --model'):
            kit.design(None, None, standards=['icrc'])
        desk = kit.TOOLS.parent / 'proofs/icrc-ledger/LedgerDesk.tla'
        modules, *_ = kit.design(desk, None, standards=['icrc'])
        self.assertTrue(helpers <= modules.keys())
        self.assertNotIn('HistoryReader.tla', modules)
        own = self.path / 'ICRCLedger.tla'
        own.write_text('---- MODULE ICRCLedger ----\nPolicy == 1\n====\n')
        self.assertEqual(kit.design(self.model, None)[0][own.name], own.read_bytes())
        with self.assertRaisesRegex(ValueError, 'shadows'):
            kit.design(self.model, None, standards=['icrc'])
        own.write_bytes(modules[own.name])
        kit.design(self.model, None, standards=['icrc'])
        with self.assertRaisesRegex(ValueError, 'shadows'):
            kit.design(self.model, None, [own], ['icrc'])

    def test_exported_standard_inventory_is_exact_and_composable(self):
        for family, name in [('first', 'Alpha'), ('second', 'Beta')]:
            folder = self.path / 'standards' / family
            folder.mkdir(parents=True)
            source = folder / (name + '.tla')
            source.write_text(f'---- MODULE {name} ----\n====\n')
            (folder / 'modules.toml').write_text(f'"{source.name}" = "{kit.digest(source.read_bytes())}"')
        contracts = self.path / 'contracts'
        contracts.mkdir()
        (contracts / 'selected-target.txt').write_text('test-host\n')
        (contracts / 'targets.toml').write_text(
            'default = "test-host"\n[target.test-host]\nstandards = ["first", "second"]\n')
        with patch.object(kit, 'TOOLS', self.path / 'tools'):
            selected = ['first', 'second']
            self.assertEqual([p.stem for p in kit.standard_paths(selected)], ['Alpha', 'Beta'])
            other = folder / 'Extra.tla'
            other.write_text('---- MODULE Extra ----\n====\n')
            with self.assertRaisesRegex(ValueError, 'extra'):
                kit.standard_paths(selected)
            other.unlink()
            source.write_text('changed')
            with self.assertRaisesRegex(ValueError, 'changed'):
                kit.standard_paths(selected)
            source.unlink()
            with self.assertRaisesRegex(ValueError, 'No library'):
                kit.standard_paths(selected)
            self.assertEqual(len(kit.standard_paths(['first'])), 1)

    def test_temporal_counterexample_requires_a_complete_cycle(self):
        text = ('Error: Temporal properties were violated.\n'
                'Error: The following behavior constitutes a counter-example:\n'
                'State 1: <Initial predicate>\nnode = 0\n'
                'State 2: Stuttering\nFinished in 00s\n')
        def check(data):
            return kit.temporal_refutation(13, data, ['EventuallySettled'])
        self.assertEqual(check(text)['cycleStart'], 1)
        self.assertIsNone(check(text.replace('2:', '3:')))
        self.assertIsNone(check(text.replace('Finished in', '')))
        self.assertIsNone(kit.temporal_refutation(1, text, ['EventuallySettled']))
        self.assertIsNone(kit.temporal_refutation(13, text, []))
        loop = text.replace('State 2: Stuttering', 'State 2: <Step>\nBack to state 1: <Retry>')
        self.assertEqual(check(loop)['actions'], ['Step'])
        self.assertIsNone(check(loop.replace('state 1', 'state 3')))

    def test_distinguish_a_user_invariant_from_incomplete_tlc_output(self):
        text = ('Semantic processing of module Market\n'
                'Error: Invariant Paid is violated.\n'
                'Error: The behavior up to this point is:\n'
                'State 1: <Initial predicate>\n/\\ paid = FALSE\n'
                'State 2: <Ship line 23, col 4 to line 24 of module Market>\n/\\ paid = TRUE\n'
                '3 states generated, 3 distinct states found, 1 states left on queue.\n'
                'Finished in 00s\n')
        self.assertEqual(kit.safety_refutation(12, text, ['Paid'])['actions'], ['Ship'])
        for bad in (text.replace('Paid', 'Other'), text.replace('Finished in', 'Running'),
                    text.replace('State 2', 'State 4'), text + 'Error: aborted\n'):
            self.assertIsNone(kit.safety_refutation(12, bad, ['Paid']))
        self.assertIsNone(kit.safety_refutation(1, text, ['Paid']))
        initial = 'Error: Invariant Paid is violated by the initial state:\n/\\ paid = FALSE\nFinished in 00s\n'
        self.assertTrue(kit.safety_refutation(12, initial, ['Paid'])['initial'])

        self.model.with_suffix('.cfg').write_text('SPECIFICATION Spec\nINVARIANT Paid\n')
        jar = self.path / 'test.jar'
        jar.write_bytes(b'fake verifier')
        files, _ = kit.audit_source()
        output = self.path / 'refuted'
        with (patch.object(kit, 'audit_source', return_value=(files, kit.digest(jar.read_bytes()))),
              patch.object(kit, 'execute', return_value=(12, text)),
              self.assertRaisesRegex(ValueError, 'Paid is violated')):
            kit.run(jar, output, self.model, witnesses=['NeverSent'], edges='Project')
        report = json.loads((output / 'summary.json').read_text())
        self.assertEqual(report['status'], 'refuted')
        self.assertEqual(report['counterexample']['invariant'], 'Paid')
        self.assertEqual(report['results'], [])
        self.assertNotIn('edges', report)
        self.assertFalse(report['importable'])

    def test_design_must_survive_execution_unchanged(self):
        jar = self.path / 'stub.jar'
        jar.write_bytes(b'fake verifier')
        output = self.path / 'run'
        files, _ = kit.audit_source()
        with patch.object(kit.subprocess, 'run') as executor, self.assertRaisesRegex(ValueError, 'jar'):
            kit.run(jar, output, self.model)
        executor.assert_not_called()

        def fake(cmd, **kwargs):
            changed.write_text(changed.read_text() + '\n')
            kwargs['stdout'].write('Semantic processing of module Market\n'
                                   'Model checking completed. No error has been found.\n'
                                   '9 states generated, 6 distinct states found, 0 states left on queue.\n')
            return subprocess.CompletedProcess(cmd, 0)

        peer = self.path / 'peer' / 'Rules.tla'
        peer.parent.mkdir()
        peer.write_text('---- MODULE Rules ----\nLimit == 42\n====\n')
        for changed in (self.model, peer):
            output = self.path / changed.stem
            with (self.subTest(changed=changed.name),
                  patch.object(kit, 'audit_source', return_value=(files, kit.digest(jar.read_bytes()))),
                  patch.object(kit.subprocess, 'run', side_effect=fake),
                  contextlib.redirect_stdout(StringIO()),
                  self.assertRaisesRegex(ValueError, 'changed during execution')):
                kit.run(jar, output, self.model, extra=[peer])
            self.assertFalse((output / 'summary.json').exists())

    def test_designated_preflight_failures_only(self):
        hidden = ('*** Errors: 1\nline 13, col 1 to line 16, col 76 of module Market\n'
                  'Level error: assumptions must be level 0 (Constant), but this one has level 1.\n'
                  'Error: Parsing or semantic analysis failed.\n')
        wrong = 'Error: Assumption line 13, col 8 to line 16, col 73 of module Market is false.\n'
        for name, rc, log in [('HiddenRead', 150, hidden), ('WrongRefusal', 10, wrong)]:
            ic_market.check_preflight(name, rc, log)
            for code, text in [(0, log), (rc, log.replace('Market', 'Other')),
                               (rc, log + 'Error: Another error\n')]:
                with self.assertRaises(ValueError):
                    ic_market.check_preflight(name, code, text)


if __name__ == '__main__':
    unittest.main()
