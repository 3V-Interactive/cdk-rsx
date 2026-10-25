#!/usr/bin/env python3
"""Summarize all matched observations without hiding width/count regressions."""
import hashlib
import json
import os
from pathlib import Path
import statistics

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(os.environ["RSX_ROUND3_QUALIFICATION_OUT"]).resolve()
assert OUT.is_relative_to(ROOT / "research/artifacts")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


execution = json.loads((OUT / "timing-execution.json").read_text())
assert execution["status"] == "complete"
assert len(execution["workers"]) == 4
reports = {}
for worker in execution["workers"]:
    assert worker["status"] == "complete"
    assert worker["driver_cleanup"]["reaped"]
    assert worker["temporary_removed"] and worker["remaining_owned_servers"] == 0
    path = OUT / (worker["label"] + ".json")
    assert digest(path) == worker["report_sha256"]
    report = json.loads(path.read_text())
    assert report["status"] == "complete"
    assert report["provenance_checked_before_execution_and_report"]
    assert len(report["observations"]) == 36
    reports[worker["label"]] = report

rows = []
for placement in ["retained", "stable"]:
    for width in [64, 512, 1024, 1025, 2048, 2049]:
        for count in [1, 32]:
            sides = {}
            for variant in ["control", "selected"]:
                report = reports[f"timing-{variant}-{placement}"]
                samples = [sample for sample in report["observations"]
                           if sample["encoded_size"] == width and sample["replacements"] == count]
                assert sorted(sample["trial"] for sample in samples) == [0, 1, 2]
                memories = [sample["after"] for sample in samples]
                # Fresh identical state should give repeatable committed usage.
                assert memories[1:] == memories[:-1]
                sides[variant] = {
                    "body_instructions_median": statistics.median(sample["body_instructions"] for sample in samples),
                    "body_instructions_samples": [sample["body_instructions"] for sample in samples],
                    "committed_memory_after": memories[0],
                }
            control = sides["control"]["body_instructions_median"]
            selected = sides["selected"]["body_instructions_median"]
            rows.append({"placement": placement, "encoded_bytes": width, "payload_bytes": width-8,
                         "replacements": count, **sides,
                         "instruction_change_percent": (selected-control)*100/control})
summary = {
    "status": "complete", "observations": 144, "matched_rows": 24,
    "control_commit": json.loads((OUT / "control/preparation.json").read_text())["baseline_commit"],
    "selected_sources_sha256": digest(OUT / "sources.json"),
    "control_sources_sha256": digest(OUT / "control/sources.json"),
    "execution_sha256": digest(OUT / "timing-execution.json"),
    "interval": "counter0 around one root::with, including payload construction and scope finalization",
    "comparison": "committed baseline versus selected combination; no isolated Radix attribution",
    "memory_scope": "committed post-call counters/capacities, not allocation traffic or intra-call peaks",
    "rows": rows,
}
with (OUT / "timing-summary.json").open("x") as stream:
    json.dump(summary, stream, indent=2)
    stream.write("\n")
lines = ["# Radix replacement width gate", "", "All 144 timed calls completed with exact untimed payload verification.", "",
         "The same fixture compares commit `1f0076f` with the selected combination. Each observation starts in a fresh canister with 32 records of the measured width. Preparation and readback are outside the counter interval; payload construction, one ordinary `root::with` and finalization are inside. Positive percentages mean more instructions.", ""]
for placement in ["retained", "stable"]:
    lines += [f"## {placement.capitalize()}", "",
              "| Encoded bytes | Replacements | Control instructions | Selected instructions | Change | Committed allocated bytes, control / selected | Pool reserved bytes, control / selected |",
              "|---:|---:|---:|---:|---:|---:|---:|"]
    for row in rows:
        if row["placement"] != placement:
            continue
        c, s = row["control"], row["selected"]
        cm, sm = c["committed_memory_after"]["stats"], s["committed_memory_after"]["stats"]
        lines.append(f"| {row['encoded_bytes']} | {row['replacements']} | {c['body_instructions_median']:,.0f} | {s['body_instructions_median']:,.0f} | {row['instruction_change_percent']:+.2f}% | {cm[5]:,} / {sm[5]:,} | {cm[2]:,} / {sm[2]:,} |")
    lines.append("")
lines += ["These are separate three-trial medians, not an aggregate score. Encoded sizes include the eight-byte Radix value header. Memory columns are committed snapshots, not peak usage or allocation traffic; [raw summary](timing-summary.json) includes every sample, full Store counters and IC memory capacities. The comparison does not isolate Radix from other selected changes.", ""]
with (OUT / "timing.md").open("x") as stream:
    stream.write("\n".join(lines))
print(f"PASS: {len(rows)} matched rows from 144 observations")
