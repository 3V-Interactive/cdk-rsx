#!/usr/bin/env python3
"""Compare all raw constructor and successor-operation samples without adjustment."""
import csv
import hashlib
import json
from pathlib import Path

lane = Path(__file__).resolve().parent
source = lane / "authoring-results.json"
data = json.loads(source.read_text())
index = {(r["variant"], r["placement"], r["population"], r["operation"]): r for r in data["rows"]}
assert len(index) == len(data["rows"]) == 72, "complete matched gate required"
rows = []
memory_differences = []
memory_comparisons = 0


def memory(key, state, baseline, candidate):
    global memory_comparisons
    assert len(baseline) == len(candidate) == 13
    for i, (a, b) in enumerate(zip(baseline, candidate)):
        memory_comparisons += 1
        if a != b:
            memory_differences.append({"key": key, "state": state, "stat": i, "baseline": a, "candidate": b})


def add(key, scope, operation, baseline, candidate):
    assert len(baseline) == len(candidate) == 3
    assert len(set(baseline)) == len(set(candidate)) == 1, (key, scope, operation)
    a, b = baseline[0], candidate[0]
    rows.append({"placement": key[0], "population": key[1], "constructor": key[2], "scope": scope,
                 "operation": operation, "baseline": a, "candidate": b,
                 "delta": b - a, "percent": 100 * (b - a) / a if a else None,
                 "baseline_samples": baseline, "candidate_samples": candidate})


for placement in ["retained", "stable"]:
    for n in [0, 1, 4096]:
        for op in range(6):
            key = (placement, n, op)
            b = index[("baseline", *key)]
            c = index[("candidate", *key)]
            assert b["verification"] == c["verification"]
            assert b["source_identities_and_values_unchanged"] and c["source_identities_and_values_unchanged"]
            for scope in ["construction", "reconstruction"]:
                add(key, scope, scope, b[scope + "_samples"], c[scope + "_samples"])
                for repeat, (x, y) in enumerate(zip(b[scope + "_stats_samples"], c[scope + "_stats_samples"])):
                    memory(key, f"{scope}/{repeat}", x, y)
            after = []
            for variant in [b, c]:
                table = {}
                for sample in variant["later_operations"]:
                    k = (sample["operation"], sample["repeat"])
                    assert k not in table
                    table[k] = sample
                after.append(table)
            assert after[0].keys() == after[1].keys()
            for name in sorted({k[0] for k in after[0]}):
                add(key, "later", name,
                    [after[0][(name, repeat)]["instructions"] for repeat in range(3)],
                    [after[1][(name, repeat)]["instructions"] for repeat in range(3)])
                for repeat in range(3):
                    memory(key, f"{name}/{repeat}", after[0][(name, repeat)]["stats"], after[1][(name, repeat)]["stats"])

summary = {
    "raw_receipt_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
    "baseline_build": "authoring-timed-baseline-build.json",
    "candidate_build": "authoring-timed-candidate-build.json",
    "matched_constructor_cases": 36,
    "repeats": "three snapshot-restored states per operation, not independent source populations",
    "all_repeated_instruction_samples_exact": True,
    "source_identity_and_full_byte_checks_passed": True,
    "memory_comparisons": memory_comparisons,
    "memory_differences": memory_differences,
    "rate_limiting": "Disabled only; production instruction/page limits unchanged",
    "scope_counts": {}, "rows": rows,
}
for scope in ["construction", "reconstruction", "later"]:
    selected = [r for r in rows if r["scope"] == scope]
    summary["scope_counts"][scope] = {"rows": len(selected), "lower": sum(r["delta"] < 0 for r in selected),
        "equal": sum(r["delta"] == 0 for r in selected), "higher": sum(r["delta"] > 0 for r in selected)}
(lane / "comparison-authoring.json").write_text(json.dumps(summary, indent=2) + "\n")
fields = ["placement", "population", "constructor", "scope", "operation", "baseline", "candidate", "delta", "percent"]
with (lane / "comparison-authoring.csv").open("w") as f:
    writer = csv.DictWriter(f, fieldnames=fields, extrasaction="ignore")
    writer.writeheader()
    writer.writerows(rows)
print(json.dumps({k: v for k, v in summary.items() if k not in ["rows", "memory_differences"]}, indent=2))
print("memory differences", len(memory_differences))
