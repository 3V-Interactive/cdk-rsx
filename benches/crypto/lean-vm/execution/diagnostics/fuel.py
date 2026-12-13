"""Measure standalone wasm32 verification with Wasmtime fuel, outside the IC."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

import wasmtime


def external(lock):
    with lock.open("rb") as f:
        return {
            (p["name"], p["version"], p["source"], p.get("checksum"))
            for p in tomllib.load(f)["package"] if "source" in p
        }


def build(bench, fixtures, probe):
    # Use the selected verifier and its locked packages in a disposable workspace.
    shutil.copyfile(Path(__file__).with_name("probe.rs"), probe / "probe.rs")
    shutil.copyfile(bench / "Cargo.lock", probe / "Cargo.lock")
    (probe / "Cargo.toml").write_text(
        f"""
[workspace]
[package]
name = "opening-probe"
version = "0.1.0"
edition = "2024"
[lib]
path = "probe.rs"
crate-type = ["cdylib"]
[dependencies]
lean-vm-verifier = {{ path = {json.dumps(str(bench / "verifier"))} }}
"""
    )
    target = "wasm32-unknown-unknown"
    env = dict(os.environ, FIXTURES=str(fixtures), CARGO_TARGET_DIR=str(probe / "target"))
    subprocess.run(
        ["cargo", "metadata", "--offline", "--format-version", "1"],
        cwd=probe, env=env, check=True, stdout=subprocess.DEVNULL,
    )
    if external(probe / "Cargo.lock") - external(bench / "Cargo.lock"):
        raise RuntimeError("probe resolved dependencies outside the benchmark lock")
    subprocess.run(
        ["cargo", "build", "--release", "--offline", "--locked", "--target", target],
        cwd=probe, env=env, check=True,
    )
    return (probe / "target" / target / "release" / "opening_probe.wasm").read_bytes()


def measure(wasm):
    print("module", len(wasm), hashlib.sha256(wasm).hexdigest())
    config = wasmtime.Config()
    config.consume_fuel = True
    engine = wasmtime.Engine(config)
    store = wasmtime.Store(engine)
    module = wasmtime.Module(engine, wasm)
    exports = wasmtime.Instance(store, module, []).exports(store)

    def invoke(label, function, *args):
        limit = 20_000_000_000
        store.set_fuel(limit)
        exports[function](store, *args)
        print(label, limit - store.get_fuel(), exports["memory"].data_len(store))

    print("case fuel linear_bytes")
    invoke("prepare", "prepare")
    cases = ["N1", "recursive", "false_value", "short", "wrong_claims", "N100"]
    for scratch, mode in enumerate(["allocating", "scratch"]):
        for case, name in enumerate(cases):
            invoke(f"{mode}/{name}", "verify", case, scratch)
        invoke(f"{mode}/N1_again", "verify", 0, scratch)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bench", type=Path, help="lean-vm workspace to measure")
    parser.add_argument("fixtures", type=Path, help="native fixture output for 1 2 100 --diagnostics")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        measure(build(args.bench.resolve(), args.fixtures.resolve(), Path(tmp)))
