#!/usr/bin/env python3
"""Verify frozen target converters/helpers reach the installed root catalog.

Source tools/env.sh first. This generates one owner-local V1/V2 client below a
fresh tests/tmp output and runs actual native migration. It checks compiled
catalogs and row/index behavior; it does not qualify IC KEEP or rollback.
"""
from __future__ import annotations

import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time


HARNESS = Path(__file__).resolve().parents[2]
SDK = HARNESS / "cdk-rsx"
ASHROOT = SDK / "ver1/crates/cdk-rsx-ashroot"
OLD_TIME = 1_600_000_000
PACKAGE = "ashroot-versioned-policy-client"

FILES = {
    "src/main.rs": r'''
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features, dead_code)]
mod domain;
mod root;
fn main() {
    let actor = root::migrate(root::install());
    let value = root::value(&actor);
    let hex = |value: [u8; 32]| value.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let (source, target, physical, root_module) = root::contracts(&actor);
    println!("VERSIONED_POLICY {} {} {} {} {value}",
        hex(source), hex(target), hex(physical), hex(root_module));
}
''',
    "src/domain/mod.rs": "pub mod memory;\n",
    "src/domain/memory/mod.rs": "pub mod v1;\npub mod v2;\npub use v2 as current;\n",
    "src/domain/memory/v1.rs": r'''
use cdk_rsx_ashroot::{DatabaseSpec, I0, TableSpec, backend::Nyxus};
pub struct Domain;
pub struct Rows;
const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
cdk_rsx_ashroot::record! { pub struct Row { pub score: u64 } }
// SAFETY: the row contains only immutable resource-free keys. This complete
// frozen file captures row interpretation and the selected empty index list.
unsafe impl TableSpec for Rows {
    type Key = u64; type Row = Row; type Backend = Nyxus;
    type Position = I0; type Indexes = cdk_rsx_ashroot::list![];
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for Domain {
    type Key = u64; type Tables = cdk_rsx_ashroot::list![Rows];
    const POLICY: [u8; 32] = POLICY;
}
''',
    "src/domain/memory/v2.rs": r'''
use cdk_rsx_ashroot::{DatabaseSpec, I0, Ordered, TableSpec, backend::{Nyxus, Resources},
    migration::{self, Recode, Sink}};
use cdk_rsx_store::{Detached, Upgrade};
#[path = "v2_rules.rs"]
mod rules;
pub struct Domain;
#[path = "v2_table.rs"]
mod table;
pub use table::Rows;
// The target owns the complete converter and its explicit frozen helper input.
const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("v2.rs", "v2_rules.rs");
cdk_rsx_ashroot::record! { pub struct Row { pub score: u64, pub level: u64 } }
cdk_rsx_ashroot::projection! { pub ByScore for Rows [I0] -> u64 {
    dependencies: [POLICY], project: |row: &Row| Ok(Some(row.score)),
} }
impl DatabaseSpec for Domain {
    type Key = u64; type Tables = cdk_rsx_ashroot::list![Rows];
    const POLICY: [u8; 32] = POLICY;
}
// Target conversion documentation A.
fn convert(row: &super::v1::Row, sink: &mut Sink<'_, '_, Rows>) -> cdk_rsx_ashroot::Result<()> {
    sink.store(Row { score: rules::score(row.score) + 1, level: 1 })
}
pub fn migrate<'s>(upgrade: &Upgrade<'s>, source: Detached<'s, cdk_rsx_ashroot::Memory<super::v1::Domain>>)
    -> Detached<'s, cdk_rsx_ashroot::Memory<Domain>>
{
    migration::migrate::<super::v1::Domain, Domain, _>(upgrade, source,
        &Resources::default(), cdk_rsx_ashroot::mappers!(migration::from::<super::v1::Rows, _>(Recode(convert))),
        cdk_rsx_ashroot::Limits { rows: 8, edges: 8, bytes: 4096 })
}
#[cfg(test)]
mod tests {
    #[test]
    fn test_only_value() { assert_eq!(1, 1); }
}
''',
    "src/domain/memory/v2_table.rs": r'''
use super::{ByScore, Row};
// This isolated constant base policy makes the macro itself responsible for
// capturing the inline validator: the parent does not source-capture this file.
// SAFETY: resource-free immutable rows and pure literal validation/projection.
// Inline validator documentation A.
cdk_rsx_ashroot::table! { unsafe pub Rows {
    key: u64, row: Row, backend: cdk_rsx_ashroot::backend::Nyxus, position: cdk_rsx_ashroot::I0,
    indexes: cdk_rsx_ashroot::list![cdk_rsx_ashroot::Ordered<ByScore>], policy: [0x51; 32],
    validate: |row| if row.level <= 7 { Ok(()) } else { Err(cdk_rsx_ashroot::Error::InvalidKey) },
} }
''',
    "src/domain/memory/v2_rules.rs": r'''
// External frozen rule documentation A.
pub fn score(value: u64) -> u64 { value + 3 }
''',
    "src/root/memory/mod.rs": "pub mod v1;\npub mod v2;\npub use v2 as current;\n",
    "src/root/memory/v1.rs": r'''
cdk_rsx_store::module_memory! {
    owner = crate::root, data = (), dependencies = [];
    pub struct Memory;
    pub struct Children { pub(in crate::root) domain: cdk_rsx_ashroot::Memory<crate::domain::memory::v1::Domain> }
}
''',
    "src/root/memory/v2.rs": r'''
cdk_rsx_store::module_memory! {
    owner = crate::root, data = (), dependencies = [];
    pub struct Memory;
    pub struct Children { pub(in crate::root) domain: cdk_rsx_ashroot::Memory<crate::domain::memory::v2::Domain> }
}
''',
    "src/root/mod.rs": r'''
pub mod memory;
use crate::domain::memory::{v1, current as v2};
use cdk_rsx_ashroot::{Database, backend::Resources};
use cdk_rsx_store::{Actor, Catalog, ModuleMemory, Store, catalog};
use std::ops::Bound::Unbounded;
pub fn install() -> Actor<memory::v1::Memory> {
    Store::default().install(&memory::v1::KEY, |scope| {
        let root = scope.create(&memory::v1::KEY, ())?;
        let domain = Database::<v1::Domain>::create(scope, &Resources::default()).unwrap();
        let db = Database::<v1::Domain>::bind(scope, domain.reference(), Resources::default()).unwrap();
        db.insert::<v1::Rows>(scope, 1, v1::Row { score: 7 }).unwrap();
        root.reference().children(scope, &memory::v1::KEY)?.domain.attach(scope, domain)?;
        Ok(root)
    }).unwrap()
}
pub fn migrate(source: Actor<memory::v1::Memory>) -> Actor<memory::current::Memory> {
    source.upgrade(&memory::v1::KEY, &memory::v2::KEY, |_, ()| Ok(()), |upgrade, old, new| {
        let source = old.domain.take(upgrade.scope())?.unwrap();
        new.domain.attach(upgrade.scope(), v2::migrate(upgrade, source))?;
        Ok(())
    }).unwrap()
}
pub fn value(actor: &Actor<memory::current::Memory>) -> u64 {
    actor.read(|scope, root| {
        let reference = root.children(scope, &memory::v2::KEY)?.domain.reference(scope)?.unwrap();
        let db = Database::<v2::Domain>::bind(scope, reference, Resources::default()).unwrap();
        let score = db.read::<v2::Rows, _>(scope, |table| {
            let (score, level) = table.with_row(1, |row| row.map(|row| (row.score, row.level)))?.unwrap();
            assert_eq!(level, 1);
            let entries = table.index::<v2::ByScore>().entries((Unbounded, Unbounded), None, 8)?
                .collect::<cdk_rsx_ashroot::Result<Vec<_>>>()?;
            assert_eq!(entries, [(score, 1)]);
            Ok(score)
        }).unwrap();
        Ok(score)
    }).unwrap()
}
// The target catalog is selected by the exact Actor type returned by migration,
// matching the catalog type used by the SDK root's installed admission digest.
pub fn contracts(_: &Actor<memory::current::Memory>) -> ([u8; 32], [u8; 32], [u8; 32], [u8; 32]) {
    const SOURCE: Catalog = catalog::<memory::v1::Memory>();
    const TARGET: Catalog = catalog::<memory::current::Memory>();
    (SOURCE.digest(&[]), TARGET.digest(&[]),
        <memory::current::Memory as ModuleMemory>::physical_contract(),
        <memory::current::Memory as ModuleMemory>::CONTRACT)
}
''',
}


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def identity(path: Path) -> dict[str, str]:
    def git(*arguments: str) -> str:
        return subprocess.check_output(["git", "-C", str(path), *arguments], text=True).strip()
    return {"root": str(path), "revision": git("rev-parse", "HEAD"),
            "changes": git("status", "--short", "--untracked-files=no")}


