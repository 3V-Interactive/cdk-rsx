#!/usr/bin/env python3
"""Compile a tiny proc-macro regression with the pinned SDK shell profile."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
import unittest

FACTORY = Path(__file__).resolve().parents[2]
SDK = FACTORY / "cdk-rsx/ver1"


class ContentFreshnessTests(unittest.TestCase):
    def test_older_changed_macro_rebuilds_and_identical_checkout_stays_fresh(self):
        (FACTORY / "tests/tmp").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="cargo-content-", dir=FACTORY / "tests/tmp") as temp:
            base = Path(temp)
            old = time.time() - 3600
            for name, value in (("a", 1), ("b", 2), ("c", 1)):
                checkout = base / name
                files = {
                    "Cargo.toml": '[workspace]\nmembers=["macro","app"]\nresolver="3"\n',
                    "macro/Cargo.toml": '[package]\nname="freshness-macro"\nversion="0.1.0"\nedition="2024"\n[lib]\nproc-macro=true\n',
                    "macro/src/lib.rs": f'#[proc_macro]\npub fn value(_:proc_macro::TokenStream)->proc_macro::TokenStream {{ "{value}".parse().unwrap() }}\n',
                    "app/Cargo.toml": '[package]\nname="freshness-app"\nversion="0.1.0"\nedition="2024"\n[dependencies]\nfreshness-macro={path="../macro"}\n',
                    "app/src/main.rs": 'fn main(){println!("{}",freshness_macro::value!());}\n',
                }
                for relative, contents in files.items():
                    path = checkout / relative
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text(contents)
                    os.utime(path, (old, old))
            self.assertEqual((base / "a/macro/src/lib.rs").stat().st_size,
                             (base / "b/macro/src/lib.rs").stat().st_size)
            env = dict(os.environ, CARGO_TARGET_DIR=str(base / "target"),
                       CARGO_BUILD_JOBS="2", CARGO_INCREMENTAL="0",
                       CARGO_BUILD_FINGERPRINT="mtime",
                       CARGO_UNSTABLE_CHECKSUM_FRESHNESS="false")
            for name, expected in (("a", "1"), ("b", "2"), ("a", "1"), ("c", "1"), ("c", "1")):
                with self.subTest(checkout=name):
                    command = ["bash", "-c", 'set -euo pipefail; source "$1"; shift; exec cargo "$@"',
                               "freshness-test", str(SDK / "tools/env.sh"), "build",
                               "--manifest-path", str(base / name / "Cargo.toml"),
                               "--package", "freshness-app", "--offline",
                               "--message-format=json-render-diagnostics"]
                    result = subprocess.run(command, cwd=base / name, env=env,
                                            capture_output=True, text=True)
                    self.assertEqual(result.returncode, 0, result.stderr)
                    artifacts = [m for line in result.stdout.splitlines() if line.startswith("{")
                                 if (m := json.loads(line)).get("reason") == "compiler-artifact"]
                    executable = next(m["executable"] for m in artifacts if m.get("executable"))
                    actual = subprocess.check_output([executable], text=True).strip()
                    self.assertEqual(actual, expected)
                    if name == "c":
                        self.assertTrue(all(m["fresh"] for m in artifacts), result.stderr)


if __name__ == "__main__":
    unittest.main()
