#!/usr/bin/env python3
"""Assemble a disposable, exact-baseline native qualification workspace.

No canonical files or targets are changed. Run Cargo only after the central
measurement owner grants a build window. Final integration uses narrow patches
against the accepted Store, never copies this baseline Store over the live tree.
"""
from pathlib import Path
import hashlib
import json
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[3]
BASE = "d8635bf"
DEST = HERE / "native"
CRATES = ["cdk-rsx-store", "cdk-rsx-store-derive", "cdk-rsx-collections"]

def sha(data):
    return hashlib.sha256(data).hexdigest()

def git(*args):
    return subprocess.check_output(["git", *args], cwd=REPO)

paths = git("ls-tree", "-r", "--name-only", BASE, *[
    f"ver1/crates/{crate}" for crate in CRATES
], "ver1/tests", "ver1/rust-toolchain.toml", "ver1/Cargo.lock").decode().splitlines()
if DEST.exists():
    shutil.rmtree(DEST)
DEST.mkdir()
manifest = {"base": git("rev-parse", BASE).decode().strip(), "inputs": {}}
for path in paths:
    data = git("show", f"{BASE}:{path}")
    target = DEST / Path(path).relative_to("ver1")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    manifest["inputs"][path] = sha(data)

workspace = """[workspace]
members = ["crates/cdk-rsx-store", "crates/cdk-rsx-store-derive", "crates/cdk-rsx-collections"]
resolver = "3"
[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.99"
license = "Apache-2.0"
"""
(DEST / "Cargo.toml").write_text(workspace)
for path in (HERE / "overlay").rglob("*"):
    if not path.is_file():
        continue
    relative = path.relative_to(HERE / "overlay")
    target = DEST / relative.relative_to("ver1")
    target.parent.mkdir(parents=True, exist_ok=True)
    data = path.read_bytes()
    target.write_bytes(data)
    manifest["inputs"][str(relative)] = sha(data)

for owner in ["hash", "radix", "bloom"]:
    root = HERE.parent / owner
    for folder in ["src", "tests"]:
        for path in (root / folder).rglob("*"):
            if not path.is_file():
                continue
            relative = path.relative_to(root)
            target = DEST / "crates/cdk-rsx-collections" / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            data = path.read_bytes()
            target.write_bytes(data)
            manifest["inputs"][f"ver1/crates/cdk-rsx-collections/{relative}"] = sha(data)

manifest["workspace_sha256"] = sha(workspace.encode())
(HERE / "native-inputs.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
print(f"Assembled {len(manifest['inputs'])} source inputs at {DEST}")
