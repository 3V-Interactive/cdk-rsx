#!/usr/bin/env python3
"""Check fixed Wasm and native shell profiles without compiling a crate."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from unittest.mock import patch

FACTORY = Path(__file__).resolve().parents[2]
SDK = FACTORY / "cdk-rsx/ver1"
PROFILE = tomllib.loads((SDK / '.cargo/config.toml').read_text())['target']['wasm64-unknown-unknown']


class ShellProfileTests(unittest.TestCase):
    def test_setup_bootstraps_an_empty_local_rustup_home(self):
        with tempfile.TemporaryDirectory(prefix='compiler-bootstrap-', dir=FACTORY / 'tests/tmp') as temp:
            checkout = Path(temp)
            for relative in ('tools/env.sh', 'tools/wasm-retain/env.sh',
                             'tools/wasm-retain/setup.sh', 'rust-toolchain.toml', '.cargo/config.toml'):
                destination = checkout / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(SDK / relative, destination)
            binaries = checkout / 'bin'
            binaries.mkdir()
            rustup = binaries / 'rustup'
            rustup.write_text('''#!/usr/bin/env python3
import os,sys
from pathlib import Path
root=Path(os.environ['TEST_BOOTSTRAP_ROOT'])
args=sys.argv[1:]
installed=root/'installed'
if args[:2]==['toolchain','install']:
    installed.write_text(installed.read_text()+'install\\n' if installed.exists() else 'install\\n')
    source=root/'sysroot/lib/rustlib/src/rust/library/Cargo.toml'
    source.parent.mkdir(parents=True,exist_ok=True)
    source.write_text('[workspace]\\n')
elif args[:1]==['run'] and installed.exists():
    if args[-1]=='--version': print('rustc test-pinned')
    elif args[-2:]==['--print','sysroot']: print(root/'sysroot')
    else: sys.exit(2)
else: sys.exit(1)
''')
            rustup.chmod(0o755)
            rustc = binaries / 'rustc'
            rustc.write_text('#!/bin/sh\ntouch "$TEST_BOOTSTRAP_ROOT/queried-before-install"\nexit 99\n')
            rustc.chmod(0o755)
            environment = dict(os.environ, PATH=str(binaries) + os.pathsep + os.environ['PATH'],
                               TEST_BOOTSTRAP_ROOT=str(checkout))
            environment.pop('RUSTC', None)
            for _ in range(2):
                result = subprocess.run(['bash', str(checkout / 'tools/wasm-retain/setup.sh')],
                                        env=environment, text=True, capture_output=True)
                self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual((checkout / 'installed').read_text(), 'install\n')
            self.assertFalse((checkout / 'queried-before-install').exists())

    def run_profile(self, script):
        with tempfile.TemporaryDirectory(prefix='wasm-env-', dir=FACTORY / 'tests/tmp') as temp:
            env = dict(os.environ, CARGO_TARGET_DIR=temp, TMPDIR=temp,
                       CARGO_BUILD_TARGET='invalid-inherited-target',
                       CARGO_ENCODED_RUSTFLAGS='--invalid-inherited-flag',
                       CARGO_UNSTABLE_CHECKSUM_FRESHNESS='false', CARGO_BUILD_FINGERPRINT='mtime',
                       RUSTFLAGS='--invalid-inherited-profile')
            result = subprocess.run([
                'bash', '-c', 'set -euo pipefail; source "$1"; python3 -c '
                "'import json,os; print(json.dumps({k:os.environ.get(k) for k in "
                '["CARGO_BUILD_TARGET","ICRUSTMEM_HOST_TARGET","CARGO_ENCODED_RUSTFLAGS","RUSTFLAGS",'
                '"CARGO_HOME","RUSTUP_HOME","RUSTC","RUSTDOC",'
                '"CARGO_UNSTABLE_CHECKSUM_FRESHNESS","CARGO_BUILD_FINGERPRINT"]}))' + "'",
                'test-wasm-env', str(SDK / script),
            ], env=env, text=True, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            actual = json.loads(result.stdout)
            self.assertEqual(actual['CARGO_UNSTABLE_CHECKSUM_FRESHNESS'], 'true')
            self.assertEqual(actual['CARGO_BUILD_FINGERPRINT'], 'content')
            return actual

    def test_canister_profile_overrides_target_and_both_ambient_flag_forms(self):
        actual = self.run_profile('tools/wasm-retain/env.sh')
        self.assertEqual(actual['CARGO_BUILD_TARGET'], 'wasm64-unknown-unknown')
        self.assertIsNone(actual['CARGO_ENCODED_RUSTFLAGS'])
        self.assertEqual(actual['RUSTFLAGS'].split(), PROFILE['rustflags'])

    def test_native_tools_select_host_and_clear_encoded_flags(self):
        actual = self.run_profile('tools/env.sh')
        self.assertEqual(actual['CARGO_BUILD_TARGET'], actual['ICRUSTMEM_HOST_TARGET'])
        self.assertNotIn('wasm', actual['CARGO_BUILD_TARGET'])
        self.assertIsNone(actual['CARGO_ENCODED_RUSTFLAGS'])

    def test_worktree_symlinks_use_physical_shared_cache_paths(self):
        with tempfile.TemporaryDirectory(prefix='env worktree ', dir=FACTORY / 'tests/tmp') as temp:
            checkout = Path(temp)
            (checkout / 'tools').mkdir()
            (checkout / 'tools/env.sh').write_text((SDK / 'tools/env.sh').read_text())
            (checkout / 'rust-toolchain.toml').write_text((SDK / 'rust-toolchain.toml').read_text())
            shared_cache = checkout / 'shared-cargo-home'
            shared_cache.mkdir()
            (checkout / '.cargo-home').symlink_to(shared_cache, target_is_directory=True)
            (checkout / '.rustup').symlink_to((SDK / '.rustup').resolve(), target_is_directory=True)
            with patch.dict(os.environ, CARGO_HOME=str(checkout / '.cargo-home')):
                actual = self.run_profile(checkout / 'tools/env.sh')
            self.assertEqual(actual['CARGO_HOME'], str(shared_cache.resolve()))
            self.assertEqual(actual['RUSTUP_HOME'], str((SDK / '.rustup').resolve()))
            for name in ('RUSTC', 'RUSTDOC'):
                self.assertEqual(actual[name], str(Path(actual[name]).resolve()))


if __name__ == '__main__':
    (FACTORY / 'tests/tmp').mkdir(exist_ok=True)
    unittest.main()
