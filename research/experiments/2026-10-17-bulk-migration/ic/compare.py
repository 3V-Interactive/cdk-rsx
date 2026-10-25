#!/usr/bin/env python3
"""Compare matching post-V2 states; preserve every raw instruction delta."""
import argparse
import csv
import io
import json
from pathlib import Path

lane = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument("candidate")
parser.add_argument("--baseline", default="baseline", help="matching baseline artifact mode")
parser.add_argument("--payload", action="store_true")
parser.add_argument("--repeat3", action="store_true")
args = parser.parse_args()
if args.repeat3 and not args.payload:
    parser.error("--repeat3 requires --payload")
kind = "payload" if args.payload else "scalar"
file_kind = "payload-repeat3" if args.payload and args.repeat3 else kind
baseline_mode = args.baseline
baseline = json.loads((lane / f"{baseline_mode}-{file_kind}-results.json").read_text())
candidate = json.loads((lane / f"{args.candidate}-{file_kind}-results.json").read_text())
population = f"{kind}_population"
old = {(r["placement"], r[population]): r for r in baseline["rows"]}
rows = []
operations = []
memory_comparisons = 0
memory_differences = []
def flatten(row):
    result = dict(row["ordinary_after"])
    if not args.payload:
        result.update(result.pop("mutations_from_independent_snapshot"))
    return result
for new in candidate["rows"]:
    placement, count = new["placement"], new[population]
    before = old[(placement, count)]
    a, b = before["upgrade"], new["upgrade"]
    memory_states = [("before", a["store_stats_before"], b["store_stats_before"]),
                     ("after", a["store_stats_after"], b["store_stats_after"])]
    if args.payload:
        for index, sample in enumerate(new["operation_store_stats_samples"]):
            for state, values in sample.items():
                memory_states.append((f"repeat{index}/{state}", before["operation_store_stats_samples"][index][state], values))
    for state, previous, current in memory_states:
        assert len(previous) == len(current) == 13
        for index, (previous_value, current_value) in enumerate(zip(previous, current)):
            memory_comparisons += 1
            if previous_value != current_value:
                memory_differences.append({"placement": placement, "population": count, "state": state,
                                           "stat_index": index, "baseline": previous_value, "candidate": current_value})
    x, y = a["info_after"]["startup_instructions"], b["info_after"]["startup_instructions"]
    rows.append({"placement": placement, "population": count,
                 "post_upgrade_prefix_baseline": x, "post_upgrade_prefix_candidate": y,
                 "prefix_percent": (y/x-1)*100,
                 "charged_cycles_baseline": a["charged_cycles"],
                 "charged_cycles_candidate": b["charged_cycles"],
                 "charged_cycle_percent": (int(b["charged_cycles"])/int(a["charged_cycles"])-1)*100,
                 "allocated_bytes_baseline": a["store_stats_after"][3],
                 "allocated_bytes_candidate": b["store_stats_after"][3],
                 "retained_capacity_baseline": a["store_stats_after"][4],
                 "retained_capacity_candidate": b["store_stats_after"][4],
                 "stable_capacity_baseline": a["store_stats_after"][6],
                 "stable_capacity_candidate": b["store_stats_after"][6]})
    old_ops, new_ops = flatten(before), flatten(new)
    for operation, value in new_ops.items():
        base = old_ops[operation]
        operations.append({"placement": placement, "population": count, "operation": operation,
                           "baseline": base, "candidate": value, "delta": value-base,
                           "percent": (value/base-1)*100})
        if args.repeat3:
            operations[-1].update(baseline_samples=[s[operation] for s in before["ordinary_after_samples"]],
                                  candidate_samples=[s[operation] for s in new["ordinary_after_samples"]])
result = {"candidate": args.candidate, "baseline": baseline_mode, "matched_cases": len(rows),
          "population_kind": kind,
          "post_upgrade_prefix_boundary": "post_upgrade entry through startup bind after conversion and cleanup; excludes tail, compile and pre_upgrade",
          "rate_limiting_exception": candidate["canister_execution_rate_limiting"],
          "runner_binary_sha256_baseline": baseline["runner_binary_sha256"],
          "runner_binary_sha256_candidate": candidate["runner_binary_sha256"],
          "rows": rows, "operations": operations,
          "memory_comparisons": memory_comparisons, "memory_differences": memory_differences,
          "increases": sum(r["delta"]>0 for r in operations),
          "decreases": sum(r["delta"]<0 for r in operations),
          "equal": sum(r["delta"]==0 for r in operations)}
if args.repeat3:
    result["snapshot_repeats_identical_baseline"] = all(r["instruction_samples_identical"] and r["memory_samples_identical"] for r in baseline["rows"])
    result["snapshot_repeats_identical_candidate"] = all(r["instruction_samples_identical"] and r["memory_samples_identical"] for r in candidate["rows"])
suffix = "-repeat3" if args.repeat3 else ""
(lane / f"comparison-{args.candidate}{suffix}.json").write_text(json.dumps(result, indent=2)+"\n")
output = io.StringIO()
writer = csv.DictWriter(output, fieldnames=["placement", "population", "operation", "baseline", "candidate", "delta", "percent"], extrasaction="ignore")
writer.writeheader(); writer.writerows(operations)
(lane / f"comparison-{args.candidate}{suffix}.csv").write_text(output.getvalue())
print(json.dumps({k:result[k] for k in ("matched_cases", "increases", "decreases", "equal")}, indent=2))
for row in sorted(operations, key=lambda r:r["percent"], reverse=True)[:8]:
    print(json.dumps(row))
