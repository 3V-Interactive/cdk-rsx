#!/usr/bin/env python3
import hashlib
import json
import sys
import tomllib
from pathlib import Path
here = Path(__file__).resolve().parent
lock = Path(sys.argv[1])
expected = json.loads((here / "baseline-registry-lock.json").read_text())
actual = [{k:x[k] for k in ["name", "version", "source", "checksum"] if k in x}
    for x in tomllib.loads(lock.read_text())["package"] if "source" in x]
assert actual == expected["packages"], "Registry dependency versions/checksums changed from baseline"
Path(sys.argv[2]).write_text(json.dumps({"status":"pass", "external_packages":len(actual),
    "lock_sha256": hashlib.sha256(lock.read_bytes()).hexdigest(),
    "baseline_lock_sha256": expected["source_sha256"]}, indent=2) + "\n")
print(f"PASS: {len(actual)} registry dependencies exactly match baseline")
