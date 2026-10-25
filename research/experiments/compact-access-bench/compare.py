#!/usr/bin/env python3
"""Compare complete ordinary API runs without changing their measurements."""
import argparse
import csv
import hashlib
import json
from collections import defaultdict
from pathlib import Path
from statistics import median

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("baseline", type=Path)
p.add_argument("candidate", type=Path)
p.add_argument("output", type=Path)
args = p.parse_args()
args.output.mkdir(parents=True, exist_ok=True)


def grouped(path):
    data = json.loads(path.read_text())
    assert data["status"] == "complete"
    groups = defaultdict(list)
    for sample in data["samples"]:
        assert sample["verified"]
        groups[(sample["kind"], sample["placement"], sample["size"], sample["operation"])].append(sample)
    return data, groups


before, old = grouped(args.baseline)
after, new = grouped(args.candidate)
assert old.keys() == new.keys(), "Different selected workloads"
assert before["metric"] == after["metric"], "Different measured intervals"
assert before["workload"] == after["workload"], "Different fixture policy"
rows = []
memory = []
for key in sorted(old):
    a, b = old[key], new[key]
    assert len(a) == len(b)
    for field in ("operations", "unit", "messages", "methods"):
        assert len({json.dumps(v[field], sort_keys=True) for v in a + b}) == 1, (key, field)
    common = dict(zip(("kind", "placement", "size", "operation"), key))
    row = common | {"trials": len(a), "operations": a[0]["operations"], "unit": a[0]["unit"], "messages": a[0]["messages"]}
    for metric in ("instructions", "loop_instructions"):
        av, bv = median(v[metric] for v in a), median(v[metric] for v in b)
        row |= {f"old_{metric}": av, f"new_{metric}": bv,
                f"delta_{metric}": bv - av, f"percent_{metric}": 100 * (bv / av - 1),
                f"new_trial_spread_{metric}": max(v[metric] for v in b) - min(v[metric] for v in b)}
    rows.append(row)
    if key[3] == "populate":
        def metrics(sample):
            snapshot = sample["memory_after"]
            return {**{k: snapshot[k] for k in ("wasm_capacity_bytes", "stable_capacity_bytes", "total_capacity_bytes")},
                    **dict(snapshot["state"]["counters"])}
        am, bm = metrics(a[0]), metrics(b[0])
        assert all(metrics(s) == am for s in a), (key, "old memory repeatability")
        assert all(metrics(s) == bm for s in b), (key, "new memory repeatability")
        for metric in sorted(am.keys() & bm.keys()):
            memory.append(common | {"metric": metric, "old": am[metric], "new": bm[metric], "delta": bm[metric] - am[metric]})

for name, values in (("api-comparison.csv", rows), ("population-memory-comparison.csv", memory)):
    with (args.output / name).open("x", newline="") as out:
        writer = csv.DictWriter(out, fieldnames=list(values[0]))
        writer.writeheader()
        writer.writerows(values)
summary = {
    "generator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
    "baseline": {"path": str(args.baseline), "sha256": hashlib.sha256(args.baseline.read_bytes()).hexdigest()},
    "candidate": {"path": str(args.candidate), "sha256": hashlib.sha256(args.candidate.read_bytes()).hexdigest()},
    "rows": len(rows), "samples": len(after["samples"]),
    "exact_candidate_counter_repetition": all(r["new_trial_spread_instructions"] == r["new_trial_spread_loop_instructions"] == 0 for r in rows),
    "body_improved_rows": sum(r["delta_instructions"] < 0 for r in rows),
    "body_regressed_rows": sum(r["delta_instructions"] > 0 for r in rows),
    "largest_body_regressions_percent": sorted(rows, key=lambda r: r["percent_instructions"], reverse=True)[:30],
    "largest_body_improvements_percent": sorted(rows, key=lambda r: r["percent_instructions"])[:30],
    "largest_body_regressions_total": sorted(rows, key=lambda r: r["delta_instructions"], reverse=True)[:30],
    "largest_body_improvements_total": sorted(rows, key=lambda r: r["delta_instructions"])[:30],
}
(args.output / "api-comparison.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps({k: v for k, v in summary.items() if not isinstance(v, list)}, indent=2))
