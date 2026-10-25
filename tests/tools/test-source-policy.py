#!/usr/bin/env python3
"""Verify the compiled source policy across old-mtime, shared-target checkouts.

Run only while owning the selected Cargo target. --output retains the independent
expected digests, actual executable values, compiler artifacts and Cargo logs.
The fixture copies the real policy implementation unchanged; it does not replace
the proc macro with a test hash or inspect a generated file as the result.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import time


FACTORY = Path(__file__).resolve().parents[2]
SDK = FACTORY / "cdk-rsx/ver1"
DOMAIN = b"cdk-rsx-package-source-policy-v1\0"
OLD_TIME = 1_600_000_000
PACKAGE = "source-policy-freshness-fixture"
MAIN = """const POLICY: [u8; 32] = cdk_rsx_source_policy::package_source_policy!();
const MARKER: u8 = 1;
fn main() {
    let policy = POLICY.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    println!("SOURCE_POLICY {policy} {MARKER}");
}
"""
MANIFEST = f"""[package]
name = "{PACKAGE}"
version = "0.1.0"
edition = "2024"
[dependencies]
cdk-rsx-source-policy = {{ path = "../policy" }}
# manifest marker A
"""
WORKSPACE = """[workspace]
members = ["package", "policy"]
resolver = "3"
[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.99"
license = "Apache-2.0"
"""


def write(path, contents):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(contents)


def old_mtimes(root):
    for path in sorted(root.rglob("*"), reverse=True):
        os.utime(path, (OLD_TIME, OLD_TIME))
    os.utime(root, (OLD_TIME, OLD_TIME))


def policy_inputs(checkout):
    package = checkout / "package"
    implementation = checkout / "policy"
    files = {
        "implementation/Cargo.toml": implementation / "Cargo.toml",
        "implementation/src/lib.rs": implementation / "src/lib.rs",
        "package/Cargo.toml": package / "Cargo.toml",
    }
    files.update(("package/" + path.relative_to(package).as_posix(), path)
                 for path in (package / "src").rglob("*.rs") if path.is_file())
    return [(name, path.read_bytes()) for name, path in sorted(files.items())]


def expected_policy(checkout):
    digest = hashlib.sha256(DOMAIN)
    for name, contents in policy_inputs(checkout):
        encoded = name.encode("utf-8")
        digest.update(struct.pack("<Q", len(encoded)))
        digest.update(encoded)
        digest.update(struct.pack("<Q", len(contents)))
        digest.update(contents)
    return digest.hexdigest()


class Probe:
    def __init__(self, output, target):
        self.output = output
        self.target = target
        self.environment = dict(os.environ, CARGO_TARGET_DIR=str(target),
                                CARGO_BUILD_JOBS="2", CARGO_INCREMENTAL="0")
        self.rows = []
        self.elapsed = {}

    def cargo(self, checkout, label, arguments):
        command = ["bash", "-c",
                   'set -euo pipefail; source "$1"; shift; exec cargo "$@"',
                   "source-policy-test", str(SDK / "tools/env.sh"), *arguments]
        start = time.monotonic()
        result = subprocess.run(command, cwd=checkout, env=self.environment,
                                capture_output=True, text=True)
        self.elapsed[label] = time.monotonic() - start
        (self.output / f"{label}.stdout").write_text(result.stdout)
        (self.output / f"{label}.stderr").write_text(result.stderr)
        if result.returncode:
            raise AssertionError(f"{label}: Cargo failed ({result.returncode})\n{result.stderr}")
        return result

    def build(self, checkout, label, marker=1, unchanged=False):
        expected = expected_policy(checkout)
        result = self.cargo(checkout, label, [
            "build", "--manifest-path", str(checkout / "Cargo.toml"),
            "--package", PACKAGE, "--offline", "--locked",
            "--message-format=json-render-diagnostics",
        ])
        messages = [json.loads(line) for line in result.stdout.splitlines()
                    if line.startswith("{")]
        artifacts = [message for message in messages
                     if message.get("reason") == "compiler-artifact"]
        app = next(message for message in artifacts if message.get("executable"))
        actual = subprocess.check_output([app["executable"]], text=True).strip()
        expected_line = f"SOURCE_POLICY {expected} {marker}"
        row = {"case": label, "checkout": str(checkout), "expected": expected,
               "actual": actual, "all_fresh": all(item["fresh"] for item in artifacts),
               "elapsed_seconds": self.elapsed[label],
               "recompiled_units": [item["target"]["name"] for item in artifacts
                                    if not item["fresh"]],
               "artifacts": [{"package_id": item["package_id"], "fresh": item["fresh"]}
                             for item in artifacts],
               "inputs": [{"name": name, "size": len(data),
                           "sha256": hashlib.sha256(data).hexdigest()}
                          for name, data in policy_inputs(checkout)]}
        self.rows.append(row)
        (self.output / "results.json").write_text(json.dumps(self.rows, indent=2) + "\n")
        if actual != expected_line:
            raise AssertionError(f"{label}: compiled policy is stale\n"
                                 f"expected: {expected_line}\nactual:   {actual}")
        if unchanged:
            macros = [item for item in artifacts
                      if item["target"]["name"] == "cdk_rsx_source_policy"]
            assert macros and all(item["fresh"] for item in macros), label
        print(f"PASS {label}: {expected} fresh={row['all_fresh']} "
              f"elapsed={row['elapsed_seconds']:.3f}s", flush=True)
        return expected


def replace_equal(path, old, new):
    assert len(old.encode()) == len(new.encode())
    contents = path.read_text()
    assert contents.count(old) == 1
    path.write_text(contents.replace(old, new))


def run(output, target):
    probe = Probe(output, target)
    baseline = output / "a"
    changed = output / "b"
    baseline.mkdir()
    write(baseline / "Cargo.toml", WORKSPACE)
    write(baseline / "package/Cargo.toml", MANIFEST)
    write(baseline / "package/src/main.rs", MAIN)
    write(baseline / "package/src/unreferenced/nested/alpha.rs", "// payload A\n")
    for relative in ("Cargo.toml", "src/lib.rs"):
        source = SDK / "crates/cdk-rsx-source-policy" / relative
        destination = baseline / "policy" / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
    probe.cargo(baseline, "lock", ["generate-lockfile", "--offline"])
    probe.cargo(baseline, "metadata", ["metadata", "--format-version", "1", "--offline", "--locked"])
    baseline_policy = probe.build(baseline, "baseline")
    probe.build(baseline, "baseline-repeat", unchanged=True)

    def manifest(root):
        replace_equal(root / "package/Cargo.toml", "manifest marker A", "manifest marker B")

    def selected_source(root):
        replace_equal(root / "package/src/main.rs", "MARKER: u8 = 1", "MARKER: u8 = 2")

    def unreferenced_source(root):
        replace_equal(root / "package/src/unreferenced/nested/alpha.rs", "payload A", "payload B")

    def added_source(root):
        write(root / "package/src/unreferenced/nested/beta.rs", "// added source\n")

    def added_directory(root):
        write(root / "package/src/unreferenced/new/deep/beta.rs", "// new directory source\n")

    def deleted_source(root):
        (root / "package/src/unreferenced/nested/alpha.rs").unlink()

    def renamed_source(root):
        source = root / "package/src/unreferenced/nested/alpha.rs"
        source.rename(source.with_name("omega.rs"))

    def renamed_directory(root):
        source = root / "package/src/unreferenced/nested"
        source.rename(source.with_name("renamed"))

    def implementation_source(root):
        replace_equal(root / "policy/src/lib.rs", "32-byte literal", "32-byte Literal")

    def implementation_manifest(root):
        with (root / "policy/Cargo.toml").open("a") as stream:
            stream.write("\n# policy implementation manifest change\n")

    cases = [
        ("identical-checkout", lambda root: None, 1),
        ("manifest-equal-size", manifest, 1),
        ("selected-source-equal-size", selected_source, 2),
        ("unreferenced-source-equal-size", unreferenced_source, 1),
        ("nested-source-add", added_source, 1),
        ("nested-directory-add", added_directory, 1),
        ("nested-source-delete", deleted_source, 1),
        ("nested-source-rename", renamed_source, 1),
        ("nested-directory-rename", renamed_directory, 1),
        ("implementation-source-equal-size", implementation_source, 1),
        ("implementation-manifest", implementation_manifest, 1),
    ]
    for label, mutate, marker in cases:
        if changed.exists():
            shutil.rmtree(changed)
        shutil.copytree(baseline, changed)
        mutate(changed)
        old_mtimes(changed)
        assert all(path.stat().st_mtime <= OLD_TIME for path in changed.rglob("*"))
        actual_policy = probe.build(changed, label, marker)
        if label == "identical-checkout":
            assert actual_policy == baseline_policy
        else:
            assert actual_policy != baseline_policy
        probe.build(changed, label + "-repeat", marker, unchanged=True)
        assert probe.build(baseline, label + "-restore") == baseline_policy

    # A path switch can itself dirty a Cargo unit. Repeat discovery-sensitive
    # mutations in the very same checkout, without changing selected sources,
    # manifests or timestamps to help trigger recompilation.
    for label, mutate, marker in cases[3:9]:
        shutil.rmtree(changed)
        shutil.copytree(baseline, changed)
        old_mtimes(changed)
        assert probe.build(changed, "in-place-" + label + "-baseline") == baseline_policy
        mutate(changed)
        old_mtimes(changed)
        assert all(path.stat().st_mtime <= OLD_TIME for path in changed.rglob("*"))
        assert probe.build(changed, "in-place-" + label, marker) != baseline_policy
        probe.build(changed, "in-place-" + label + "-repeat", marker, unchanged=True)
    print(f"Source policy freshness passed; evidence: {output}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="new evidence directory")
    parser.add_argument("--target-dir", type=Path, required=True,
                        help="exclusively leased Cargo target; this script does not acquire its lease")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    try:
        run(output, args.target_dir.resolve())
    except (AssertionError, OSError, subprocess.SubprocessError) as error:
        (output / "failure.txt").write_text(str(error) + "\n")
        print(str(error), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
