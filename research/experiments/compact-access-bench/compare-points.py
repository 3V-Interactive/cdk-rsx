#!/usr/bin/env python3
"""Join the final matched point probes; preserve trials and key-position medians."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "research/artifacts/2026-10-16-compact-access"
p = argparse.ArgumentParser(description=__doc__)
p.add_argument("--candidate", type=Path, default=OUT / "points-candidate")
p.add_argument("--output", type=Path, default=OUT)
args = p.parse_args()
args.candidate = args.candidate.resolve()
args.output = args.output.resolve()
args.output.mkdir(parents=True, exist_ok=True)
rows, distributions, evidence = [], [], {}
for placement in ("retained", "stable"):
    reports = []
    for phase, prefix in (("baseline-final", "old"), ("candidate", "new")):
        base = args.candidate if prefix == "new" else OUT / f"points-{phase}"
        path = base / f"{prefix}-{placement}/results.json"
        report = json.loads(path.read_text())
        assert report["status"] == "complete" and len(report["samples"]) == 156
        assert report["trials"] == 3 and report["size"] == 100_000
        evidence[f"{prefix}-{placement}"] = {"path": str(path.relative_to(ROOT)), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
        reports.append(report)
    old, new = reports
    assert old["metric"] == new["metric"] and old["workload"] == new["workload"]
    for field in ("runner_sha256", "runner_sources", "pocketic_version", "pocketic_sha256"):
        assert old["provenance"][field] == new["provenance"][field], field
    cases = sorted({s["case"] for s in old["samples"]})
    assert len(cases) == 52 and cases == sorted({s["case"] for s in new["samples"]})
    for case in cases:
        a = sorted((s for s in old["samples"] if s["case"] == case), key=lambda s: s["trial"])
        b = sorted((s for s in new["samples"] if s["case"] == case), key=lambda s: s["trial"])
        assert [s["trial"] for s in a] == [s["trial"] for s in b] == [1, 2, 3]
        for field in ("keys", "request", "operations", "returned_rows", "examined_rows", "output"):
            assert all(s.get(field) == a[0].get(field) for s in a + b), (placement, case, field)
        row = {"placement": placement, "case": case, "operations": a[0]["operations"]}
        for metric in ("instructions", "loop_instructions"):
            assert len({s[metric] for s in a}) == len({s[metric] for s in b}) == 1
            av, bv = a[0][metric], b[0][metric]
            row |= {f"old_{metric}": av, f"new_{metric}": bv, f"percent_{metric}": 100 * (bv / av - 1)}
        for metric in ("allocated_blocks", "allocated_block_bytes"):
            row[f"old_delta_{metric}"] = a[0]["memory_delta"]["counters"][metric]
            row[f"new_delta_{metric}"] = b[0]["memory_delta"]["counters"][metric]
        rows.append(row)
    for operation, probes in (("insert-new", 8), ("lookup-hit", 8), ("lookup-miss", 4)):
        selected = [r for r in rows if r["placement"] == placement and r["case"].startswith(f"{operation}-rank-")]
        assert len(selected) == probes
        row = {"placement": placement, "operation": operation, "probe_keys": probes}
        for metric in ("instructions", "loop_instructions"):
            for phase in ("old", "new"):
                values = [r[f"{phase}_{metric}"] for r in selected]
                row[f"{phase}_{metric}"] = {"min": min(values), "median": median(values), "max": max(values)}
            row[f"percent_{metric}"] = 100 * (row[f"new_{metric}"]["median"] / row[f"old_{metric}"]["median"] - 1)
        distributions.append(row)
with (args.output / "points-comparison.csv").open("x", newline="") as stream:
    writer = csv.DictWriter(stream, fieldnames=list(rows[0]))
    writer.writeheader()
    writer.writerows(rows)
summary = {"samples": 624, "rows": len(rows), "exact_counter_repetition": True,
           "matched_requests_outputs_and_runtime": True, "evidence": evidence,
           "generator_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
           "position_distributions": distributions}
(args.output / "points-comparison.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(distributions, indent=2))
