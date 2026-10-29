#!/usr/bin/env python3
"""Compare already-audited complete Heavy16 runs; never rerun workloads here."""
import argparse
import json
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--control", type=Path, required=True)
parser.add_argument("--candidate", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
rows = []
for engine, old_dir, new_dir in [("Nyxus", "rrt-short-state", "rrt"), ("Hylix", "rrts-short-state", "rrts")]:
    old_path = args.control / old_dir / "heavy16-audit.json"
    new_path = args.candidate / new_dir / "heavy16-audit.json"
    old, new = [json.loads(p.read_text()) for p in (old_path, new_path)]
    assert old["status"] == new["status"] == "PASS"
    assert old["exact_work"] == new["exact_work"], "unequal work cannot establish improvement"
    row = {"engine": engine, "control_audit": str(old_path), "candidate_audit": str(new_path), "exact_work": new["exact_work"], "metrics": {}}
    for name, getter in {
        "instructions": lambda x: x["complete"]["replicated"]["instructions"],
        "heap_page_instructions": lambda x: x["complete"]["replicated"]["pageAccessInstructions"],
        "complete_millis": lambda x: x["complete_millis"],
        "root_p95_millis": lambda x: x["root_latency_millis"]["p95"],
        "workflow_p95_millis": lambda x: x["workflow_latency_millis"]["p95"],
        "physical_calls": lambda x: x["physical_calls"],
        "cycles": lambda x: x["complete_cycles"],
        "wasm_bytes": lambda x: x["memory_after_drain"]["wasm_memory_size"],
        "stable_bytes": lambda x: x["memory_after_drain"]["stable_memory_size"],
    }.items():
        a,b=getter(old),getter(new)
        row["metrics"][name]={"control":a,"candidate":b,"delta_percent":(b/a-1)*100 if a else None}
    row["function_metrics"]={}
    for function in sorted(set(old["functions"]) | set(new["functions"])):
        row["function_metrics"][function]={"control":old["functions"].get(function),"candidate":new["functions"].get(function)}
    rows.append(row)
args.output.write_text(json.dumps(rows, indent=2)+"\n")
print(json.dumps([{k:v for k,v in row.items() if k!="function_metrics"} for row in rows],indent=2))
