#!/usr/bin/env python3
"""Reconcile frozen native accesses and IC memory snapshots; no builds."""
import csv
import hashlib
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ARTIFACTS = ROOT / "research/artifacts/2026-10-17-performance-candidates/allocator-handoff"
BENCH = ROOT / "bench/results/2026-10-17-allocator-handoff"
INPUTS = {}


def load(path):
    data = path.read_bytes()
    INPUTS[str(path.relative_to(ROOT))] = hashlib.sha256(data).hexdigest()
    return data.decode()


def native(path):
    text = load(path)
    assert "test result: ok. 2 passed" in text
    pattern = re.compile(
        r"group_alloc placement=(\w+) phase=(\w+) len=(\d+) "
        r"retained=Counts \{([^}]+)\} stable=Counts \{([^}]+)\}"
    )
    result = {}
    for placement, phase, length, retained, stable in pattern.findall(text):
        counters = lambda fields: {k: int(v) for k, v in re.findall(r"(\w+): (\d+)", fields)}
        backings = {"retained": counters(retained), "stable": counters(stable)}
        result[placement, phase] = {
            "length": int(length),
            "backings": backings,
            "total": {k: sum(b[k] for b in backings.values()) for k in backings["retained"]},
        }
    assert len(result) == 6
    return result


old_native = native(ARTIFACTS / "baseline-group-allocation.log")
new_native = native(ARTIFACTS / "store-focused.log")
expected = {
    "fresh_refill": (-10, -81, -3, -80),
    "existing_fragment": (-1, -8, 0, 0),
    "larger_refill": (-8, -65, -3, -80),
}
native_rows = []
for (placement, phase), before in old_native.items():
    after = new_native[placement, phase]
    assert before["length"] == after["length"]
    delta = {k: after["total"][k] - v for k, v in before["total"].items()}
    assert tuple(delta[k] for k in ("reads", "read_bytes", "writes", "write_bytes")) == expected[phase]
    assert all(delta[k] == 0 for k in ("lends", "lend_bytes", "grows", "grown_bytes"))
    native_rows.append({"placement": placement, "phase": phase, "before": before, "after": after, "delta": delta})

key = lambda sample: tuple(sample[k] for k in ("kind", "placement", "size", "operation"))
baseline = {}
for sample in json.loads(load(ROOT / "bench/results/2026-10-16-234007/merged/api.json"))["samples"]:
    baseline.setdefault(key(sample), []).append(sample)

cases = steps = 0
for path in sorted((BENCH / "workers").glob("*/api.json")):
    for sample in json.loads(load(path))["samples"]:
        references = baseline[key(sample)]
        assert len(references) == 3
        for reference in references:
            for field in ("memory_before", "memory_after"):
                assert sample[field] == reference[field], (key(sample), field)
            assert len(sample["steps"]) == len(reference["steps"])
            for actual, expected_step in zip(sample["steps"], reference["steps"]):
                for field in ("memory_before", "memory_after"):
                    assert actual[field] == expected_step[field], (key(sample), "step", field)
        cases += 1
        steps += len(sample["steps"])
assert cases == 548

rows = list(csv.DictReader(load(BENCH / "comparison/instructions.csv").splitlines()))
assert len(rows) == cases
screen = {
    "candidate_trials": 1,
    "reference_trials": 3,
    "cases": cases,
    "improved": sum(int(row["delta_instructions"]) < 0 for row in rows),
    "unchanged": sum(int(row["delta_instructions"]) == 0 for row in rows),
    "regressed": sum(int(row["delta_instructions"]) > 0 for row in rows),
    "best_percent_change": min(float(row["percent_instructions"]) for row in rows),
    "worst_percent_change": max(float(row["percent_instructions"]) for row in rows),
}
report = {
    "status": "pass",
    "native": native_rows,
    "ic_memory": {
        "cases": cases,
        "recorded_steps": steps,
        "fields": ["memory_before", "memory_after"],
        "reference_trials_checked_per_case": 3,
        "mismatches": 0,
        "note": "Exact recorded IC snapshots; native tests assert invariants but do not print final StoreStats.",
    },
    "ic_screen": screen,
    "inputs_sha256": INPUTS,
}
(HERE / "native-comparison.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps({"native_rows": len(native_rows), "ic_memory": report["ic_memory"], "ic_screen": screen}, indent=2))
