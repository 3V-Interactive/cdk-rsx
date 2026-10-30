#!/usr/bin/env python3
"""Require unchanged strict qualification guards; ignore only capture timestamp."""
import argparse
import json
from pathlib import Path


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("guards", type=Path, nargs="+")
args = parser.parse_args()
assert len(args.guards) >= 2
first = None
for path in args.guards:
    guard = json.loads(path.read_text())
    assert guard["qualification_guard"] is True, path
    assert guard["generated_host_runtime_present"] is True, path
    del guard["recorded_at"]
    if first is None:
        first = guard
    else:
        assert guard == first, f"qualification inputs changed: {path}"
print(json.dumps({"unchanged": True, "guards": list(map(str, args.guards)),
                  "source_sha256": first["source_sha256"],
                  "inventory_sha256": first["inventory_sha256"]}))
