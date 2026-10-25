#!/usr/bin/env python3
"""Check the explicit final-format10 source handoff before qualification."""
import hashlib
import json
from pathlib import Path
import sys

repository, inventory = map(Path, sys.argv[1:])
record = json.loads(inventory.read_text())
for relative, expected in record["files"].items():
    actual = hashlib.sha256((repository / relative).read_bytes()).hexdigest()
    if actual != expected:
        raise SystemExit(f"frozen input changed: {relative}")
storage = (repository / "ver1/crates/cdk-rsx-store/src/storage.rs").read_text()
assert 'const FORMAT: u64 = 10;' in storage
assert 'b"ICRMEM10"' in storage
print(json.dumps({"source_id": record["sdk_source_id"],
                  "verified_files": len(record["files"]), "format": 10}))
