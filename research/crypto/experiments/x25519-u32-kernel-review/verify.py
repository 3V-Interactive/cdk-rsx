#!/usr/bin/env python3
"""Verify the compact receipt and local README navigation without mutation."""
import hashlib
import json
import re
from pathlib import Path

root = Path(__file__).resolve().parent
receipt = json.loads((root / "FREEZE.json").read_text())
for entry in receipt["files"]:
    path = root / entry["path"]
    assert path.stat().st_size == entry["bytes"], path
    assert hashlib.sha256(path.read_bytes()).hexdigest() == entry["sha256"], path
for target in re.findall(r"\]\(([^)]+)\)", (root / "README.md").read_text()):
    assert (root / target.split("#", 1)[0]).exists(), target
print("PASS:", len(receipt["files"]), "frozen files and README links")
