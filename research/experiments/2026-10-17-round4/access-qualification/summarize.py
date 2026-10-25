#!/usr/bin/env python3
"""Keep cold, warm, invalidation and dynamic binding query results separate."""
import hashlib
import json
import os
from pathlib import Path
import statistics

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(os.environ["RSX_ACCESS_QUALIFICATION_OUT"]).resolve()
assert OUT.is_relative_to(ROOT / "research/artifacts/2026-10-17-round4")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


execution = json.loads((OUT / "execution.json").read_text())
assert execution["status"] == "complete" and len(execution["workers"]) == 4
reports = {}
for worker in execution["workers"]:
    assert worker["status"] == "complete" and worker["driver_cleanup"]["reaped"]
    assert worker["temporary_removed"] and worker["remaining_owned_servers"] == 0
    path = OUT / (worker["label"] + ".json")
    assert digest(path) == worker["report_sha256"]
    report = json.loads(path.read_text())
    assert report["status"] == "complete" and report["provenance_checked_before_execution_and_report"]
    assert len(report["observations"]) == 30
    reports[worker["label"]] = report

scenarios = ["cold_queries", "warm_binding", "scalar_replacement", "handle_replacement", "cell_mutation", "dynamic_child", "cold_scalar", "cold_handle", "dynamic_scalar", "dynamic_handle"]
rows = []
for placement in ["retained", "stable"]:
    for scenario in scenarios:
        sides = {}
        for variant in ["control", "selected"]:
            samples = [sample for sample in reports[f"{variant}-{placement}"]["observations"]
                       if sample["scenario"] == scenario]
            samples.sort(key=lambda sample: sample["repetition"])
            assert [sample["repetition"] for sample in samples] == [0, 1, 2]
            assert all(sample["values"] == samples[0]["values"] for sample in samples)
            sides[variant] = {
                "query_body_instructions": [sample["query_body_instructions"] for sample in samples],
                "median": statistics.median(sample["query_body_instructions"] for sample in samples),
                "committed_capacities": samples[0]["before"],
                "verified_values": samples[0]["values"],
            }
        assert sides["control"]["verified_values"] == sides["selected"]["verified_values"]
        rows.append({"placement": placement, "scenario": scenario, **sides,
                     "instruction_change_percent": (sides["selected"]["median"] / sides["control"]["median"] - 1) * 100})

summary = {"status": "complete", "observations": 120, "matched_rows": 20,
           "control_commit": json.loads((OUT / "control/preparation.json").read_text())["baseline_commit"],
           "execution_sha256": digest(OUT / "execution.json"),
           "selected_sources_sha256": digest(OUT / "sources.json"),
           "control_sources_sha256": digest(OUT / "control/sources.json"),
           "interval": "counter0 around one root::read in an actual query; separate one-scalar, one-handle and two-pass multi-field cases",
           "repetitions": "three consecutive queries per fresh scenario canister, not independent installs",
           "memory": "committed physical capacity, not cache allocation traffic or intra-call peak",
           "rows": rows}
with (OUT / "summary.json").open("x") as stream:
    json.dump(summary, stream, indent=2)
    stream.write("\n")
lines = ["# Actual-query binding-cache comparison", "",
         "All 120 measured queries and four separate trap/retry/KEEP lifecycle cases passed.", "",
         "Each row contains three consecutive queries against the same committed scenario state. Separate intervals cover one ordinary root read with one scalar getter, one black-boxed handle projection, or two passes over three scalar fields and one Cell value. Cold two-pass rows include misses followed by same-call reuse; single-field rows measure one projection. These are body instructions, not end-to-end latency. Positive changes mean more instructions.", "",
         "| Placement | Scenario | Control queries 1 / 2 / 3 | Selected queries 1 / 2 / 3 | Median change |",
         "|---|---|---:|---:|---:|"]
for row in rows:
    values = lambda variant: " / ".join(f"{n:,}" for n in row[variant]["query_body_instructions"])
    lines.append(f"| {row['placement']} | {row['scenario']} | {values('control')} | {values('selected')} | {row['instruction_change_percent']:+.2f}% |")
lines += ["", "[Raw summary](summary.json) retains each observation, exact values and committed physical capacities. Query fills discard; explicit update reads are the warm control. Dynamic bindings are constructed within each query. Source, compiler, artifact, archive and owned-cleanup receipts accompany these results.", ""]
with (OUT / "comparison.md").open("x") as stream:
    stream.write("\n".join(lines))
print("PASS: 120 observations, 20 matched rows")
