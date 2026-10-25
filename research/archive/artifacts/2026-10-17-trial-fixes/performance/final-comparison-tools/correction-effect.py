#!/usr/bin/env python3
"""Derive the allocator correction effect from two strict complete comparisons.

Both comparison tables must use the exact same fresh 976a31e control. This is
read-only arithmetic over qualified measurements, not another benchmark run.
"""
import csv
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[4]
OUT = ROOT / "research/artifacts/2026-10-17-trial-fixes/performance"
sys.path.insert(0, str(ROOT / "research/experiments/2026-10-17-round8/reporting"))
from matched import csv_bytes

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def load(name):
    directory = OUT / name
    summary = json.loads((directory / "summary.json").read_text())
    table = directory / "instructions.csv"
    assert sha(table) == summary["tables"]["instructions.csv"]["sha256"]
    assert summary["cases"] == 2940 and summary["samples"] == 8820
    rows = list(csv.DictReader(table.open()))
    return summary, {tuple(row[field] for field in ("kind", "placement", "size", "operation")): row for row in rows}

first, old = load("comparison")
final, new = load("comparison-fixed")
assert first["baseline"] == final["baseline"]
assert first["runtime_controls"] == final["runtime_controls"]
assert first["canonical_wasm_target"] == final["canonical_wasm_target"]
assert old.keys() == new.keys()
rows = []
for key in sorted(old):
    before, after = old[key], new[key]
    row = dict(zip(("kind", "placement", "size", "operation"), key))
    for metric in ("instructions", "loop_instructions"):
        assert before["old_" + metric] == after["old_" + metric]
        a, b = int(before["new_" + metric]), int(after["new_" + metric])
        row.update({"first_" + metric: a, "final_" + metric: b,
                    "delta_" + metric: b - a, "percent_" + metric: (b - a) * 100 / a if a else None})
    rows.append(row)
destination = OUT / "correction-effect"
assert not destination.exists()
destination.mkdir()
encoded = csv_bytes(rows, list(rows[0]))
(destination / "instructions.csv").write_bytes(encoded)
summary = {"scope": "Final format10 minus rejected first candidate, derived from two complete strict comparisons sharing identical baseline/control measurements",
    "cases": len(rows), "first_comparison_sha256": sha(OUT / "comparison/summary.json"),
    "final_comparison_sha256": sha(OUT / "comparison-fixed/summary.json"),
    "table_sha256": hashlib.sha256(encoded).hexdigest(),
    "counts": {metric: {"improved": sum(row["delta_" + metric] < 0 for row in rows),
        "unchanged": sum(row["delta_" + metric] == 0 for row in rows),
        "increased": sum(row["delta_" + metric] > 0 for row in rows)}
        for metric in ("instructions", "loop_instructions")}}
(destination / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary))
