#!/usr/bin/env python3
"""Compare frozen ordinary-engine binaries; select the checkout at runtime."""
import argparse
import csv
import hashlib
import io
import json
import statistics
import subprocess
import time
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True, type=Path)
args = parser.parse_args()
root = args.root.resolve()
base = root / "rrt/tmp/discard"
out = base / "native"
out.mkdir(exist_ok=False)
fields = "case,mode,trial,executions,steps,slot_bytes,work_ns,commands,cleanup_ns,due,reclaim_work,initial_resources,retained_resources,retired_resources,allocated_blocks,allocated_bytes,private_slots,private_slot_bytes,pool_reserved_bytes,physical_bytes,logical_bytes,final_allocated_bytes,final_physical_bytes".split(",")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


sources = {mode: json.loads((base / f"{mode}-source.json").read_text())
           for mode in ["baseline", "candidate"]}
changed = {name for name, value in sources["baseline"]["inputs"].items()
           if sources["candidate"]["inputs"][name] != value}
assert changed == {
    "ver1/crates/cdk-rsx-collections/src/retained/native_map.rs",
    "ver1/crates/cdk-rsx-collections/tests/native_map.rs",
    "rrt/crates/cdk-rsx-takt/src/engine.rs",
}, changed
for name, value in sources["candidate"]["inputs"].items():
    assert digest(root / name) == value, name
for mode, source in sources.items():
    for artifact in source["artifacts"].values():
        assert digest(root / artifact["path"]) == artifact["sha256"]

profiles = [
    ("serial-one", "workflows", ["1", "3", "16"]),
    ("serial-128", "workflows", ["128", "3", "1"]),
    ("parallel-64", "parallel", ["64", "3", "1"]),
]
runs = []
pairs = []
began = time.monotonic()
for pair in range(5):
    for profile, binary, parameters in profiles:
        rows = {}
        for mode in (["baseline", "candidate"] if pair % 2 == 0 else ["candidate", "baseline"]):
            command = [str(base / f"{mode}-{binary}"), *parameters]
            started = time.monotonic()
            result = subprocess.run(command, capture_output=True, text=True)
            prefix = out / f"{pair}-{profile}-{mode}"
            prefix.with_suffix(".csv").write_text(result.stdout)
            prefix.with_suffix(".stderr").write_text(result.stderr)
            runs.append({"pair": pair, "profile": profile, "mode": mode,
                         "command": command, "exit_code": result.returncode,
                         "elapsed_s": time.monotonic() - started})
            (out / "runs.json").write_text(json.dumps(runs, indent=2) + "\n")
            assert result.returncode == 0, runs[-1]
            reader = csv.DictReader(io.StringIO(result.stdout),
                                    fieldnames=None if binary == "workflows" else fields)
            rows[mode] = [{k: v if k in ["case", "mode"] else int(v)
                           for k, v in row.items()} for row in reader]
        assert len(rows["baseline"]) == len(rows["candidate"])
        combined = {}
        for old, new in zip(rows["baseline"], rows["candidate"]):
            for key in fields:
                if key not in ["work_ns", "cleanup_ns"]:
                    assert old[key] == new[key], (profile, pair, key, old, new)
            key = (old["case"], old["mode"])
            entry = combined.setdefault(key, {"baseline_work_ns": 0, "candidate_work_ns": 0,
                                             "baseline_cleanup_ns": 0, "candidate_cleanup_ns": 0,
                                             "executions": 0, "commands": 0})
            for mode, row in [("baseline", old), ("candidate", new)]:
                entry[f"{mode}_work_ns"] += row["work_ns"]
                entry[f"{mode}_cleanup_ns"] += row["cleanup_ns"]
            entry["executions"] += old["executions"]
            entry["commands"] += old["commands"]
        for (case, mode), values in combined.items():
            pairs.append({"pair": pair, "profile": profile, "case": case, "mode": mode, **values})

summary = []
for profile, _, _ in profiles:
    kinds = sorted({(p["case"], p["mode"]) for p in pairs if p["profile"] == profile})
    for case, mode in kinds + [("all", "all")]:
        values = []
        for pair in range(5):
            selected = [p for p in pairs if p["profile"] == profile and p["pair"] == pair
                        and (case == "all" or (p["case"], p["mode"]) == (case, mode))]
            summed = {key: sum(p[key] for p in selected) for key in [
                "baseline_work_ns", "candidate_work_ns", "baseline_cleanup_ns", "candidate_cleanup_ns"]}
            summed["work_ratio"] = summed["candidate_work_ns"] / summed["baseline_work_ns"]
            summed["total_ratio"] = (summed["candidate_work_ns"] + summed["candidate_cleanup_ns"]) / (
                summed["baseline_work_ns"] + summed["baseline_cleanup_ns"])
            values.append(summed)
        summary.append({"profile": profile, "case": case, "mode": mode,
                        "paired_work_ratio_median": statistics.median(v["work_ratio"] for v in values),
                        "paired_total_ratio_median": statistics.median(v["total_ratio"] for v in values),
                        "pairs": values})

for name, value in sources["candidate"]["inputs"].items():
    assert digest(root / name) == value, name
for mode, source in sources.items():
    for artifact in source["artifacts"].values():
        assert digest(root / artifact["path"]) == artifact["sha256"]
receipt = {"scope": "native ordinary synchronous engine workflow screen, not IC or app throughput",
           "profiles": profiles, "pairs": 5, "processes": len(runs),
           "elapsed_s": time.monotonic() - began,
           "source_heads": {k: v["head"] for k, v in sources.items()},
           "source_delta": sorted(changed), "source_and_binaries_unchanged": True,
           "runner_sha256": digest(Path(__file__)), "all_nontiming_columns_exact": True}
for name, value in [("pairs", pairs), ("summary", summary), ("receipt", receipt)]:
    (out / f"{name}.json").write_text(json.dumps(value, indent=2) + "\n")
for row in summary:
    print(row["profile"], row["case"], row["mode"],
          f"work={row['paired_work_ratio_median']:.6f}",
          f"work+cleanup={row['paired_total_ratio_median']:.6f}")
