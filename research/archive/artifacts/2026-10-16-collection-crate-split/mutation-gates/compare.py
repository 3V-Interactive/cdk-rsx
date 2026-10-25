#!/usr/bin/env python3
"""Summarize same-prefix mutation gates without conflating capacity and traffic."""
import hashlib
import json
from pathlib import Path

here = Path(__file__).resolve().parent
source = here / "results.json"
result = json.loads(source.read_text())
assert result["status"] == "complete" and result["inputs_reverified_after_run"]
assert result["trials"] == 3
summary = {(r["label"], r["case"]): r for r in result["summary"]}
cases = [r["name"] for r in result["cases"]]
rows = []
for placement in ["retained", "stable"]:
    for case in cases:
        before = summary[(f"before-{placement}", case)]
        after = summary[(f"after-{placement}", case)]
        detail = {}
        for label in [f"before-{placement}", f"after-{placement}"]:
            samples = [r for r in result["samples"] if r["label"] == label and r["case"] == case]
            assert len(samples) == 3
            for metric in ["body", "inner"]:
                assert len({r["sample"][metric] for r in samples}) == 1, (label, case, metric)
            for field in ["before", "after", "counter_deltas", "committed_capacity_delta_bytes"]:
                assert all(r[field] == samples[0][field] for r in samples), (label, case, field)
            detail[label.split("-")[0]] = {key: samples[0][key] for key in ["before", "after", "counter_deltas", "committed_capacity_delta_bytes"]}
        rows.append({"placement": placement, "case": case, "before": before, "after": after,
            "body_delta": after["body"]["median"] - before["body"]["median"],
            "body_change_percent": 100 * (after["body"]["median"] / before["body"]["median"] - 1),
            "inner_delta": after["inner"]["median"] - before["inner"]["median"],
            "memory": detail})
comparison = {"status": "pass", "results_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
    "observations": len(result["samples"]), "matched_groups": len(rows),
    "trials_per_binary_case": 3, "all_repeated_body_inner_and_memory_identical": True, "rows": rows}
(here / "comparison.json").write_text(json.dumps(comparison, indent=2) + "\n")
lines = ["# Collection crate split: mutation gates", "", f"{len(result['samples'])} verified IC calls; three identical restored trials for every binary/case. The exact accepted runner discovers gates across both before/after binaries and both placements, then replays the union of logical prefixes on all four.", "", "Body intervals include scoped root/service access and finalization. Inner intervals include the service method. Candid decoding, response encoding, statistics, and verification are outside the measured intervals. These are instruction counters, not billed message totals or wall-clock latency.", "", "| Placement | Same logical gate | Before body | After body | Change | Inner delta |", "|---|---|---:|---:|---:|---:|"]
for row in rows:
    lines.append(f"| {row['placement']} | {row['case']} | {row['before']['body']['median']:,} | {row['after']['body']['median']:,} | {row['body_change_percent']:+.3f}% | {row['inner_delta']:+,} |")
lines += ["", "| Placement | Same logical gate | Before live-byte delta | After live-byte delta | Before capacity delta | After capacity delta |", "|---|---|---:|---:|---:|---:|"]
for row in rows:
    b,a = row['memory']['before'],row['memory']['after']
    lines.append(f"| {row['placement']} | {row['case']} | {b['counter_deltas']['allocated_block_bytes']:+,} | {a['counter_deltas']['allocated_block_bytes']:+,} | {sum(b['committed_capacity_delta_bytes'].values()):+,} | {sum(a['committed_capacity_delta_bytes'].values()):+,} |")
lines += ["", "Live bytes are net allocator state, not allocation traffic. An unchanged live-byte total does not establish that no allocation occurred. Positive pooled backing allocation is separate from IC memory capacity growth; the JSON retains the complete counters and both capacities. A Map live-growth gate does not prove a particular B-tree split. The full sequence is verified after every operation; Map mutation checks cardinality, the new entry, and eight spread existing keys after a full initial verification.", "", "See `matched-app-source.json` for the import/dependency-only fixture parity proof, `runner-origin.json` for the immutable runner, and the enclosing baseline provenance for its source match to commit `dac7bd2`.", ""]
(here / "comparison.md").write_text("\n".join(lines))
print(f"{len(rows)} matched groups, {len(result['samples'])} observations: PASS")
