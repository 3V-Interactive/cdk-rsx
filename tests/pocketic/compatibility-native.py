#!/usr/bin/env python3
"""Run SDK checks from the exact source tree and compiler of a recorded build."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--build-manifest", required=True, type=Path)
parser.add_argument("--cargo-manifest", required=True, type=Path)
parser.add_argument("--fixture", action="store_true", help="test the recorded application library")
args = parser.parse_args()
receipt = json.loads(args.build_manifest.read_text())
assert receipt["format"] == "cdk-rsx-typed-root-artifacts-v1"
assert receipt["sourceUnchangedDuringBuild"] is True
build = receipt["canonicalBuild"]
compiler = Path(build["compiler_path"]).resolve(strict=True)
compiler_facts = subprocess.check_output([compiler, "-Vv"], text=True)
assert compiler_facts == receipt["compiler"], "Native gate must use the recorded compiler"
source = {Path(row["path"]).resolve(): row for row in receipt["sources"]}
manifest = args.cargo_manifest.resolve(strict=True)
assert manifest in source, "Native tests must use the source tree recorded by this build"
if args.fixture:
    assert manifest == Path(build["manifest_path"]).resolve(strict=True), "Expected the recorded application manifest"
for path, row in source.items():
    data = path.read_bytes()
    assert hashlib.sha256(data).hexdigest() == row["sha256"], f"Frozen source changed: {path}"
    assert len(data) == row["bytes"]
environment = dict(os.environ, RUSTC=str(compiler), RUSTDOC=str(compiler.with_name("rustdoc")),
                   CARGO_BUILD_TARGET=build["host"], CARGO_ENCODED_RUSTFLAGS="", RUSTFLAGS="",
                   CARGO_UNSTABLE_CHECKSUM_FRESHNESS="true", CARGO_BUILD_FINGERPRINT="content")
for key in tuple(environment):
    if key.startswith("CDK_RSX_COMPAT_"):
        del environment[key]
subprocess.run([str(compiler.with_name("cargo")), "test", "--manifest-path", str(manifest),
                "--target", build["host"], "--lib" if args.fixture else "--workspace", "--offline", "--locked"],
               check=True, cwd=manifest.parent, env=environment)
if args.fixture:
    sys.exit(0)
subprocess.run([sys.executable, str(manifest.parent / "tools/test-compatibility.py")],
               check=True, cwd=manifest.parent, env=environment)
subprocess.run([sys.executable, "-m", "unittest", "discover", "-s",
                str(manifest.parent / "crates/cdk-rsx-wasm/tests"), "-p", "test_*compat*.py"],
               check=True, cwd=manifest.parent, env=environment)
