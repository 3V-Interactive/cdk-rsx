#!/usr/bin/env python3
"""Verify compiled production policies across old-mtime, shared-target checkouts.

Run only while owning the selected Cargo target. --output retains the independent
semantic expectations, actual executable values, source receipts and Cargo logs.
The fixture copies the real policy implementation unchanged; it does not replace
the proc macro with a test hash/parser or inspect generated files as the result.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time


CRATE = Path(__file__).resolve().parents[2]
SDK = CRATE.parents[1]
FACTORY = SDK.parent
OLD_TIME = 1_600_000_000
PACKAGE = "source-policy-freshness-fixture"
MAIN = """#![allow(dead_code)]
#[path = "owner/explicit.rs"]
mod explicit;
#[path = "owner/caller.rs"]
mod caller;
mod unrelated;
const MARKER: u8 = 1;
fn main() {
    let hex = |policy: [u8; 32]| policy.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    println!("SOURCE_POLICY {} {} {MARKER}", hex(explicit::POLICY), hex(caller::POLICY));
}
"""
EXPLICIT = """pub const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!(
    "../../interpretation/selected.rs",
    "../../interpretation/helper.rs",
    "../../interpretation/key.rs",
);
pub const UNLISTED_CALLER_VALUE: u8 = 1;
"""
CALLER = """//! Caller documentation A.
pub const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
/// Production value documentation A.
pub const VALUE: u8 = 1;
#[cfg(test)]
mod tests {
    #[test]
    fn caller_check() { assert_eq!(super::VALUE, 1); }
}
"""
SELECTED = """//! Selected interpretation documentation A.
/// Production function documentation A.
// Production comment A.
pub fn interpret(value: u64) -> u64 { value + 1 }
"""
HELPER = """pub const OFFSET: u8 = 1;
#[cfg(test)]
mod tests {
    #[test]
    fn helper_check() { assert_eq!(super::OFFSET, 1); }
}
"""
KEY = """#[derive(Eq, PartialEq)]
pub struct Key(pub u64);
impl Ord for Key {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.0.cmp(&other.0) }
}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) }
}
impl Drop for Key {
    fn drop(&mut self) { self.0 = 0; }
}
"""
MANIFEST = f"""[package]
name = "{PACKAGE}"
version = "0.1.0"
edition = "2024"
[dependencies]
cdk-rsx-source-policy = {{ path = "../crates/policy" }}
# manifest marker A
"""
COPIED_CRATES = (
    ("cdk-rsx-source-policy", "policy"),
    ("cdk-rsx-compat", "cdk-rsx-compat"),
    ("cdk-rsx-const-sha256", "cdk-rsx-const-sha256"),
)
FIXTURE_MEMBERS = ["package", *(f"crates/{name}" for _, name in COPIED_CRATES)]
WORKSPACE = f'[workspace]\nmembers = {json.dumps(FIXTURE_MEMBERS)}\nresolver = "3"\n'
# The copied product manifest inherits its complete package metadata. Keep the
# fixture aligned when workspace fields such as repository are added.
WORKSPACE += "[workspace.package]\n" + (SDK / "Cargo.toml").read_text().split(
    "[workspace.package]\n", 1)[1].split("\n[", 1)[0]


def write(path, contents):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(contents)


def old_mtimes(root):
    for path in sorted(root.rglob("*"), reverse=True):
        os.utime(path, (OLD_TIME, OLD_TIME))
    os.utime(root, (OLD_TIME, OLD_TIME))


def fixture_inputs(checkout):
    """Record all fixture bytes, including deliberately unselected inputs."""
    files = [checkout / "Cargo.toml", checkout / "Cargo.lock"]
    for name in FIXTURE_MEMBERS:
        files.extend(path for path in (checkout / name).rglob("*") if path.is_file())
    return [(path.relative_to(checkout).as_posix(), path.read_bytes())
            for path in sorted(files)]


def build_arguments(checkout):
    return ["build", "--manifest-path", str(checkout / "Cargo.toml"),
            "--package", PACKAGE, "--offline", "--locked",
            "--message-format=json-render-diagnostics"]


class Probe:
    def __init__(self, output, target):
        self.output = output
        self.target = target
        self.environment = dict(os.environ, CARGO_TARGET_DIR=str(target),
                                CARGO_BUILD_JOBS="2", CARGO_INCREMENTAL="0")
        self.rows = []
        self.elapsed = {}

    def cargo(self, checkout, label, arguments, *, expect_failure=False):
        command = ["bash", "-c",
                   'set -euo pipefail; source "$1"; shift; exec cargo "$@"',
                   "source-policy-test", str(SDK / "tools/env.sh"), *arguments]
        start = time.monotonic()
        result = subprocess.run(command, cwd=checkout, env=self.environment,
                                capture_output=True, text=True)
        self.elapsed[label] = time.monotonic() - start
        (self.output / f"{label}.stdout").write_text(result.stdout)
        (self.output / f"{label}.stderr").write_text(result.stderr)
        if expect_failure:
            if not result.returncode:
                raise AssertionError(f"{label}: Cargo unexpectedly accepted a missing declared input")
        elif result.returncode:
            raise AssertionError(f"{label}: Cargo failed ({result.returncode})\n{result.stderr}")
        return result

    def record(self, row, checkout):
        row["inputs"] = [{"name": name, "size": len(data),
                          "sha256": hashlib.sha256(data).hexdigest()}
                         for name, data in fixture_inputs(checkout)]
        self.rows.append(row)
        (self.output / "results.json").write_text(json.dumps(self.rows, indent=2) + "\n")

    def build(self, checkout, label, marker=1, *, reference=None, changes=(), unchanged=False):
        result = self.cargo(checkout, label, build_arguments(checkout))
        messages = [json.loads(line) for line in result.stdout.splitlines()
                    if line.startswith("{")]
        artifacts = [message for message in messages
                     if message.get("reason") == "compiler-artifact"]
        app = next(message for message in artifacts
                   if message.get("executable") and message["target"]["name"] == PACKAGE)
        actual = subprocess.check_output([app["executable"]], text=True).strip()
        parts = actual.split()
        assert len(parts) == 4 and parts[0] == "SOURCE_POLICY", (label, actual)
        assert parts[3] == str(marker), f"{label}: compiled application marker is stale: {actual}"
        policies = dict(zip(("explicit", "caller"), parts[1:3], strict=True))
        assert all(len(value) == 64 and all(c in "0123456789abcdef" for c in value)
                   for value in policies.values()), (label, actual)
        expected = {name: ("different from " if name in changes else "equal to ") + value
                    for name, value in reference.items()} if reference is not None else "new baseline"
        row = {"case": label, "checkout": str(checkout), "expected": expected,
               "actual": actual, "all_fresh": all(item["fresh"] for item in artifacts),
               "elapsed_seconds": self.elapsed[label],
               "recompiled_units": [item["target"]["name"] for item in artifacts
                                    if not item["fresh"]],
               "artifacts": [{"package_id": item["package_id"], "fresh": item["fresh"]}
                             for item in artifacts]}
        self.record(row, checkout)
        if reference is not None:
            for name, value in reference.items():
                if (policies[name] != value) != (name in changes):
                    raise AssertionError(f"{label}: compiled {name} policy violates source closure/freshness\n"
                                         f"expected: {expected[name]}\nactual:   {policies[name]}")
        if unchanged:
            macros = [item for item in artifacts
                      if item["target"]["name"] == "cdk_rsx_source_policy"]
            assert macros and all(item["fresh"] for item in macros), label
        print(f"PASS {label}: {policies} fresh={row['all_fresh']} "
              f"elapsed={row['elapsed_seconds']:.3f}s", flush=True)
        return policies

    def rejects_missing(self, checkout, label):
        result = self.cargo(checkout, label, build_arguments(checkout), expect_failure=True)
        diagnostics = result.stdout + result.stderr
        assert "policy source" in diagnostics and "helper.rs" in diagnostics, (label, diagnostics)
        self.record({"case": label, "checkout": str(checkout),
                     "expected": "compile failure for missing declared helper.rs",
                     "exit_code": result.returncode, "elapsed_seconds": self.elapsed[label]}, checkout)
        print(f"PASS {label}: missing declared helper rejected", flush=True)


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
    write(baseline / "package/src/owner/explicit.rs", EXPLICIT)
    write(baseline / "package/src/owner/caller.rs", CALLER)
    write(baseline / "package/interpretation/selected.rs", SELECTED)
    write(baseline / "package/interpretation/helper.rs", HELPER)
    write(baseline / "package/interpretation/key.rs", KEY)
    write(baseline / "package/src/unrelated.rs", "pub const VALUE: u8 = 1;\n")
    write(baseline / "package/src/unreferenced/nested/alpha.rs", "// unrelated A\n")
    write(baseline / "package/README.md", "Fixture documentation A.\n")
    for source_package, fixture_package in COPIED_CRATES:
        for relative in ("Cargo.toml", "src/lib.rs"):
            source = SDK / "crates" / source_package / relative
            destination = baseline / "crates" / fixture_package / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, destination)
    probe.cargo(baseline, "lock", ["generate-lockfile", "--offline"])
    probe.cargo(baseline, "metadata", ["metadata", "--format-version", "1", "--offline", "--locked"])
    baseline_policy = probe.build(baseline, "baseline")
    probe.build(baseline, "baseline-repeat", reference=baseline_policy, unchanged=True)

    def manifest(root):
        replace_equal(root / "package/Cargo.toml", "manifest marker A", "manifest marker B")

    def unlisted_main(root):
        replace_equal(root / "package/src/main.rs", "MARKER: u8 = 1", "MARKER: u8 = 2")

    def selected_source(root):
        replace_equal(root / "package/interpretation/selected.rs", "value + 1", "value + 2")

    def declared_helper(root):
        replace_equal(root / "package/interpretation/helper.rs", "OFFSET: u8 = 1", "OFFSET: u8 = 2")

    def custom_ord(root):
        replace_equal(root / "package/interpretation/key.rs", "self.0.cmp(&other.0)", "other.0.cmp(&self.0)")

    def custom_drop(root):
        replace_equal(root / "package/interpretation/key.rs", "self.0 = 0", "self.0 = 1")

    def caller_source(root):
        replace_equal(root / "package/src/owner/caller.rs", "VALUE: u8 = 1", "VALUE: u8 = 2")

    def unlisted_caller(root):
        replace_equal(root / "package/src/owner/explicit.rs", "CALLER_VALUE: u8 = 1", "CALLER_VALUE: u8 = 2")

    def unrelated_module(root):
        replace_equal(root / "package/src/unrelated.rs", "VALUE: u8 = 1", "VALUE: u8 = 2")

    def added_source(root):
        write(root / "package/src/unreferenced/new/deep/beta.rs", "// new directory source\n")

    def deleted_source(root):
        (root / "package/src/unreferenced/nested/alpha.rs").unlink()

    def renamed_directory(root):
        source = root / "package/src/unreferenced/nested"
        source.rename(source.with_name("renamed"))

    def added_test(root):
        write(root / "package/tests/new_test.rs", "#[test]\nfn unrelated_test() { assert_eq!(1, 1); }\n")

    def external_docs(root):
        replace_equal(root / "package/README.md", "documentation A", "documentation B")

    def source_docs(root):
        for relative, before, after in [
            ("interpretation/selected.rs", "Selected interpretation documentation A", "Selected interpretation documentation B"),
            ("interpretation/selected.rs", "Production function documentation A", "Production function documentation B"),
            ("interpretation/selected.rs", "Production comment A", "Production comment B"),
            ("src/owner/caller.rs", "Caller documentation A", "Caller documentation B"),
            ("src/owner/caller.rs", "Production value documentation A", "Production value documentation B"),
        ]:
            replace_equal(root / "package" / relative, before, after)

    def inline_tests(root):
        for relative, assertion in [
            ("interpretation/helper.rs", "assert_eq!(super::OFFSET, 1)"),
            ("src/owner/caller.rs", "assert_eq!(super::VALUE, 1)"),
        ]:
            replace_equal(root / "package" / relative, assertion, assertion.replace(", 1)", ", 2)"))
        for relative in ("interpretation/selected.rs", "src/owner/caller.rs"):
            with (root / "package" / relative).open("a") as stream:
                stream.write("\n#[test]\nfn new_test() { panic!(\"test-only code\"); }\n")

    def implementation_source(root):
        replace_equal(root / "crates/policy/src/lib.rs", 'b"producer"', 'b"Producer"')

    def implementation_resolver(root):
        replace_equal(root / "crates/cdk-rsx-compat/src/lib.rs",
                      '"CDK_RSX_COMPAT_CONTEXT"', '"CDK_RSX_COMPAT_CONTEYT"')

    def implementation_docs(root):
        path = root / "crates/policy/src/lib.rs"
        path.write_text("//! Fixture recipe documentation.\n" + path.read_text())

    def implementation_manifest(root):
        with (root / "crates/policy/Cargo.toml").open("a") as stream:
            stream.write("\n# policy implementation manifest change\n")

    cases = [
        ("identical-checkout", lambda root: None, (), 1),
        ("unlisted-manifest-equal-size", manifest, (), 1),
        ("unlisted-main-equal-size", unlisted_main, (), 2),
        ("selected-source-equal-size", selected_source, ("explicit",), 1),
        ("declared-helper-equal-size", declared_helper, ("explicit",), 1),
        ("custom-ord-equal-size", custom_ord, ("explicit",), 1),
        ("custom-drop-equal-size", custom_drop, ("explicit",), 1),
        ("empty-caller-production-equal-size", caller_source, ("caller",), 1),
        ("explicit-unlisted-caller-equal-size", unlisted_caller, (), 1),
        ("unrelated-module-equal-size", unrelated_module, (), 1),
        ("unrelated-source-add", added_source, (), 1),
        ("unrelated-source-delete", deleted_source, (), 1),
        ("unrelated-directory-rename", renamed_directory, (), 1),
        ("new-test-source", added_test, (), 1),
        ("external-documentation", external_docs, (), 1),
        ("source-doc-comments", source_docs, (), 1),
        ("source-inline-tests", inline_tests, (), 1),
        ("implementation-source-equal-size", implementation_source, ("explicit", "caller"), 1),
        ("implementation-resolver-equal-size", implementation_resolver, ("explicit", "caller"), 1),
        ("implementation-documentation", implementation_docs, (), 1),
        ("implementation-manifest", implementation_manifest, ("explicit", "caller"), 1),
    ]

    def reset_changed():
        if changed.exists():
            shutil.rmtree(changed)
        shutil.copytree(baseline, changed)

    for label, mutate, changes, marker in cases:
        reset_changed()
        mutate(changed)
        old_mtimes(changed)
        assert all(path.stat().st_mtime <= OLD_TIME for path in changed.rglob("*"))
        actual_policy = probe.build(changed, label, marker, reference=baseline_policy, changes=changes)
        probe.build(changed, label + "-repeat", marker, reference=actual_policy, unchanged=True)
        probe.build(baseline, label + "-restore", reference=baseline_policy)

    # A path switch can itself dirty a Cargo unit. In-place edits to declared
    # helpers outside Rust's module graph must invalidate the compiled literal
    # through the real macro's tracked paths. Excluded edits stay excluded.
    in_place = {"declared-helper-equal-size", "custom-ord-equal-size", "custom-drop-equal-size",
                "empty-caller-production-equal-size", "unrelated-module-equal-size",
                "new-test-source", "source-doc-comments", "source-inline-tests"}
    for label, mutate, changes, marker in cases:
        if label not in in_place:
            continue
        reset_changed()
        old_mtimes(changed)
        probe.build(changed, "in-place-" + label + "-baseline", reference=baseline_policy)
        mutate(changed)
        old_mtimes(changed)
        assert all(path.stat().st_mtime <= OLD_TIME for path in changed.rglob("*"))
        actual_policy = probe.build(changed, "in-place-" + label, marker,
                                    reference=baseline_policy, changes=changes)
        probe.build(changed, "in-place-" + label + "-repeat", marker,
                    reference=actual_policy, unchanged=True)

    for label in ("declared-helper-delete", "declared-helper-rename"):
        reset_changed()
        old_mtimes(changed)
        probe.build(changed, label + "-baseline", reference=baseline_policy)
        helper = changed / "package/interpretation/helper.rs"
        if label.endswith("delete"):
            helper.unlink()
        else:
            helper.rename(helper.with_name("helper-renamed.rs"))
        old_mtimes(changed)
        probe.rejects_missing(changed, label)
        shutil.copyfile(baseline / "package/interpretation/helper.rs", helper)
        old_mtimes(changed)
        probe.build(changed, label + "-restore", reference=baseline_policy)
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
