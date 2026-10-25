#!/usr/bin/env python3
"""Check runtime source namespaces and the SDK Store/Collections boundary."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
removed_collection_path = "cdk_rsx_" + "store::collections"
for runtime in ("rrt", "rrts", "hrrt"):
    for owner in ("crates", "bench/fourcans", "examples", "tests"):
        for path in (ROOT / runtime / owner).rglob("*"):
            if any(part in ("target", "tmp", "node_modules", "__pycache__") for part in path.parts):
                continue
            if path.suffix in (".rs", ".py", ".sh") or path.name == "Cargo.toml":
                source = path.read_text()
                if path.suffix == ".rs" or path.name == "Cargo.toml":
                    assert "srrt" not in source, (path, "obsolete runtime namespace")
                assert removed_collection_path not in source, (path, "Store must not reexport collections")
print("PASS: runtime namespaces and SDK Store/Collections boundary")
