"""Keep generated verification output out of Git while retaining proof inputs."""
from pathlib import Path
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[2]


class RepositoryHygiene(unittest.TestCase):
    def test_tracked_verification_files_exclude_generated_output(self):
        command = ['git', '-C', str(ROOT), 'ls-files', '--cached', '-z']
        tracked = subprocess.check_output(command + ['--', 'verification'], text=True).split('\0')
        ignored = subprocess.check_output(command + ['--ignored', '--exclude-standard', '--', 'verification'],
                                          text=True).split('\0')
        self.assertEqual([name for name in ignored if name], [], 'Tracked verification files match ignore rules')
        generated = [name for name in tracked if name and
                     ('verif' in Path(name).parts or Path(name).suffix == '.coma'
                      or Path(name).name == 'why3session.xml')]
        self.assertEqual(generated, [], 'Tracked solver output belongs under ignored verification/tmp/')

    def test_generated_output_is_ignored(self):
        for name in ('tmp/result.json', 'proofs/example/target/debug/proof',
                     'proofs/example/_creusot_erasure/src/lib.rs',
                     'proofs/example/verif/theory/proof.json',
                     'proofs/example/theory.coma', 'proofs/example/why3session.xml'):
            with self.subTest(path=name):
                result = subprocess.run(['git', '-C', str(ROOT), 'check-ignore', '--no-index', '--quiet',
                                         '--', 'verification/' + name], capture_output=True, text=True)
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_authored_configs_locks_and_vectors_remain_trackable(self):
        for name in ('proofs/page-pool/creusot/why3find.json',
                     'proofs/minima-bytes/creusot/why3find.json',
                     'proofs/page-pool/kani/Cargo.lock', 'tools/kani.toml',
                     'proofs/example/tests/vectors.json', 'proofs/example/model.rs'):
            with self.subTest(path=name):
                result = subprocess.run(['git', '-C', str(ROOT), 'check-ignore', '--no-index', '--quiet',
                                         '--', 'verification/' + name], capture_output=True, text=True)
                self.assertEqual(result.returncode, 1, result.stderr)


if __name__ == '__main__':
    unittest.main()
