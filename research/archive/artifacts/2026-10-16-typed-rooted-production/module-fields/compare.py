#!/usr/bin/env python3
"""Summarize the matched rooted workload; never substitute loop for body cost."""
from pathlib import Path
import json
import statistics

root = Path(__file__).resolve().parent
before = json.loads((root / "baseline.json").read_text())
after = json.loads((root / "final.json").read_text())
assert before["status"] == after["status"] == "complete"
assert before["provenance"]["pocketic_sha256"] == after["provenance"]["pocketic_sha256"]
assert before["provenance"]["runner_sha256"] == after["provenance"]["runner_sha256"]


def keyed(report):
    result = {}
    for sample in report["samples"]:
        assert sample["verified"]
        key = sample["placement"], sample["work"], sample["pairs"]
        result.setdefault(key, []).append(sample)
    assert len(result) == 30
    assert all(len(samples) == 3 for samples in result.values())
    return result


b, a = keyed(before), keyed(after)
assert b.keys() == a.keys()
lines = [
    "# Rooted module field measurements — 2026-10-16",
    "",
    "Actual prepared wasm64 canisters on the same pinned PocketIC 16 server and application subnet. "
    "Each cell is the median of three verified independent installs. Every measured call restores "
    "the same initialized snapshot. A batch counts client pairs; each pair invokes two injected "
    "services using the same private module, so field-operation counts are twice the batch size.",
    "",
    "Body instructions include generated root access and scope finalization. Loop instructions "
    "cover the two service calls per pair. Both use IC performance counter 0. Request decoding "
    "and complete post-call state checks are outside the counters. Scalar reads, Cell reads and "
    "Deque reads acquire root::read inside an update method; writes acquire root::with.",
    "",
    "Baseline uses the archived pre-change production Store and whole-record edit for scalar "
    "assignment. Final uses the generated field setter. The logical memory record, shared clients, "
    "root topology, endpoint loops and verification remain identical. This measures normal app "
    "behavior before and after the new field API; stored representations intentionally differ.",
    "",
    "| Placement | Operation | Client pairs | Before body | After body | Body speedup | Before loop | After loop | Loop speedup |",
    "|---|---|---:|---:|---:|---:|---:|---:|---:|",
]
for key in b:
    placement, work, pairs = key
    old_body = statistics.median(s["instructions"] for s in b[key])
    new_body = statistics.median(s["instructions"] for s in a[key])
    old_loop = statistics.median(s["loop_instructions"] for s in b[key])
    new_loop = statistics.median(s["loop_instructions"] for s in a[key])
    lines.append(
        f"| {placement} | {work} | {pairs:,} | {old_body:,.0f} | {new_body:,.0f} | "
        f"{old_body/new_body:.2f}× | {old_loop:,.0f} | {new_loop:,.0f} | {old_loop/new_loop:.2f}× |"
    )
lines.extend([
    "",
    "Initial fixture footprint, observed after a scalar read (no persistent mutation):",
    "",
    "| Placement | Cohort | Allocated bytes | Allocated blocks | Live resources | Wasm capacity | Stable capacity |",
    "|---|---|---:|---:|---:|---:|---:|",
])
for placement in ["retained", "stable"]:
    for cohort, samples in [("before", b), ("after", a)]:
        s = samples[(placement, "ScalarRead", 1)][0]
        state = s["state"]
        lines.append(
            f"| {placement} | {cohort} | {state['allocated_bytes']:,} | {state['allocated_blocks']:,} | "
            f"{state['live_resources']:,} | {s['wasm_capacity_bytes']:,} | {s['stable_capacity_bytes']:,} |"
        )
lines.extend([
    "",
    "The fixture repeatedly accesses one child record shared by two clients. Results establish the complete rooted field-access "
    "path; they do not measure wide/deep graphs or multi-record locality, or claim that large trees or unrelated collection algorithms improve by these ratios. "
    "The full Cell/Deque operations include fetching their handle through the module record on each call.",
    "",
    "Inputs and full raw evidence: [README](README.md), [baseline](baseline.json), [final](final.json).",
])
(root / "results.md").write_text("\n".join(lines) + "\n")
print(root / "results.md")