def source_inventory() -> dict[str, str]:
    paths = [*ASHROOT.glob("src/**/*.rs"), ASHROOT / "Cargo.toml", SDK / "ver1/Cargo.lock",
             *SDK.glob("ver1/crates/**/*.rs"), *SDK.glob("ver1/crates/**/Cargo.toml"),
             Path(__file__).resolve()]
    return {str(path.relative_to(HARNESS)): sha(path) for path in sorted(paths)}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="fresh directory below tests/tmp")
    parser.add_argument("--target-dir", type=Path, required=True, help="exclusively owned Cargo cache")
    args = parser.parse_args()
    output, target = args.output.resolve(), args.target_dir.resolve()
    if output.exists() or not output.is_relative_to((HARNESS / "tests/tmp").resolve()):
        parser.error("--output must be a fresh directory below tests/tmp")
    if target == output or output.is_relative_to(target) or target.is_relative_to(output):
        parser.error("target and artifact directories must be separate")
    if (not os.environ.get("RUSTC") or not os.environ.get("ICRUSTMEM_TOOLCHAIN")
            or os.environ.get("CARGO_BUILD_FINGERPRINT") != "content"):
        parser.error("source tools/env.sh for the pinned compiler and content freshness first")
    output.mkdir(parents=True)
    target.mkdir(parents=True, exist_ok=True)
    lease = (target / ".ashroot-versioned-policy.lock").open("a+")
    try:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        parser.error("another versioned-policy check owns this target")
    client = output / "client"
    client.mkdir()
    dependencies = {"cdk-rsx-ashroot": ASHROOT, **{
        name: SDK / "ver1/crates" / name
        for name in ("cdk-rsx-store", "cdk-rsx-memory-abi", "cdk-rsx-source-policy")
    }}
    manifest = ["[package]", f'name = "{PACKAGE}"', 'version = "0.0.0"', 'edition = "2024"',
                "", "[workspace]", 'resolver = "3"', "", "[dependencies]"]
    manifest.extend(f'{name} = {{ path = {json.dumps(str(path))}, default-features = false }}'
                    for name, path in dependencies.items())
    manifest.extend(["", "[profile.dev]", "debug = 0", "incremental = false", ""])
    (client / "Cargo.toml").write_text("\n".join(manifest))
    shutil.copyfile(SDK / "ver1/Cargo.lock", client / "Cargo.lock")
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL="0")
    receipt = {"format": "ashroot-versioned-policy-v1", "compiler": env["RUSTC"],
               "toolchain": env["ICRUSTMEM_TOOLCHAIN"], "harness": identity(HARNESS),
               "sdk": identity(SDK), "target_dir": str(target),
               "scope": "native migration and compiled installed-type catalog; no IC qualification",
               "source_inputs": source_inventory(), "cases": []}

    def save() -> None:
        (output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")

    def command(name: str, arguments: list[str]) -> subprocess.CompletedProcess:
        argv = ["cargo", *arguments]
        started = time.monotonic()
        try:
            result = subprocess.run(argv, cwd=client, env=env, capture_output=True, text=True, timeout=900)
        except subprocess.TimeoutExpired as error:
            for suffix, contents in (("stdout", error.stdout), ("stderr", error.stderr)):
                (output / f"{name}.{suffix}.log").write_text(
                    contents.decode() if isinstance(contents, bytes) else contents or "")
            raise RuntimeError(f"{name} exceeded 900s; partial logs preserved") from error
        (output / f"{name}.stdout.log").write_text(result.stdout)
        (output / f"{name}.stderr.log").write_text(result.stderr)
        (output / f"{name}.command.json").write_text(json.dumps({
            "argv": argv, "cwd": str(client), "returncode": result.returncode,
            "elapsed_seconds": time.monotonic() - started,
        }, indent=2) + "\n")
        if result.returncode:
            raise RuntimeError(f"{name} failed; see preserved logs")
        return result

    def sources(replacements: tuple[tuple[str, str, str], ...]) -> None:
        files = FILES.copy()
        for filename, before, after in replacements:
            assert len(before.encode()) == len(after.encode()), filename
            assert files[filename].count(before) == 1, (filename, before)
            files[filename] = files[filename].replace(before, after)
        for filename, contents in files.items():
            path = client / filename
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(contents.lstrip("\n"))
            os.utime(path, (OLD_TIME, OLD_TIME))

    save()
    try:
        sources(())
        command("metadata", ["metadata", "--offline", "--format-version=1"])
        receipt["lock_sha256"] = sha(client / "Cargo.lock")
        baseline = None
        changed_targets = set()
        cases = [
            ("baseline", (), 11, False),
            ("converter-only", (("src/domain/memory/v2.rs", "score(row.score) + 1", "score(row.score) + 2"),), 12, True),
            ("frozen-rule-only", (("src/domain/memory/v2_rules.rs", "value + 3", "value + 5"),), 13, True),
            ("validator-body-only", (("src/domain/memory/v2_table.rs", "row.level <= 7", "row.level <= 8"),), 11, True),
            ("comments-and-tests-only", (
                ("src/domain/memory/v2.rs", "conversion documentation A", "conversion documentation B"),
                ("src/domain/memory/v2_rules.rs", "rule documentation A", "rule documentation B"),
                ("src/domain/memory/v2.rs", "assert_eq!(1, 1)", "assert_eq!(1, 2)"),
                ("src/domain/memory/v2_table.rs", "validator documentation A", "validator documentation B"),
            ), 11, False),
            ("baseline-restored", (), 11, False),
        ]
        for name, replacements, score, changes in cases:
            sources(replacements)
            shutil.copytree(client / "src", output / "sources" / name)
            result = command(name, ["run", "--locked", "--offline", "--quiet"])
            parts = result.stdout.strip().split()
            if len(parts) != 6 or parts[0] != "VERSIONED_POLICY":
                raise RuntimeError(f"{name}: malformed executable result")
            actual = dict(zip(("source", "target", "physical", "root_module"), parts[1:5], strict=True))
            if any(len(value) != 64 or any(c not in "0123456789abcdef" for c in value)
                   for value in actual.values()) or parts[5] != str(score):
                raise RuntimeError(f"{name}: unexpected compiled policy or migrated row")
            if baseline is None:
                baseline = actual
            else:
                for key, value in actual.items():
                    if (value != baseline[key]) != (key == "target" and changes):
                        raise RuntimeError(f"{name}: unexpected {key} catalog/contract change")
            if changes:
                if actual["target"] in changed_targets:
                    raise RuntimeError(f"{name}: changed target reused another variant's catalog")
                changed_targets.add(actual["target"])
            receipt["cases"].append({"name": name, "actual": actual, "score": score,
                "expected_target_change": changes, "passed": True,
                "source_files": {filename: sha(client / filename) for filename in FILES}})
            save()
            print(f"{name}: passed", flush=True)
        receipt["source_inputs_after"] = source_inventory()
        if receipt["source_inputs_after"] != receipt["source_inputs"]:
            raise RuntimeError("product inputs changed during check; rerun with frozen sources")
        receipt["passed"] = True
        save()
        print(f"versioned policy capture passed; receipt: {output / 'result.json'}", flush=True)
        return 0
    except (RuntimeError, OSError, subprocess.SubprocessError, AssertionError) as error:
        receipt["passed"] = False
        receipt["failure"] = str(error)
        save()
        print(f"versioned policy capture failed: {error}; evidence: {output}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
