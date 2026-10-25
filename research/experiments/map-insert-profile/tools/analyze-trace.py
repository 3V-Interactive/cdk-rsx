#!/usr/bin/env python3
"""Summarize captured backend requests without inventing IC page tariffs."""
from __future__ import annotations

import argparse
import csv
import json
import re
from collections import Counter, defaultdict
from pathlib import Path

KINDS = {
    1: "retained_read", 2: "retained_write", 3: "retained_lend",
    4: "retained_grow", 5: "stable_read", 6: "stable_write", 7: "stable_grow",
}
GROW = {4, 7}
RETAINED_BASE = 16 * 1024 * 1024 + 64


def pages(address: int, size: int, width: int) -> set[int]:
    if not size:
        return set()
    return set(range(address // width, (address + size - 1) // width + 1))


def phase_names(source: Path) -> list[str]:
    text = source.read_text()
    block = re.search(r"phases!\s*\{([^}]+)\}", text)
    if not block:
        raise ValueError(f"cannot find phase enum in {source}")
    return re.findall(r"\b[A-Z][A-Za-z0-9_]*\b", block.group(1))


def summarize(trace: dict, names: list[str]) -> tuple[dict, list[dict]]:
    if trace["dropped"]:
        raise ValueError("truncated trace: omitted backend events cannot be summarized as complete")
    events = trace["events"]
    seen_stable: set[int] = set()
    exact_retained_regions: set[int] = set()
    lent_retained_regions: set[int] = set()
    stable_regions: set[int] = set()
    other_read_regions: set[int] = set()
    other_write_regions: set[int] = set()
    counts: Counter = Counter()
    requested: Counter = Counter()
    by_phase: dict[str, Counter] = defaultdict(Counter)
    rows = []
    previous_start = -1
    for sequence, event in enumerate(events):
        kind_id = event["kind"]
        kind = KINDS[kind_id]
        counts[kind] += 1
        requested[kind] += event["len"]
        phase = names[event["phase"]] if event["phase"] < len(names) else "unattributed"
        by_phase[phase][kind] += 1
        if event["start_instructions"] < previous_start:
            raise ValueError("backend events are not in invocation order")
        previous_start = event["start_instructions"]
        repeated = 0
        unseen = 0
        if kind_id in (1, 2, 3):
            if event["native_address"] != RETAINED_BASE + event["offset"]:
                raise ValueError("retained source pointer does not match the controlled arena")
            requested_regions = pages(event["native_address"], event["len"], 65536)
            if kind_id == 3:
                lent_retained_regions.update(requested_regions)
            else:
                exact_retained_regions.update(requested_regions)
        elif kind_id in (5, 6):
            if event["native_address"] != event["offset"]:
                raise ValueError("stable event must retain its stable offset")
            requested_pages = pages(event["offset"], event["len"], 4096)
            repeated = len(requested_pages & seen_stable)
            unseen = len(requested_pages - seen_stable)
            seen_stable.update(requested_pages)
            stable_regions.update(pages(event["offset"], event["len"], 65536))
        # Copy destinations are writes in main memory; write sources are reads.
        if kind_id in (1, 5):
            other_write_regions.update(pages(event["other_address"], event["len"], 65536))
        elif kind_id in (2, 6):
            other_read_regions.update(pages(event["other_address"], event["len"], 65536))
        rows.append({
            "sequence": sequence, **event, "kind_name": kind, "phase_name": phase,
            "stable_os_pages_observed_before": repeated,
            "stable_os_pages_not_observed_before": unseen,
            "range_is_growth_intent": kind_id in GROW,
            "range_is_lend_upper_bound": kind_id == 3,
        })
    buffer_regions = pages(trace["buffer_address"], trace["buffer_bytes"], 65536)
    summary = {
        "events": len(events), "dropped": trace["dropped"],
        "buffer_address": trace["buffer_address"], "buffer_bytes": trace["buffer_bytes"],
        "buffer_regions": sorted(buffer_regions),
        "requests_by_kind": dict(counts), "requested_bytes_by_kind": dict(requested),
        "request_counts_by_phase": {key: dict(value) for key, value in by_phase.items()},
        "exact_retained_copy_regions": sorted(exact_retained_regions),
        "possible_retained_lent_regions": sorted(lent_retained_regions),
        "observed_stable_source_destination_regions": sorted(stable_regions),
        "observed_stable_os_pages": sorted(seen_stable),
        "other_wasm_read_regions": sorted(other_read_regions),
        "other_wasm_write_regions": sorted(other_write_regions),
        "highest_gross_invocation_intervals": sorted(
            rows, key=lambda row: row["instructions"], reverse=True
        )[:12],
        "limitations": [
            "Gross event intervals are inclusive and nonadditive, especially retained lending callbacks.",
            "Stable prior-page overlap describes captured request order, not the IC's actual branch choice.",
            "Retained lends describe possible ranges, not exact bytes dereferenced by the callback.",
            "Growth lengths are requested extensions and excluded from accessed-range unions.",
            "Direct Rust heap/stack and IC-injected accesses are not a complete part of this trace.",
            "No instruction totals are inferred from region counts or per-region tariffs.",
        ],
    }
    return summary, rows


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inputs", nargs="+", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--phase-source", type=Path, default=Path(__file__).resolve().parents[1] /
                        "crates/cdk-rsx-store/src/profile.rs")
    args = parser.parse_args()
    names = phase_names(args.phase_source)
    args.out.mkdir(parents=True, exist_ok=True)
    summaries = []
    all_rows = []
    for path in args.inputs:
        worker = json.loads(path.read_text())
        for sample in worker["samples"]:
            trace = sample["sample"].get("trace")
            if trace is None:
                continue
            summary, rows = summarize(trace, names)
            identity = {
                "input": str(path), "mode": worker["mode"], "placement": worker["placement"],
                "size": worker["size"], "trial": sample["trial"], "case": sample["case"],
            }
            summaries.append({**identity, **summary})
            all_rows.extend({**identity, **row} for row in rows)
    if not summaries:
        raise ValueError("no trace samples found")
    (args.out / "trace-summary.json").write_text(json.dumps(summaries, indent=2) + "\n")
    with (args.out / "ordered-memory-events.csv").open("w", newline="") as output:
        if all_rows:
            writer = csv.DictWriter(output, fieldnames=list(all_rows[0]))
            writer.writeheader()
            writer.writerows(all_rows)
    print(f"checked {len(summaries)} complete traces; wrote {len(all_rows)} ordered events")


if __name__ == "__main__":
    main()
