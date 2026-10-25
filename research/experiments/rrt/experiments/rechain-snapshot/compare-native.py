#!/usr/bin/env python3
"""Alternate already-built native probe binaries; never build or alter source."""
import argparse
import hashlib
import json
from pathlib import Path
import statistics
import subprocess
import time

parser = argparse.ArgumentParser()
parser.add_argument("results", type=Path)
parser.add_argument("--blocks", type=int, default=10)
args = parser.parse_args()
out = args.results.resolve()
binaries = {}
for arm in ("control", "candidate"):
    receipt = json.loads((out / f"{arm}-build.json").read_text())
    binary = Path(receipt["saved_binary"])
    assert hashlib.sha256(binary.read_bytes()).hexdigest() == receipt["sha256"]
    binaries[arm] = binary

def run(arm, label):
    started = time.monotonic()
    result = subprocess.run(
        [str(binaries[arm]), "--ignored", "--exact", "matched_snapshot_probe", "--nocapture"],
        capture_output=True, text=True, check=True,
    )
    (out / f"{label}-{arm}.log").write_text(result.stdout + result.stderr)
    rows = [json.loads(line.removeprefix("SNAPSHOT_PROBE ")) for line in result.stdout.splitlines() if line.startswith("SNAPSHOT_PROBE ")]
    assert len(rows) == 8 and len({row["case"] for row in rows}) == 8
    return {"arm": arm, "label": label, "seconds": time.monotonic() - started, "rows": rows}

warmups = [run(arm, "warmup") for arm in binaries]
samples = []
for block in range(args.blocks):
    for index, arm in enumerate(("control", "candidate", "candidate", "control")):
        samples.append(run(arm, f"{block:02}-{index}"))

reference = {row["case"]: {key: value for key, value in row.items() if key != "nanos"} for row in samples[0]["rows"]}
for sample in warmups + samples:
    for row in sample["rows"]:
        assert {key: value for key, value in row.items() if key != "nanos"} == reference[row["case"]]

comparison = []
for case, facts in reference.items():
    arms = {}
    for arm in binaries:
        values = [row["nanos"] for sample in samples if sample["arm"] == arm for row in sample["rows"] if row["case"] == case]
        arms[arm] = {"samples": len(values), "median_ns": statistics.median(values), "min_ns": min(values), "max_ns": max(values)}
    comparison.append({"case": case, **facts, **arms, "median_change_percent": (arms["candidate"]["median_ns"] / arms["control"]["median_ns"] - 1) * 100})

raw = {"warmups": warmups, "samples": samples, "order": "ABBA", "blocks": args.blocks}
(out / "samples.json").write_text(json.dumps(raw, indent=2) + "\n")
report = {"all_exact": True, "timing_boundary": "native complete sequence of fresh actor scopes, including next_expiry; setup and canonical validation outside", "comparison": comparison}
(out / "comparison.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report, indent=2))
