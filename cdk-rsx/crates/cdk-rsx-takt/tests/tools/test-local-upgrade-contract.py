#!/usr/bin/env python3
"""Compile used definitions: ordinary default, qualified pair, invalid source-only."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

CRATE = Path(__file__).resolve().parents[2]
SDK = CRATE.parents[1]
ROOT = SDK.parent
parser = argparse.ArgumentParser()
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
output = args.output.resolve()
assert output.is_relative_to(ROOT / "tests/tmp"), "Use an output inside newstack/tests/tmp"
output.mkdir(parents=True, exist_ok=False)
project = output / "probe"
(project / "src").mkdir(parents=True)
(project / "Cargo.toml").write_text(f'''[workspace]
[package]
name = "local-upgrade-contract-compile-probe"
version = "0.0.0"
edition = "2024"
[features]
qualified = []
source-only = []
[dependencies]
cdk-rsx-takt = {{ path = "{ROOT / 'cdk-rsx/crates/cdk-rsx-takt'}" }}
cdk-rsx-store = {{ path = "{SDK / 'crates/cdk-rsx-store'}" }}
''')
(project / "src/lib.rs").write_text('''use cdk_rsx_takt::{Context, Definition, Engine, Step};
struct Flow;
impl Definition for Flow {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "compile.local-upgrade";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    const SIGNATURE: Option<[u8;32]> = if cfg!(feature="qualified") {Some([1;32])} else {None};
    const LOCAL_UPGRADE_SOURCE: Option<[u8;32]> =
        if cfg!(feature="qualified") || cfg!(feature="source-only") {Some([2;32])} else {None};
    fn step(&self, _:u32, input:&u64, _: &Context) -> Step<u64,u32> {Step::Succeed(*input)}
}
// Exporting the nongeneric function forces code generation and evaluation of
// Engine's inline const, unlike checking an unused generic declaration.
#[unsafe(no_mangle)]
pub fn instantiate(engine:&Engine<u64,u32>, scope:&cdk_rsx_store::Scope<'_>) {
    let _ = engine.view(scope).send(&Flow,7,0,0);
}
''')
manifest = project / "Cargo.toml"
shutil.copyfile(SDK / "Cargo.lock", project / "Cargo.lock")
subprocess.run(["cargo", "metadata", "--manifest-path", str(manifest), "--offline", "--format-version=1"],
               check=True, stdout=subprocess.DEVNULL)
checks = []
for name, features, valid in [("default-none", [], True), ("qualified", ["--features", "qualified"], True),
                               ("source-only", ["--features", "source-only"], False)]:
    command = ["cargo", "build", "--manifest-path", str(manifest), "--lib", "--offline", "--locked", *features]
    result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    log = output / (name + ".log")
    log.write_text(result.stdout)
    if valid:
        assert result.returncode == 0, result.stdout
    else:
        assert result.returncode != 0 and "error[E0080]" in result.stdout, result.stdout
        assert "local-work KEEP source contract requires a graph signature" in result.stdout
    checks.append({"name": name, "expected_build_success": valid, "exit_code": result.returncode,
                   "command": command, "log_sha256": hashlib.sha256(log.read_bytes()).hexdigest()})
files = ["cdk-rsx/Cargo.lock", "cdk-rsx/crates/cdk-rsx-takt/src/types.rs", "cdk-rsx/crates/cdk-rsx-takt/src/engine.rs",
         str(Path(__file__).resolve().relative_to(ROOT))]
receipt = {"status": "PASS", "checks": checks, "compiler": os.environ.get("RUSTC"),
           "source": {p: hashlib.sha256((ROOT / p).read_bytes()).hexdigest() for p in files}}
(output / "result.json").write_text(json.dumps(receipt, indent=2) + "\n")
print(json.dumps(receipt))
