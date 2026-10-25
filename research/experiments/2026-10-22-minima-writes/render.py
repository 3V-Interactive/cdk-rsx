#!/usr/bin/env python3
"""Render the saved, matched write comparison; never starts a benchmark."""
import csv
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
comparison = json.loads((HERE / "writes/comparison.json").read_text())
assert comparison["status"] == "PASS" and len(comparison["rows"]) == 156
rows = comparison["rows"]


def mean(row, metric, side):
    value = row["metrics"][metric][side]
    assert value["samples"] == 32
    return int(value["total"]) / 32


def change(row):
    return row["metrics"]["instructions"]["percent"]


def count(value):
    return f"{value:,.0f}"


def table(selected):
    result = [
        "| Collection / pipeline | Before | After | Change | Heap fees before → after |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for row in selected:
        name = row["family"]
        if row["mode"] == 1 and row["kind"] == 24:
            name += " (star graph)"
        elif row["mode"] == 1 and row["kind"] == 7:
            name += " (from_keys)"
        result.append(
            f"| {name} | {count(mean(row, 'instructions', 'before'))} | "
            f"{count(mean(row, 'instructions', 'after'))} | {change(row):+.2f}% | "
            f"{count(mean(row, 'heapPageFees', 'before'))} → "
            f"{count(mean(row, 'heapPageFees', 'after'))} |"
        )
    return "\n".join(result)


columns = ["family", "function", "count", "mode"]
metrics = [
    "instructions", "bodyCounter0", "heapPageFees", "committedInstructions", "abortedInstructions",
    "committedHeapPageFees", "abortedHeapPageFees", "accessedHeapRegions",
    "dirtyHeapRegions", "work", "reservedBlocks", "attemptCounts",
]
columns += [f"{metric}_{side}" for metric in metrics for side in ["before", "after"]]
columns += ["instructions_change_percent"]
with (HERE / "writes/functions.csv").open("w", newline="") as output:
    writer = csv.DictWriter(output, fieldnames=columns)
    writer.writeheader()
    for row in rows:
        item = dict(family=row["family"], function=row["label"], count=row["count"], mode=row["mode"])
        for metric in metrics:
            for side in ["before", "after"]:
                item[f"{metric}_{side}"] = mean(row, metric, side)
        item["instructions_change_percent"] = change(row)
        writer.writerow(item)

totals = {"lower": 0, "equal": 0, "higher": 0}
for row in rows:
    delta = int(row["metrics"]["instructions"]["deltaTotal"])
    totals["lower" if delta < 0 else "higher" if delta > 0 else "equal"] += 1

report = {
    "status": "PASS", "format": "minima-write-summary-v1",
    "source": comparison["afterArtifact"]["commit"],
    "beforeArtifact": comparison["beforeArtifact"],
    "afterArtifact": comparison["afterArtifact"],
    "functions": len(rows), "samplesPerFunction": 32,
    "instructionChanges": totals,
    "comparison": "../../experiments/2026-10-22-minima-writes/writes/comparison.json",
    "scope": comparison["scope"],
}
existing = json.loads((HERE / "existing426/comparison.json").read_text())
assert existing["status"] == "PASS"
assert existing["candidateSource"] == report["source"]
assert existing["summary"]["rows"] == 426
assert existing["summary"]["controlRows"] == 43
for control in existing["controlCoverage"]:
    assert control["instructions"]["equal"] == control["rows"]
report["existingCases"] = existing["summary"]
target = ROOT / "research/benchmarks/minima/writes-2026-10-22"
target.with_suffix(".json").write_text(json.dumps(report, indent=2) + "\n")
scalar = [r for r in rows if r["count"] == 1024 and r["mode"] == 0]
batch = [r for r in rows if r["count"] == 1024 and r["mode"] == 1]
assert len(scalar) == 26 and len(batch) == 13
text = f"""# Minima write pipelines — 2026-10-22

Matched wasm64 PocketIC results for all 26 families: **156 pipelines**, each
with **32 fresh calls**, after an unmeasured warm-up. Selected compiled source:
`{report['source']}`. Instructions: **{totals['lower']} lower,
{totals['equal']} equal, {totals['higher']} higher**. Every saved business output matches.

These are complete temporary lifecycles: construction, input preparation,
mutations or frozen replacement, verification and retirement. They are not
isolated insert costs or a throughput average. Tables show mean instructions per
call, rounded; the [CSV](../../experiments/2026-10-22-minima-writes/writes/functions.csv)
and [matched JSON](../../experiments/2026-10-22-minima-writes/writes/comparison.json)
retain every function at 1, 32, 256 and 1,024 inputs, including positive deltas.

## Scalar / build pipelines at 1,024 inputs

{table(scalar)}

## Batch / alternate pipelines at 1,024 inputs

{table(batch)}

The new BitmapSet, Memento and Aeris batch rows compare scalar baseline work
with the grouped API. They preserve business results and logical operations,
but move positive probes before deletion; their intermediate I/O order differs.
The other rows retain their original scenario definitions.

## Accounting and qualification

The separate **426 existing cases** record
**{existing['summary']['instructions']['lower']} lower,
{existing['summary']['instructions']['equal']} equal,
{existing['summary']['instructions']['higher']} higher** instruction costs.
All **43 ordinary collection/no-op controls** remain exactly equal. These cases
retain their original persistent workloads and are not averaged together with
the temporary write pipelines. See the
[complete existing-case CSV](../../experiments/2026-10-22-minima-writes/existing426/functions.csv).

Complete logical-call instructions and known page counters include discarded
IC execution attempts. Committed and discarded costs and attempt counts are
separate CSV/JSON columns. Accessed/dirty heap-region counts describe committed
attempts; unavailable discarded ranges remain explicit in raw audits. A stable
write/read still incurs API/copy work, and repeated writes do not automatically
repay a whole page fee. **Heap fees are only one component**; subtracting them
does not isolate computation or remove stable-memory costs.

The largest write regression is **+0.161%** (Counting Bloom batch, 1,024 inputs).
Heap fees are lower in five cases, equal in 150 and higher in one. The Aeris
scalar 1,024-input reduction in heap counters comes entirely from the baseline's
discarded attempt; committed heap regions match. Aeris batch at that size uses
**30,000 more heap-fee instructions per call on average**, while total
instructions fall by about 99.17%. The CSV retains both effects. The other four
heap-fee reductions are committed Memento scalar pipelines.

The [study](../../experiments/2026-10-22-minima-writes/README.md) owns selected
and rejected approaches, exact source/artifact and raw-audit proofs, native
tests, install/KEEP/rejection/rollback checks, and the separate 426 existing-case
comparison. Neither this fixed mix nor its concurrent host timings establishes
application throughput or latency. Unchanged RRT dependencies reuse their
existing qualification by source/artifact proof.
"""
target.with_suffix(".md").write_text(text)
print(json.dumps({"status": "PASS", "rows": len(rows), "instructionChanges": totals}))
