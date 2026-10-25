#!/usr/bin/env python3
"""Build consuming authority/mapper contracts against this exact SDK checkout."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SDK = ROOT / "ver1"
IMPORTS = '''
use cdk_rsx_store::{Result, ResourceId, module::consuming::{Context, Exclusive}};
use cdk_rsx_collections::{map::{Map, consuming::MapConsumption}, Cell};
'''
VALID = '''
fn convert(cx: &mut Context<'_>, source: Map<u64,u64>) -> Result<Map<u64,u128>> {
    let n = source.len(cx.read())?;
    cx.consume(MapConsumption::new(source, move |value| Ok(u128::from(value) + u128::from(n))))
}
fn main() { std::hint::black_box(convert); }
'''
CASES = {
    "valid-owned-snapshot": (VALID, None),
    "cannot-forge-authority": (
        'fn main(){let _=Exclusive{source:Map::<u64,u64>::from_id(ResourceId::default())};}',
        "private"),
    "cannot-capture-source-reader": ('''
fn convert(cx: &mut Context<'_>, source: Map<u64,u64>) -> Result<Map<u64,u128>> {
    let read = cx.read();
    cx.consume(MapConsumption::new(source, move |value| {
        Ok(u128::from(value) + u128::from(source.len(read)?))
    }))
}
fn main(){std::hint::black_box(convert);}
''', "'static"),
    "declaration-has-no-writer": ('''
fn needs_write(_: &mut impl cdk_rsx_store::StoreWrite) {}
fn invalid(cx: &mut Context<'_>){needs_write(cx);}
fn main(){std::hint::black_box(invalid);}
''', "StoreWrite"),
    "reference-key": ('''
fn main(){let _=MapConsumption::<ResourceId,u64,u64,_>::new(
Map::from_id(ResourceId::default()),|value|Ok(value));}
''', "consuming Map keys must be reference-free"),
    "reference-value": ('''
fn main(){let _=MapConsumption::<u64,Cell<u64>,u64,_>::new(
Map::from_id(ResourceId::default()),|_:Cell<u64>|Ok(1u64));}
''', "consuming Map values must be reference-free"),
    "reference-target": ('''
fn main(){let _=MapConsumption::<u64,u64,Cell<u64>,_>::new(
Map::from_id(ResourceId::default()),|_:u64|Ok(Cell::<u64>::from_resource(ResourceId::default())));}
''', "consuming Map targets must be reference-free"),
}


def main():
    output = Path(sys.argv[1]).resolve()
    output.mkdir(parents=True, exist_ok=False)
    environment = os.environ.copy()
    environment.pop("RUSTFLAGS", None)
    environment.pop("CARGO_ENCODED_RUSTFLAGS", None)
    compiler = subprocess.check_output([environment["RUSTC"], "-Vv"], env=environment, text=True)
    host = next(line.removeprefix("host: ") for line in compiler.splitlines() if line.startswith("host: "))
    (output / "toolchain.txt").write_text(compiler)
    rows = []
    with tempfile.TemporaryDirectory(prefix="consuming-contracts-", dir=SDK / "tmp") as name:
        fixture = Path(name)
        (fixture / "src").mkdir()
        source = fixture / "src/main.rs"
        source.write_text("fn main(){}\n")
        manifest = fixture / "Cargo.toml"
        manifest.write_text('[package]\nname="consuming-contract-fixture"\nversion="0.0.0"\nedition="2024"\n'
                            '[workspace]\n[dependencies]\n' + ''.join(
            f'{package}={{path="{SDK / "crates" / package}"}}\n'
            for package in ("cdk-rsx-store", "cdk-rsx-collections")))
        subprocess.run(["cargo", "generate-lockfile", "--offline", "--manifest-path", str(manifest)],
                       check=True, env=environment)
        for label, (program, expected) in CASES.items():
            source.write_text(IMPORTS + program)
            (output / f"{label}.rs").write_text(IMPORTS + program)
            result = subprocess.run(["cargo", "build", "--offline", "--locked", "--quiet", "--target", host,
                                     "--manifest-path", str(manifest)], env=environment, text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            for suffix, raw in [("stdout", result.stdout), ("stderr", result.stderr)]:
                (output / f"{label}.{suffix}").write_text(raw.rstrip("\n") + ("\n" if raw else ""))
            assert (result.returncode == 0) == (expected is None), (label, result.stderr)
            if expected is not None:
                assert expected in result.stderr, (label, result.stderr)
            rows.append({"case": label, "exit_code": result.returncode, "expected": expected, "status": "passed"})
            print(f"PASS: {label}", flush=True)
    (output / "summary.json").write_text(json.dumps({"status": "complete", "host": host, "cases": rows,
        "probe_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}, indent=2) + "\n")


if __name__ == "__main__":
    main()
