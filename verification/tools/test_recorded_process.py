from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import unittest

import recorded_process as subject


class RecordedProcess(unittest.TestCase):
    def setUp(self):
        self.temp = self.enterContext(tempfile.TemporaryDirectory())
        self.output = Path(self.temp)
        self.env = {'PATH': os.environ['PATH'], 'VISIBLE': 'recorded'}

    def test_preserves_nonzero_exit_stream_bytes_and_complete_invocation(self):
        command = [sys.executable, '-c',
                   "import os,sys;sys.stdout.buffer.write(b'out\\x00');"
                   "sys.stderr.buffer.write(b'err\\xff');sys.exit(7)"]
        self.assertEqual(subject.run(self.output, 'child', command, self.env, 5,
                                     description='Fixture'), 7)
        self.assertEqual((self.output / 'child.log').read_bytes(), b'out\0err\xff')
        self.assertEqual(subject.verify(self.output, 'child', command, 5, self.env,
                                        description='Fixture'), 7)
        original = json.loads((self.output / 'child-process.json').read_text())
        for key, value in [('command', ['other']), ('cwd', '/other'),
                           ('environment', {}), ('timeout_seconds', 50),
                           ('capped', True), ('returncode', False), ('extra', 0)]:
            changed = {**original, key: value}
            (self.output / 'child-process.json').write_text(json.dumps(changed))
            with self.subTest(key=key), self.assertRaisesRegex(RuntimeError, 'settings changed'):
                subject.verify(self.output, 'child', command, 5, self.env,
                               description='Fixture')

    def test_cap_kills_the_owned_process_group_and_retains_unqualified_output(self):
        command = [sys.executable, '-c',
                   "import subprocess,sys,time;"
                   "p=subprocess.Popen([sys.executable,'-c','import time;time.sleep(30)']);"
                   "print(p.pid,flush=True);time.sleep(30)"]
        with self.assertRaisesRegex(RuntimeError, 'exceeded its cap'):
            subject.run(self.output, 'cap', command, self.env, 1,
                        description='Fixture')
        record = json.loads((self.output / 'cap-process.json').read_text())
        self.assertTrue(record['capped'])
        self.assertNotEqual(record['returncode'], 0)
        pid = int((self.output / 'cap.stdout').read_text())
        # A dead orphan may briefly remain as a zombie under the host reaper.
        status = Path('/proc') / str(pid) / 'status'
        if status.exists():
            self.assertIn('Z', next(s for s in status.read_text().splitlines()
                                    if s.startswith('State:')))
        with self.assertRaisesRegex(RuntimeError, 'settings changed'):
            subject.verify(self.output, 'cap', command, 1, self.env,
                           description='Fixture')


if __name__ == '__main__':
    unittest.main()
