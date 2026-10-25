#!/usr/bin/env python3
"""Publish readable tables from an already strict-qualified complete comparison."""
import argparse
import csv
import hashlib
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--comparison", type=Path, required=True)
parser.add_argument("--report", type=Path, required=True)
args = parser.parse_args()
directory = args.comparison.resolve()
summary = json.loads((directory / "summary.json").read_text())
assert summary["cases"] == 2940 and summary["samples"] == 8820
rows = list(csv.DictReader((directory / "instructions.csv").open()))
steps = list(csv.DictReader((directory / "steps.csv").open()))
link = str(directory.relative_to(ROOT))
lines = ["# Matched full API performance after the application-trial fixes", "",
    "Fresh exact 976a31e baseline versus the final format-10 SDK: 13 families,",
    "100/10,000/100,000, retained/stable, three trials. All 2,940 cases and",
    "8,820 samples passed the strict source, artifact, runner, counter and logical",
    "oracle gates. This is a measured comparison; positive residuals remain below.", "",
    f"Comparison summary SHA-256: `{hashlib.sha256((directory / 'summary.json').read_bytes()).hexdigest()}`.", "",
    "Body includes the whole measured endpoint interval; inner is its collection",
    "interval. Their difference is composite scope/endpoint work, not exclusive",
    "SDK entry cost. Totals include every measured message and exclude preparation",
    "and finalization calls. Memory is committed message-boundary state, not a",
    "transient peak or traffic metric.", "",
    "| Family | Body improved / equal / increased | Inner improved / equal / increased | Largest positive body % |",
    "| --- | ---: | ---: | ---: |"]
for kind in sorted({row["kind"] for row in rows}):
    selected = [row for row in rows if row["kind"] == kind]
    counts = []
    for metric in ("instructions", "loop_instructions"):
        c = Counter((float(row["delta_" + metric]) > 0) - (float(row["delta_" + metric]) < 0) for row in selected)
        counts.append(f"{c[-1]} / {c[0]} / {c[1]}")
    largest = max(0, *(float(row["percent_instructions"] or 0) for row in selected))
    lines.append(f"| {kind} | {counts[0]} | {counts[1]} | {largest:.6f}% |")
lines += ["", "## Every positive inner residual", "",
    "Rows with unchanged inner intervals are fully retained in the linked CSVs.", "",
    "| Family / placement / size / operation | Body old → new | Δ body (%) | Inner old → new | Δ inner (%) |",
    "| --- | ---: | ---: | ---: | ---: |"]
for row in rows:
    if float(row["delta_loop_instructions"]) <= 0:
        continue
    identity = " / ".join(row[k] for k in ("kind", "placement", "size", "operation"))
    lines.append(f"| {identity} | {int(row['old_instructions']):,} → {int(row['new_instructions']):,} | +{int(row['delta_instructions']):,} ({float(row['percent_instructions']):.6f}%) | {int(row['old_loop_instructions']):,} → {int(row['new_loop_instructions']):,} | +{int(row['delta_loop_instructions']):,} ({float(row['percent_loop_instructions']):.6f}%) |")
lines += ["", "## Complete evidence", "",
    f"- [Strict comparison summary]({link}/summary.json)",
    f"- [Every operation interval]({link}/instructions.csv)",
    f"- [Every positive body or inner row]({link}/regressions.csv)",
    f"- [All {len(steps):,} distinct measured message positions]({link}/steps.csv)",
    f"- [All committed operation-memory comparisons]({link}/operation-memory.csv)",
    f"- [Every changed operation-memory metric]({link}/memory-changes.csv)",
    f"- [Every changed per-message before/after boundary]({link}/step-memory-changes.csv)",
    f"- [Population memory]({link}/population-memory.csv)",
    f"- [Exact repetition checks]({link}/repetition.csv)",
    f"- [Prepared Wasm sizes and hashes]({link}/artifacts.csv)",
    "- [Mechanism, controls and qualification narrative](research/2026-10-17-trial-fixes-performance.md)", ""]
report = args.report.resolve()
assert report.is_relative_to(ROOT) and not report.exists()
report.write_text("\n".join(lines))
print(report.relative_to(ROOT))
