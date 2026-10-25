#!/usr/bin/env python3
"""Verify frozen builds and prove only the approved collection import changed."""
import hashlib
import json
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
baseline = here.parent / "baseline/mutation-gates"
split = here / "inputs/split"
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def verify_build(at):
    manifest = json.loads((at / "sha256.json").read_text())
    for name, expected in manifest.items():
        assert digest(at / name) == expected, (at, name)
    return manifest

inputs = []
for label, at in [("before", baseline), ("after", split)]:
    hashes = verify_build(at)
    for placement in ["retained", "stable"]:
        wasm = at / f"{placement}.wasm"
        inputs.append({"label": f"{label}-{placement}", "wasm": str(wasm),
            "sha256": hashes[wasm.name], "build_manifest_sha256": digest(at / "sha256.json"),
            "source_manifest_sha256": hashes["source-before.json"]})
old = json.loads((baseline / "prepared.json").read_text())["fixture"]
new = json.loads((split / "prepared.json").read_text())["fixture"]
assert old.keys() == new.keys(), "fixture file inventory changed"
allowed = {"canister/Cargo.toml", "canister/src/workload/memory/v1.rs"}
changes = []
for name, expected in old.items():
    raw = (here / "fixture" / name).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == new[name], (name, "fixture changed after build")
    normalized = raw
    if name == "canister/Cargo.toml":
        normalized = normalized.replace(b'cdk-rsx-collections = { path = "@SOURCE@/ver1/crates/cdk-rsx-collections" }\n', b'')
    elif name == "canister/src/workload/memory/v1.rs":
        normalized = normalized.replace(b"cdk_rsx_collections::", b"cdk_rsx_store::collections::")
    assert hashlib.sha256(normalized).hexdigest() == expected, (name, "unapproved workload change")
    if new[name] != expected:
        assert name in allowed
        changes.append({"file": name, "before_sha256": expected, "after_sha256": new[name]})
assert {x["file"] for x in changes} == allowed
origin = json.loads((here / "runner-origin.json").read_text())
assert digest(here / "runner.bin") == origin["sha256"] == digest(baseline / "runner")
assert digest(here / "fixture/runner/src/main.rs") == origin["source_sha256"]
proof = {"status": "pass", "allowed_import_dependency_changes": changes,
    "all_other_fixture_files_byte_identical": True, "runner_unchanged": True,
    "baseline_source": "Accepted bounded-affinity artifacts, source matched to commit dac7bd2 by ../baseline/reuse-proof.json"}
if sys.argv[1] == "prepare":
    assert not (here / "run-inputs.json").exists()
    (here / "run-inputs.json").write_text(json.dumps(inputs, indent=2) + "\n")
    (here / "matched-app-source.json").write_text(json.dumps(proof, indent=2) + "\n")
else:
    assert sys.argv[1] == "verify"
    assert inputs == json.loads((here / "run-inputs.json").read_text())
    assert proof == json.loads((here / "matched-app-source.json").read_text())
print("Build, app, protocol, and runner input checks passed")
