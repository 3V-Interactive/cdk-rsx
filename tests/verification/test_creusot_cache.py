from pathlib import Path
from unittest.mock import patch
import ast
import os
import subprocess
import sys
import tempfile
import unittest

import creusot


class CacheOwnership(unittest.TestCase):
    def setUp(self):
        self.temp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(patch.object(creusot, 'INSTALL', self.temp))

    def contender(self, home=None):
        command = [sys.executable, '-B', '-c',
                   'from pathlib import Path; import creusot,sys; '
                   'creusot.INSTALL=Path(sys.argv[1]); '
                   'context=creusot.cache_lease(); context.__enter__(); '
                   'print("owned"); context.__exit__(None,None,None)',
                   str(home or self.temp)]
        return subprocess.run(command, env={**os.environ,
                              'PYTHONPATH': str(Path(creusot.__file__).parent)},
                              capture_output=True, text=True, timeout=10)

    def test_different_components_contend_and_nested_same_owner_keeps_lease(self):
        with creusot.cache_lease():
            with creusot.cache_lease():
                blocked = self.contender()
                self.assertNotEqual(blocked.returncode, 0)
                self.assertIn('shared cache already has an owner', blocked.stderr)
            self.assertNotEqual(self.contender().returncode, 0)
            separate = self.temp / 'another-checkout'
            self.assertEqual(self.contender(separate).returncode, 0)
        admitted = self.contender()
        self.assertEqual(admitted.returncode, 0, admitted.stderr)
        self.assertEqual(admitted.stdout, 'owned\n')

    def test_failure_releases_cache_for_next_producer(self):
        with self.assertRaisesRegex(ValueError, 'fixture'):
            with creusot.cache_lease():
                raise ValueError('fixture')
        self.assertEqual(self.contender().returncode, 0)

    def test_creusot_cli_entrypoints_declare_the_shared_cache_owner(self):
        missing = []
        for path in Path(creusot.__file__).parent.glob('*.py'):
            if path.name.startswith('test_'):
                continue
            tree = ast.parse(path.read_text())
            consumer = path.name == 'creusot.py' or any(
                isinstance(n, ast.Import) and any(a.name == 'creusot' for a in n.names)
                for n in tree.body)
            entries = [n for n in tree.body if isinstance(n, ast.If)
                       and '__name__' in ast.unparse(n.test)]
            if not consumer or not entries:
                continue
            guards = [ast.unparse(item.context_expr)
                      for entry in entries for n in ast.walk(entry)
                      if isinstance(n, ast.With) for item in n.items]
            expected = 'cache_lease()' if path.name == 'creusot.py' else 'creusot.cache_lease()'
            if expected not in guards:
                missing.append(path.name)
        self.assertEqual(missing, [])


if __name__ == '__main__':
    unittest.main()
