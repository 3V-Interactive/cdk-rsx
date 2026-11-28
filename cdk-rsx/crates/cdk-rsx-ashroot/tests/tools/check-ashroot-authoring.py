#!/usr/bin/env python3
"""Check public Ashroot authoring boundaries with one valid client first.

Source tools/env.sh before invocation. The caller owns --target-dir exclusively.
Generated source, locks, diagnostics and the result receipt remain under a new
--output directory below tests/tmp. This does not qualify IC lifecycle behavior.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time


ASHROOT = Path(__file__).resolve().parents[2]
SDK = ASHROOT.parents[1]
HARNESS = SDK.parent

SOURCE = r'''
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features)]
use cdk_rsx_ashroot::{Database, DatabaseSpec, TableSpec, Projection, Ordered, Foreign,
    Cascade, Restrict, I0, I1, Result, backend::{Nyxus, Resources}};
use cdk_rsx_engine_nyxus::NyxusData;

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-authoring-client-v1", &[include_str!("@@FILE@@")]);

#[derive(NyxusData)]
struct Row { score: u64, parent: u64, has_parent: bool }
struct Source;
struct Target;
struct Impostor;
struct Demo;
struct ByScore;
struct ByParent;
struct TargetParent;

impl Projection<Source> for ByScore {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> Result<Option<u64>> { Ok(Some(row.score)) }
}
impl Projection<Source> for ByParent {
    type Key = u64;
    type Position = @@PARENT_INDEX_POSITION@@;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> Result<Option<u64>> { Ok(row.has_parent.then_some(row.parent)) }
}
impl Projection<Target> for TargetParent {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> Result<Option<u64>> { Ok(row.has_parent.then_some(row.parent)) }
}
@@UNSAFE@@ impl TableSpec for Source {
    type Key = u64;
    type Row = Row;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![Ordered<ByScore>, Foreign<ByParent, @@SOURCE_TARGET@@, @@SOURCE_RULE@@>];
    type Position = @@SOURCE_POSITION@@;
    const POLICY: [u8; 32] = POLICY;
}
unsafe impl TableSpec for Target {
    type Key = u64;
    type Row = Row;
    type Backend = Nyxus;
    type Indexes = @@TARGET_INDEXES@@;
    type Position = I1;
    const POLICY: [u8; 32] = POLICY;
}
unsafe impl TableSpec for Impostor {
    type Key = u64;
    type Row = Row;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![];
    type Position = I1;
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for Demo {
    type Key = u64;
    type Tables = @@TABLES@@;
    const POLICY: [u8; 32] = POLICY;
}
mod app {
    use super::*;
    use cdk_rsx_store::{Actor, Store};
    cdk_rsx_store::module_memory! {
        owner = crate::app,
        data = (),
        dependencies = [POLICY];
        pub(crate) struct Memory;
        pub struct Children { db: cdk_rsx_ashroot::Memory<Demo> }
    }
    pub fn install() -> (Actor<Memory>, Database<Demo>) {
        let actor = Store::default().install(&KEY, |scope| {
            let root = scope.create(&KEY, ())?;
            root.reference().children(scope, &KEY)?.db.attach(scope,
                Database::<Demo>::create(scope, &Resources::default()).unwrap())?;
            Ok(root)
        }).unwrap();
        let db = actor.read(|scope, root| {
            let reference = root.children(scope, &KEY)?.db.reference(scope)?.unwrap();
            Ok(Database::bind(scope, reference, Resources::default()).unwrap())
        }).unwrap();
        (actor, db)
    }
}
@@EXTRA@@
fn main() {
    let (actor, db) = app::install();
    @@BODY@@
}
'''

VALID_BODY = r'''
actor.with(|scope, _| {
    db.insert::<Source>(scope, 1, Row { score: 7, parent: 0, has_parent: false }).unwrap();
    Ok(())
}).unwrap();
actor.read(|scope, _| {
    let score = db.with_row::<Source, _>(scope, 1, |row| row.map(|row| row.score)).unwrap();
    assert!(db.contains_key::<Source>(scope, 1).unwrap());
    assert_eq!(score, Some(7));
    Ok(())
}).unwrap();
'''

CASES = [
    {"name": "private_memory_key", "body": "let _ = cdk_rsx_ashroot::Memory::<Demo>::KEY;",
     "codes": ["E0624"], "pattern": r"associated constant.*KEY.*private"},
    {"name": "private_rows", "extra": "fn raw(state: &cdk_rsx_ashroot::backend::State<Source>) { let _ = &state.rows; }",
     "codes": ["E0616"], "pattern": r"field.*rows.*private"},
    {"name": "private_indexes", "extra": "fn raw(state: &cdk_rsx_ashroot::backend::State<Source>) { let _ = &state.indexes; }",
     "codes": ["E0616"], "pattern": r"field.*indexes.*private"},
    {"name": "construct_permit", "body": "let _ = cdk_rsx_ashroot::backend::Permit(());",
     "codes": ["E0603"], "pattern": r"constructor.*Permit.*private"},
    {"name": "mutate_read_index", "body": r'''
        actor.read(|scope, _| {
            db.read::<Source, _>(scope, |table| {
                table.index::<ByScore>().insert(7, 1);
                Ok(())
            }).unwrap();
            Ok(())
        }).unwrap();''',
     "codes": ["E0599"], "pattern": r"no method named.*insert"},
    {"name": "mutable_row_escape", "body": r'''
        actor.read(|scope, _| {
            db.read::<Source, _>(scope, |table| { let _ = table.get_mut(1); Ok(()) }).unwrap();
            Ok(())
        }).unwrap();''',
     "codes": ["E0599"], "pattern": r"no method named.*get_mut"},
    {"name": "safe_tablespec_impl", "unsafe": "",
     "codes": ["E0200"], "pattern": r"requires an.*unsafe impl"},
    {"name": "set_null_requires_nullable",
     "extra": "fn require_definition<D: cdk_rsx_ashroot::index::Definition<Source>>() {}",
     "body": "require_definition::<Foreign<ByParent, Target, cdk_rsx_ashroot::SetNull>>();",
     "codes": ["E0277"], "pattern": r"NullableProjection.*not satisfied|NullableProjection.*not implemented"},
    {"name": "nullable_presence_type", "extra": r'''
        cdk_rsx_ashroot::record! { struct BadRow { present:u8, key:u64 } }
        struct BadTable;
        unsafe impl TableSpec for BadTable {
            type Key=u64; type Row=BadRow; type Backend=Nyxus;
            type Indexes=cdk_rsx_ashroot::list![]; type Position=I0;
            const POLICY:[u8;32]=POLICY;
        }
        cdk_rsx_ashroot::nullable_projection! { Bad for BadTable [I0] {
            present:present, key:key, dependencies:[POLICY],
        }}''',
     "codes": ["E0308"], "pattern": r"mismatched types|expected.*bool|expected.*u8"},
    {"name": "scope_borrow_escape", "body": "let _escaped = actor.read(|scope, _| Ok(scope)).unwrap();",
     "pattern": r"lifetime may not live long enough|borrowed data escapes"},
    {"name": "row_borrow_escape", "body": r'''
        let _escaped = actor.read(|scope, _| {
            Ok(db.read::<Source, _>(scope, |table| {
                table.with_row(1, |row| row.unwrap())
            }).unwrap())
        }).unwrap();''',
     "pattern": r"lifetime may not live long enough|borrowed data escapes"},
    {"name": "direct_row_borrow_escape", "body": r'''
        let _escaped = actor.read(|scope, _| {
            Ok(db.with_row::<Source, _>(scope, 1, |row| row.unwrap()).unwrap())
        }).unwrap();''',
     "pattern": r"lifetime may not live long enough|borrowed data escapes"},
    {"name": "record_conditional_field", "extra": r'''
        cdk_rsx_ashroot::record! { struct Conditional { #[cfg(any())] hidden:u64, visible:u64 } }
        ''', "codes": [], "pattern": r"record! does not support field cfg or cfg_attr"},
    {"name": "record_conditional_field_attribute", "extra": r'''
        cdk_rsx_ashroot::record! { struct Conditional { #[cfg_attr(all(), cfg(any()))] hidden:u64, visible:u64 } }
        ''', "codes": [], "pattern": r"record! does not support field cfg or cfg_attr"},
    {"name": "table_field_order", "extra": r'''
        cdk_rsx_ashroot::table! {
            unsafe Unordered {
                key: u64, row: Row, position: I0, backend: Nyxus,
                indexes: cdk_rsx_ashroot::list![], policy: POLICY,
            }
        }
        ''', "codes": [], "pattern": r"table! expects key, row, backend, position, indexes, policy"},
    {"name": "query_cannot_write", "body": r'''
        actor.read(|scope, _| {
            db.insert::<Source>(scope, 1, Row { score: 7, parent: 0, has_parent: false }).unwrap();
            Ok(())
        }).unwrap();''',
     "codes": ["E0308"], "pattern": r"ReadScope"},
    {"name": "wrong_table_position", "source_position": "I1", "body": "let _ = (actor, db);",
     "codes": ["E0080"], "pattern": r"table position must match its list position"},
    {"name": "wrong_index_position", "parent_index_position": "I0",
     "codes": ["E0080"], "pattern": r"index position must match its list position"},
    {"name": "wrong_list_count", "tables": "cdk_rsx_ashroot::List<cdk_rsx_ashroot::Cons<Source, cdk_rsx_ashroot::Cons<Target, cdk_rsx_ashroot::Nil>>, 1>",
     "codes": ["E0080"], "pattern": r"schema list count mismatch"},
    {"name": "missing_foreign_target", "tables": "cdk_rsx_ashroot::list![Source]",
     "codes": ["E0080"], "pattern": r"foreign target is missing from the database"},
    {"name": "wrong_foreign_target", "source_target": "Impostor",
     "codes": ["E0080"], "pattern": r"foreign target type does not match its database position"},
    {"name": "row_iterator_escape", "body": r'''
        let _escaped = actor.read(|scope, _| {
            Ok(db.read::<Source, _>(scope, |table| {
                Ok(table.rows((core::ops::Bound::Unbounded, core::ops::Bound::Unbounded), None, 10, |id, row| Ok((id, row.score))))
            }).unwrap())
        }).unwrap();''',
     "pattern": r"lifetime may not live long enough|borrowed data escapes"},
    {"name": "mapped_row_reference_escape", "body": r'''
        actor.read(|scope, _| {
            db.read::<Source, _>(scope, |table| {
                let _rows = table.rows((core::ops::Bound::Unbounded, core::ops::Bound::Unbounded), None, 10, |_, row| Ok(row));
                Ok(())
            }).unwrap();
            Ok(())
        }).unwrap();''',
     "pattern": r"lifetime may not live long enough|borrowed data escapes"},
    {"name": "index_iterator_escape", "body": r'''
        let _escaped = actor.read(|scope, _| {
            Ok(db.read::<Source, _>(scope, |table| {
                table.index::<ByScore>().entries((core::ops::Bound::Unbounded, core::ops::Bound::Unbounded), None, 10)
            }).unwrap())
        }).unwrap();''',
     "pattern": r"lifetime may not live long enough|borrowed data escapes"},
]


def fixture(name: str, case: dict) -> str:
    values = {
        "FILE": f"{name}.rs", "UNSAFE": case.get("unsafe", "unsafe"),
        "SOURCE_RULE": case.get("source_rule", "Restrict"),
        "SOURCE_TARGET": case.get("source_target", "Target"),
        "SOURCE_POSITION": case.get("source_position", "I0"),
        "PARENT_INDEX_POSITION": case.get("parent_index_position", "I1"),
        "TARGET_INDEXES": case.get("target_indexes", "cdk_rsx_ashroot::list![]"),
        "TABLES": case.get("tables", "cdk_rsx_ashroot::list![Source, Target]"),
        "BODY": case.get("body", VALID_BODY), "EXTRA": case.get("extra", ""),
    }
    source = SOURCE
    for key, value in values.items():
        source = source.replace(f"@@{key}@@", value)
    if "@@" in source:
        raise ValueError(f"unexpanded fixture placeholder in {name}")
    return source


def identity(path: Path) -> dict:
    def git(*args: str) -> str:
        return subprocess.run(["git", "-C", str(path), *args], check=True,
                              capture_output=True, text=True).stdout.strip()
    return {"root": str(path), "revision": git("rev-parse", "HEAD"),
            "changes": git("status", "--short", "--untracked-files=no")}


def diagnostic_text(message: dict) -> str:
    # Match compiler explanation/labels, never source snippets printed by rustc.
    text = [message.get("message", "")]
    text.extend(span.get("label") or "" for span in message.get("spans", []))
    text.extend(diagnostic_text(child) for child in message.get("children", []))
    return "\n".join(text)


def cargo_errors(output: str) -> list[dict]:
    errors = []
    for line in output.splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if event.get("reason") == "compiler-message" and event["message"].get("level") == "error":
            errors.append(event["message"])
    return errors


def source_inventory() -> dict[str, str]:
    inputs = [*sorted((ASHROOT / "src").rglob("*.rs")), ASHROOT / "Cargo.toml",
              SDK / "Cargo.lock", Path(__file__).resolve()]
    return {str(path.relative_to(HARNESS)): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in inputs}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True,
                        help="new artifact directory below tests/tmp")
    parser.add_argument("--target-dir", type=Path, required=True,
                        help="caller-owned Cargo cache, used by this process only")
    parser.add_argument("--timeout", type=int, default=900, help="seconds per command")
    args = parser.parse_args()
    output, target = args.output.resolve(), args.target_dir.resolve()
    if not output.is_relative_to((HARNESS / "tests/tmp").resolve()):
        parser.error("--output must resolve below tests/tmp")
    if output.exists():
        parser.error("--output must be fresh; existing evidence is never overwritten")
    if target == output or output.is_relative_to(target) or target.is_relative_to(output):
        parser.error("artifact output and reusable target must be separate directories")
    if not os.environ.get("RUSTC") or not os.environ.get("ICRUSTMEM_TOOLCHAIN"):
        parser.error("source tools/env.sh first to select the SDK's pinned compiler")
    if os.environ.get("CARGO_BUILD_FINGERPRINT") != "content":
        parser.error("source tools/env.sh first: content-based Cargo freshness is required")
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    output.mkdir(parents=True)
    target.mkdir(parents=True, exist_ok=True)
    import fcntl
    lease = (target / ".ashroot-authoring.lock").open("a+")
    try:
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        parser.error("another authoring check owns this target directory")
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(target)
    env["CARGO_INCREMENTAL"] = "0"
    workspace = output / "client"
    bins = workspace / "src" / "bin"
    bins.mkdir(parents=True)
    cases = [{"name": "valid_control", "positive": True},
             {"name": "valid_cascade_cycle", "positive": True, "source_rule": "Cascade",
              "target_indexes": "cdk_rsx_ashroot::list![Foreign<TargetParent, Source, Cascade>]"},
             *CASES]
    for case in cases:
        (bins / f"{case['name']}.rs").write_text(fixture(case["name"], case))
    dependencies = {
        "cdk-rsx-ashroot": ASHROOT,
        "cdk-rsx-store": SDK / "crates/cdk-rsx-store",
        "cdk-rsx-engine-nyxus": SDK / "crates/cdk-rsx-engine-nyxus",
        "cdk-rsx-memory-abi": SDK / "crates/cdk-rsx-memory-abi",
    }
    manifest = ['[package]', 'name = "ashroot-authoring-client"', 'version = "0.0.0"',
                'edition = "2024"', 'autobins = false', '', '[workspace]',
                'resolver = "3"', '', '[dependencies]']
    manifest.extend(f'{name} = {{ path = {json.dumps(str(path))}, default-features = false }}'
                    for name, path in dependencies.items())
    for case in cases:
        manifest.extend(['', '[[bin]]', f'name = "{case["name"]}"',
                         f'path = "src/bin/{case["name"]}.rs"'])
    manifest.extend(['', '[profile.dev]', 'debug = 0', 'incremental = false', ''])
    (workspace / "Cargo.toml").write_text("\n".join(manifest))
    shutil.copyfile(SDK / "Cargo.lock", workspace / "Cargo.lock")
    receipt = {
        "format": "ashroot-authoring-check-v1", "harness": identity(HARNESS),
        "sdk": identity(SDK), "compiler": env["RUSTC"],
        "toolchain": env["ICRUSTMEM_TOOLCHAIN"], "target_dir": str(target),
        "scope": "native positive and negative client compilation; no IC qualification",
        "cases": [],
    }
    receipt["source_inputs"] = source_inventory()

    def save() -> None:
        (output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")

    def command(name: str, argv: list[str]) -> subprocess.CompletedProcess:
        print(f"{name}: running", flush=True)
        started = time.monotonic()
        try:
            result = subprocess.run(argv, cwd=workspace, env=env, capture_output=True,
                                    text=True, timeout=args.timeout)
        except subprocess.TimeoutExpired as error:
            (output / f"{name}.stdout.log").write_text((error.stdout or b"").decode() if isinstance(error.stdout, bytes) else error.stdout or "")
            (output / f"{name}.stderr.log").write_text((error.stderr or b"").decode() if isinstance(error.stderr, bytes) else error.stderr or "")
            raise RuntimeError(f"{name} exceeded {args.timeout}s; logs preserved") from error
        (output / f"{name}.stdout.log").write_text(result.stdout)
        (output / f"{name}.stderr.log").write_text(result.stderr)
        (output / f"{name}.command.json").write_text(json.dumps({
            "argv": argv, "cwd": str(workspace), "returncode": result.returncode,
            "elapsed_seconds": time.monotonic() - started,
        }, indent=2) + "\n")
        return result

    save()
    try:
        # Reconcile only this generated client's lock using the copied pinned
        # graph; every subsequent compiler invocation is locked and offline.
        resolved = command("metadata", ["cargo", "metadata", "--offline", "--format-version=1"])
        if resolved.returncode:
            raise RuntimeError("valid client dependency resolution failed; negatives were not tested")
        receipt["lock_sha256"] = hashlib.sha256((workspace / "Cargo.lock").read_bytes()).hexdigest()
        for case in cases:
            name = case["name"]
            result = command(name, ["cargo", "build", "--locked", "--offline", "--bin", name,
                                    "--message-format=json"])
            errors = cargo_errors(result.stdout)
            entry = {"name": name, "returncode": result.returncode,
                     "source_sha256": hashlib.sha256((bins / f"{name}.rs").read_bytes()).hexdigest()}
            if case.get("positive"):
                if result.returncode or errors:
                    raise RuntimeError(f"{name} did not compile; no later negative result is accepted")
                metadata = json.loads(resolved.stdout)
                binary_root = Path(metadata["target_directory"])
                build_target = env.get("CARGO_BUILD_TARGET")
                if build_target:
                    binary_root /= build_target
                run = command(f"{name}_run", [str(binary_root / "debug" / name)])
                if run.returncode:
                    raise RuntimeError(f"{name} did not run successfully")
                entry["passed"] = True
            else:
                def intended(error: dict) -> bool:
                    code = (error.get("code") or {}).get("code")
                    return (not case.get("codes") or code in case["codes"]) and bool(
                        re.search(case["pattern"], diagnostic_text(error), re.DOTALL))
                entry["expected_codes"] = case.get("codes", [])
                entry["expected_pattern"] = case["pattern"]
                entry["diagnostics"] = [{"code": (error.get("code") or {}).get("code"),
                                          "message": diagnostic_text(error)} for error in errors]
                entry["passed"] = result.returncode != 0 and bool(errors) and all(map(intended, errors))
                receipt["cases"].append(entry)
                save()
                if not entry["passed"]:
                    raise RuntimeError(f"{name} did not fail exclusively for its intended diagnostic")
                print(f"{name}: intended rejection", flush=True)
                continue
            receipt["cases"].append(entry)
            save()
            print(f"{name}: passed", flush=True)
        receipt["source_inputs_after"] = source_inventory()
        if receipt["source_inputs_after"] != receipt["source_inputs"]:
            raise RuntimeError("Ashroot source changed during the check; rerun against one frozen source")
        receipt["passed"] = True
        save()
        print(f"all {len(cases)} authoring cases passed; receipt: {output / 'result.json'}", flush=True)
        return 0
    except (RuntimeError, OSError, json.JSONDecodeError) as error:
        receipt["passed"] = False
        receipt["failure"] = str(error)
        save()
        print(f"authoring check failed: {error}; evidence: {output}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
