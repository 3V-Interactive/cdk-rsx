"""Default auto-generation keeps its identity; local budget overrides fail."""
from contextlib import ExitStack
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import creusot


class Why3Configuration(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        self.root = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        stack.enter_context(patch.object(creusot, 'INSTALL', self.root))
        stack.enter_context(patch.object(creusot, 'TOOL', self.root / 'tool'))
        creusot.TOOL.mkdir()
        (creusot.TOOL / 'creusot_why3.conf').write_text('authored fixed prover-command fixture\n')
        self.config = self.root / 'config/creusot/why3.conf'
        self.config.parent.mkdir(parents=True)

    def write(self, values=None):
        settings = creusot.WHY3_MAIN_DEFAULTS if values is None else values
        self.config.write_text('[main]\n' + ''.join(f'{key} = {value!r}\n' for key, value in settings.items()))

    def test_missing_then_generated_default_config_has_the_same_effective_identity(self):
        before = creusot.effective_why3_configuration()
        self.write()
        self.assertEqual(creusot.effective_why3_configuration(), before)
        self.assertEqual(before['main'], {'magic': 14, 'running_provers_max': 32, 'memlimit': 1000, 'timelimit': 5.0})
        self.config.write_text(self.config.read_text().replace('5.0', '5.000000'))
        self.assertEqual(creusot.effective_why3_configuration(), before)

    def test_each_changed_or_malformed_effective_setting_is_rejected(self):
        for key in creusot.WHY3_MAIN_DEFAULTS:
            for value in (0, 1, 64, 'unlimited'):
                settings = {**creusot.WHY3_MAIN_DEFAULTS, key: value}
                self.write(settings)
                with self.subTest(key=key, value=value), self.assertRaises(RuntimeError):
                    creusot.effective_why3_configuration()

    def test_missing_extra_prover_and_duplicate_config_entries_fail(self):
        for text in ('[main]\nmagic = 14\n', '[prover]\ncommand = "true"\n',
                     '[main]\nmagic = 14\nmagic = 14\n', '[main]\nmagic = true\n'):
            self.config.write_text(text)
            with self.subTest(text=text), self.assertRaises(RuntimeError):
                creusot.effective_why3_configuration()

    def test_same_content_symlink_and_non_file_configuration_fail(self):
        self.write()
        alternate = self.root / 'alternate.conf'
        self.config.rename(alternate)
        self.config.symlink_to(alternate)
        with self.assertRaisesRegex(RuntimeError, 'Symlinked'):
            creusot.effective_why3_configuration()
        self.config.unlink()
        self.config.mkdir()
        with self.assertRaisesRegex(RuntimeError, 'regular file'):
            creusot.effective_why3_configuration()

    def test_fixed_prover_command_content_is_part_of_the_effective_identity(self):
        before = creusot.effective_why3_configuration()
        (creusot.TOOL / 'creusot_why3.conf').write_text('changed commands\n')
        self.assertNotEqual(creusot.effective_why3_configuration(), before)


if __name__ == '__main__':
    unittest.main()
