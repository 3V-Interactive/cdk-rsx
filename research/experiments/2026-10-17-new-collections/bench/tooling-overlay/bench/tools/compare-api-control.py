#!/usr/bin/env python3
"""Compare actual concurrent Map control measurements with the serial seed."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from json_io import load_json


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("journal", type=Path)
    parser.add_argument("control", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    baseline = load_json(args.baseline)
    control = load_json(args.control)
    assert control["status"] == "complete"
    assert control["kinds"] == ["map"] and control["sizes"] == [100]
    assert set(control["placements"]) == {"retained", "stable"}
    assert control["trials"] == 1
    for field in ("provenance", "metric", "memory_metric", "fixture", "workload"):
        assert control[field] == baseline[field], f"different {field}"
    subprocess.run([sys.executable, str(Path(__file__).with_name("report-api.py")),
                    str(args.control), "--check-only"], check=True)
    expected = {}
    for line in args.journal.read_text().splitlines():
        sample = json.loads(line)
        if sample["kind"] == "map" and sample["size"] == 100 and sample["trial"] == 1:
            key = (sample["placement"], sample["operation"])
            assert key not in expected, f"duplicate seed {key}"
            expected[key] = sample
    seen = set()
    for sample in control["samples"]:
        key = (sample["placement"], sample["operation"])
        assert key not in seen, f"duplicate control {key}"
        seen.add(key)
        assert sample == expected[key], f"parallel control changed measured fields: {key}"
    assert seen == set(expected) and len(seen) == 184
    result = {"status": "pass", "baseline_sha256": sha(args.baseline),
              "baseline_journal_sha256": sha(args.journal), "control_sha256": sha(args.control),
              "control_path": str(args.control.resolve()), "compared_samples": len(seen),
              "comparison": "Every sample field, including all steps, requests, outputs, counters and memory snapshots, matches exactly.",
              "comparison_tool_sha256": sha(Path(__file__))}
    with args.output.open("x") as stream:
        json.dump(result, stream, indent=2)
        stream.write("\n")
    print(f"PASS: {len(seen)} actual parallel control samples match the serial seed exactly")


if __name__ == "__main__":
    main()
