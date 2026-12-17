"""Source, staging and result controls for the design-first TLA+ runner."""
import contextlib
from io import StringIO
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import app_kit as kit
import checks


class AppKit(unittest.TestCase):
    def setUp(self):
        run = tempfile.TemporaryDirectory()
        self.addCleanup(run.cleanup)
        self.path = Path(run.name)
        self.model = self.path / 'Market.tla'
        for name in kit.EXAMPLE:
            shutil.copyfile(kit.PROOFS / name, self.path / name)

    def test_inventory_and_obligations(self):
        checks.audit('app-kit')
        files, _ = kit.audit_source()
        cfg = files['Market.cfg'].decode()
        rows = {name: (text, fail) for name, text, fail in kit.cases(cfg, kit.WITNESSES, True)}
        self.assertEqual(len(rows), 15)
        self.assertEqual(rows['Safety'], (cfg, None))
        for name in kit.WITNESSES:
            self.assertEqual(rows[name], (cfg + f'\nINVARIANT {name}\n', name))
        for name, target in kit.CONTROLS.items():
            self.assertEqual(rows[name][0].replace(f'"{name}"', '"None"'), cfg)
            self.assertEqual(rows[name][1], target)
        for name in kit.PREFLIGHT:
            self.assertNotEqual(kit.sources(files, name), kit.sources(files, 'Safety'))

    def test_no_stale_sdk_or_shadow_modules(self):
        modules, _, name, _ = kit.design(self.model, None)
        self.assertEqual(name, 'Market')
        for file in ('ICCall.tla', 'Rechain.tla', 'MarketReducers.tla', 'Recovery.tla', 'OwnerLaws.tla', 'ICCycles.tla'):
            self.assertIn(file, modules)
        for name in ('Rechain', 'ICRules', 'TaktRemote', 'TLC', 'Sequences', 'DeliveryCluster',
                     'Recovery', 'OwnerLaws', 'ICCycles'):
            path = self.path / (name + '.tla')
            path.write_text(f'---- MODULE {name} ----\n====\n')
            with self.assertRaisesRegex(ValueError, 'shadows'):
                kit.design(self.model, None)
            path.unlink()
        (self.path / 'Alias.tla').write_text(self.model.read_text())
        with self.assertRaisesRegex(ValueError, 'disagree'):
            kit.design(self.model, None)
        lib = self.path / 'app-kit'
        shutil.copytree(kit.PROOFS, lib)
        _, _, name, _ = kit.design(lib / 'RecoveryDesk.tla', None)
        self.assertEqual(name, 'RecoveryDesk')
        (lib / 'Rechain.tla').write_text('---- MODULE Rechain ----\n====\n')
        with self.assertRaisesRegex(ValueError, 'shadows'):
            kit.design(lib / 'RecoveryDesk.tla', None)
        with patch.object(kit, 'PROOFS', lib), self.assertRaisesRegex(ValueError, 'inventory'):
            kit.audit_source()

    def test_app_owned_imports_are_explicit_and_unambiguous(self):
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
                list(kit.cases(cfg, names, False))

    def test_standard_selection_keeps_app_modules_independent(self):
        helpers = {'ICRCLedger.tla', 'ICRCHistory.tla'}
        self.assertTrue(helpers.isdisjoint(kit.design(self.model, None)[0]))
        for names in (['unknown'], ['../icrc'], ['icrc', 'icrc']):
            with self.subTest(names=names), self.assertRaises(ValueError):
                kit.design(self.model, None, standards=names)
        with self.assertRaisesRegex(ValueError, 'needs --model'):
            kit.design(None, None, standards=['icrc'])
        desk = kit.PROOFS.parent / 'icrc-ledger/LedgerDesk.tla'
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
            kit.check_preflight(name, rc, log)
            for code, text in [(0, log), (rc, log.replace('Market', 'Other')),
                               (rc, log + 'Error: Another error\n')]:
                with self.assertRaises(ValueError):
                    kit.check_preflight(name, code, text)


if __name__ == '__main__':
    unittest.main()
