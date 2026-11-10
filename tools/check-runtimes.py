#!/usr/bin/env python3
"""Check orchestration source boundaries after extraction into the SDK."""
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
tracked = subprocess.check_output(["git", "ls-files", "--cached"], cwd=ROOT, text=True).splitlines()
for name in tracked:
    assert name.split("/", 1)[0] not in ("rrt", "rrts", "hrrt"), (name, "retired runtime tree")
    path = ROOT / name
    if not path.is_file():
        continue
    if path.suffix != ".rs" and path.name != "Cargo.toml":
        continue
    if not name.startswith(("cdk-rsx/ver1/crates/", "tests/canisters/rrt-", "benches/rrt/")):
        continue
    source = path.read_text()
    assert "cdk_rsx_" + "store::collections" not in source, (name, "Store must not reexport collections")
    assert "srrt" not in source, (name, "obsolete namespace")
    if name.startswith("cdk-rsx/ver1/crates/") and path.name == "Cargo.toml":
        assert "benches/rrt" not in source, (name, "SDK must not depend on the benchmark")
print("PASS: canonical orchestration layout and SDK Store/Collections boundary")
