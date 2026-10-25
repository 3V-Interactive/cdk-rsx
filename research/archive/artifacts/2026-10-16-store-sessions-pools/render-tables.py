#!/usr/bin/env python3
"""Render the accepted three-trial comparisons; never select a pilot implicitly."""
from __future__ import annotations

import argparse
import csv
import hashlib
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def number(value: float, decimals: int = 0) -> str:
    return f"{value:,.{decimals}f}"


def change(before: float, after: float, decimals: int = 0) -> str:
    return f"{number(before, decimals)} → {number(after, decimals)} ({(after / before - 1) * 100:+.2f}%)"


def table(headers: list[str], rows: list[list[str]]) -> str:
    return "\n".join([
        "| " + " | ".join(headers) + " |",
        "| " + " | ".join("---" for _ in headers) + " |",
        *("| " + " | ".join(row) + " |" for row in rows),
    ])


def median(rows: list[dict], name: str) -> float:
    assert rows, name
    return statistics.median(row[name] for row in rows)


def counters(memory: dict) -> dict:
    return dict(memory["state"]["counters"])


def check_cohort(name: str, cohort: dict, observations: int) -> None:
    assert cohort["observations_per_side"] == observations, (name, cohort["observations_per_side"])
    keys = {
        "map": ("implementation", "case"),
        "collections": ("implementation", "size", "operation"),
        "matched": ("kind", "implementation", "size", "operation"),
        "mixed": ("placement", "work", "operations"),
    }[name]
    previous_groups = None
    for side in ("before", "after"):
        path = Path(cohort[side])
        assert "pilot" not in str(path).lower(), path
        data = path.read_bytes()
        assert hashlib.sha256(data).hexdigest() == cohort[side + "_sha256"], path
        raw = json.loads(data)
        assert raw["status"] == "complete" and raw["trials"] == 3, path
        assert len(raw["samples"]) == observations, path
        assert all(sample.get("verified", True) for sample in raw["samples"]), path
        groups: dict[tuple, list[int]] = {}
        for sample in raw["samples"]:
            groups.setdefault(tuple(sample[key] for key in keys), []).append(sample["trial"])
        assert all(sorted(trials) == [1, 2, 3] for trials in groups.values()), path
        if previous_groups is not None:
            assert groups.keys() == previous_groups, (name, "different before/after cases")
        previous_groups = groups.keys()


def render(comparison: dict) -> str:
    pieces = [
        "# Accepted comparison tables",
        "Generated from the exact baseline and accepted final three-trial cohorts. "
        "Negative changes mean fewer instructions. Body counters include the scoped "
        "application access boundary; Candid and execution outside the counters are "
        "excluded. These are not complete message charges or latency measurements. "
        "`comparison.json` and `all-cases.csv` retain both body and inner intervals.",
    ]
    maps = comparison["map"]["rows"]
    index = {(row["implementation"], row["case"]): row for row in maps}
    point_rows = []
    for prefix, label in [("lookup-hit", "Single exact hit; 8 positions"), ("lookup-miss", "Single absent key; 4 positions"), ("insert-new", "Single insertion; 8 positions")]:
        result = [label]
        for impl in ("rsx-retained", "rsx-stable"):
            rows = [row for row in maps if row["implementation"] == impl and row["case"].startswith(prefix)]
            result.append(change(median(rows, "body_before"), median(rows, "body_after"), 1))
        for impl in ("mo-fast", "upstream-raw", "upstream-managed"):
            rows = [row for row in maps if row["implementation"] == impl and row["case"].startswith(prefix)]
            result.append(number(median(rows, "body_after"), 1))
        point_rows.append(result)
    pieces += [
        "## Map: 100,000 existing entries",
        "Each point call restores the populated snapshot. The following values are "
        "the median across the three-trial median for each sampled position. Insertion "
        "ends at 100,001 entries. The RSX/Motoko controls use wasm64; upstream controls "
        "retain their archived wasm32 artifacts.",
        table(["Operation", "Retained before → after", "Stable before → after", "mo:fast final", "Upstream raw final", "Upstream managed final"], point_rows),
    ]
    scan_cases = [
        ("seek-entries-32-quarter", "Seek quarter + consume 32 entries"),
        ("seek-entries-128-three-quarter", "Seek three-quarter + consume 128 entries"),
        ("seek-keys-128-three-quarter", "Seek three-quarter + consume 128 keys"),
        ("seek-entries-128-near-end", "Seek near end + consume available entries"),
        ("seek-entries-128-past-end", "Seek past end; empty result"),
        ("predicate-find-first", "Predicate find: first"),
        ("predicate-find-middle", "Predicate find: middle"),
        ("predicate-find-last", "Predicate find: last"),
        ("predicate-find-miss", "Predicate find: absent; full traversal"),
    ]
    rows = []
    for case, label in scan_cases:
        record = [label]
        for impl in ("rsx-retained", "rsx-stable"):
            row = index[impl, case]
            record.append(change(row["body_before"], row["body_after"]))
        record.append(number(index["mo-fast", case]["body_after"]))
        row = index["rsx-retained", case]
        record.append(f"{row['examined_rows']:,} / {row['returned_rows']:,}")
        rows.append(record)
    pieces += [
        "Search counters include descent, result collection and ordered checksum "
        "consumption of every returned key/value. Predicate find inspects keys in "
        "ascending order and consumes only its matching pair. Upstream's archived "
        "benchmark ABI does not expose these searches.",
        table(["Search", "Retained before → after", "Stable before → after", "mo:fast final", "Examined / returned"], rows),
    ]

    collections = comparison["collections"]["rows"]
    ci = {(row["implementation"], row["size"], row["operation"]): row for row in collections}
    for row in comparison["matched"]["rows"]:
        if row["kind"] == "map" and row["operation"] == "build" and row["implementation"].startswith("rsx-"):
            placement = row["implementation"].removeprefix("rsx-")
            ci[f"map-{placement}", row["size"], "build"] = {"unit": "entry", **row}
    kinds = sorted({"map"} | {row["implementation"].removesuffix("-retained") for row in collections if row["implementation"].endswith("-retained")})
    rows, memory, pools = [], [], []
    for kind in kinds:
        for size in (100, 10000, 100000):
            result = [kind, number(size)]
            footprint = [kind, number(size)]
            for placement in ("retained", "stable"):
                row = ci[f"{kind}-{placement}", size, "build"]
                result.append(change(row["body_before"] / row["operations"], row["body_after"] / row["operations"], 1))
                old, new = counters(row["memory_before"]), counters(row["memory_after"])
                footprint.append(f"{old['allocated_block_bytes']:,} → {new['allocated_block_bytes']:,}")
            result.append(row["unit"])
            rows.append(result)
            for placement in ("retained", "stable"):
                row = ci[f"{kind}-{placement}", size, "build"]
                mem = row["memory_after"]
                footprint.append(f"{int(mem['wasm_capacity_bytes']):,} / {int(mem['stable_capacity_bytes']):,}")
            memory.append(footprint)
            if kind in ("deque", "history-ring", "append-log"):
                record = [kind, number(size)]
                for placement in ("retained", "stable"):
                    row = ci[f"{kind}-{placement}", size, "build"]
                    stat = counters(row["memory_after"])
                    record.append(" / ".join(number(stat[key]) if key in stat else "N/A" for key in ("allocated_blocks", "private_slots", "private_slot_bytes", "pool_reserved_bytes")))
                pools.append(record)
    pieces += [
        "## All collection builds",
        "Body instructions per reported unit. Size means entries except Cell and "
        "Blob, where it means payload bytes. Cell build is one complete `set`, so "
        "its denominator is one; Blob build is divided by bytes written. Map rows "
        "come from the matched dense-key construction cohort.",
        table(["Structure", "Size", "Retained before → after / unit", "Stable before → after / unit", "Unit"], rows),
        "## Committed memory after construction",
        "All values are bytes. Allocated space includes physical headers and "
        "rounding. Capacity includes runtime and reservation. Neither is a "
        "transient peak or a measure of physical page faults. Full before/after "
        "capacity and resource counters remain in `comparison.json`.",
        table(["Structure", "Size", "Retained allocated before → after", "Stable allocated before → after", "Final retained Wasm / stable capacity", "Final stable Wasm / stable capacity"], memory),
        "Pool counters describe physical backing and logical live slots separately. "
        "Private-slot bytes are aligned live capacity; pool-reserved bytes include "
        "free capacity and overlap allocated bytes. Do not add these columns. "
        "The baseline did not expose pool counters; its missing values are N/A, "
        "not inferred zeroes.",
        table(["Structure", "Size", "Retained: physical blocks / live slots / slot bytes / pool reserved", "Stable: physical blocks / live slots / slot bytes / pool reserved"], pools),
    ]
    rows = []
    for kind in kinds:
        operations = sorted({row["operation"] for row in collections if row["implementation"] == kind + "-retained" and row["size"] == 100000 and row["operation"] != "build"})
        for operation in operations:
            row = ci[kind + "-retained", 100000, operation]
            record = [kind, operation, f"{row['operations']:,} {row['unit']}"]
            for placement in ("retained", "stable"):
                row = ci[f"{kind}-{placement}", 100000, operation]
                record.append(change(row["body_before"] / row["operations"], row["body_after"] / row["operations"], 1))
            rows.append(record)
    pieces += ["## Other operations at size 100,000", "Body instructions per reported operation/unit. These batches restore the same populated snapshot; all smaller-size cases remain in the complete machine-readable comparison.", table(["Structure", "Operation", "Batch / unit", "Retained before → after / unit", "Stable before → after / unit"], rows)]

    matched = comparison["matched"]["rows"]
    mi = {(row["kind"], row["implementation"], row["size"], row["operation"]): row for row in matched}
    rows = []
    for kind, operation in sorted({(row["kind"], row["operation"]) for row in matched if row["size"] == 100000}):
        mo = mi[kind, "mofast", 100000, operation]
        record = [kind, operation, number(mo["body_after"] / mo["operations"], 1)]
        for placement in ("retained", "stable"):
            row = mi[kind, f"rsx-{placement}", 100000, operation]
            record.extend([change(row["body_before"] / row["operations"], row["body_after"] / row["operations"], 1), f"{row['body_after'] / mo['body_after']:.2f}×"])
        rows.append(record)
    pieces += ["## Fresh matched mo:fast Map and Queue", "Body instructions per operation at 100,000 entries. Lower RSX/mo ratios are better. These fresh measurements use the same PocketIC server, persistent roots, deterministic traces and message boundaries. Repeated reads include their first access; snapshots do not promise cold host pages. Post-endpoint GC is outside the counters. This dense-key Map construction cohort differs from the focused spaced-key search cohort above.", table(["Structure", "Workload", "mo:fast / op", "Retained before → after / op", "RSX/mo", "Stable before → after / op", "RSX/mo"], rows)]
    matched_raw = json.loads(Path(comparison["matched"]["after"]).read_text())
    rows = []
    for kind in ("map", "queue"):
        for implementation in ("mofast", "rsx-retained", "rsx-stable"):
            samples = [sample for sample in matched_raw["samples"] if sample["kind"] == kind and sample["implementation"] == implementation and sample["size"] == 100000 and sample["operation"] == "build"]
            assert len(samples) == 3
            row = [kind, implementation]
            for key in ("wasm_capacity_bytes", "stable_capacity_bytes"):
                empty = statistics.median(int(sample["empty_memory"][key]) for sample in samples)
                full = statistics.median(int(sample["memory"][key]) for sample in samples)
                row.append(f"{empty:,} → {full:,} (+{full-empty:,})")
            rows.append(row)
    pieces += ["Committed capacity from those same 100,000-entry construction runs, in bytes. Empty capacity includes each runtime and its initial reservation; the delta is additional committed capacity. These counters do not expose Motoko live heap/GC occupancy or transient peaks and cannot establish live-memory efficiency.", table(["Structure", "Implementation", "Wasm empty → populated (increase)", "Stable empty → populated (increase)"], rows)]

    mixed = comparison["mixed"]["rows"]
    xi = {(row["placement"], row["work"], row["operations"]): row for row in mixed}
    rows = []
    for work, count in sorted({(row["work"], row["operations"]) for row in mixed}):
        record = [work, number(count)]
        for placement in ("retained", "stable"):
            row = xi[placement, work, count]
            record.append(change(row["body_before"], row["body_after"]))
        rows.append(record)
    pieces += ["## Mixed records with an 8 KiB dynamic neighbor", "Body instructions for the complete batch. The same ordinary bound-module app builds against both Stores. Fixed scalar reads/writes and duplicate child-handle assignment preserve the neighboring payload and sentinel. Separate lifecycle checks verify retaining a duplicated child and retirement after its last saved edge is removed.", table(["Operation", "Batch", "Retained before → after", "Stable before → after"], rows)]

    regressions = []
    for name in ("collections", "map", "matched", "mixed"):
        for row in comparison[name]["rows"]:
            if name in ("map", "matched") and not row["implementation"].startswith("rsx-"):
                continue
            if row["body_change_percent"] > 0.5:
                case = " / ".join(str(row[key]) for key in ("kind", "implementation", "placement", "size", "case", "operation", "work", "operations") if key in row)
                regressions.append((row["body_change_percent"], [name, case, number(row["body_before"]), number(row["body_after"]), f"{row['body_change_percent']:+.2f}%", f"{row['inner_change_percent']:+.2f}%"]))
    regressions.sort(reverse=True, key=lambda item: item[0])
    pieces += ["## Every body regression above 0.5%", "No regression is removed from the complete CSV/JSON. Inner-loop percentages use their own smaller intervals and can be larger than body percentages.", table(["Cohort", "Case", "Before body", "After body", "Body change", "Inner change"], [row for _, row in regressions]) if regressions else "None above 0.5%."]
    return "\n\n".join(pieces) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--comparison", type=Path, default=ROOT / "comparison.json")
    parser.add_argument("--out", type=Path, default=ROOT / "tables.md")
    parser.add_argument("--csv", type=Path, default=ROOT / "all-cases.csv")
    args = parser.parse_args()
    comparison = json.loads(args.comparison.read_text())
    for name, observations in (("map", 552), ("collections", 846), ("matched", 432), ("mixed", 36)):
        check_cohort(name, comparison[name], observations)
    assert not args.out.exists(), f"Refusing to overwrite {args.out}"
    csv_path = args.csv
    assert not csv_path.exists(), f"Refusing to overwrite {csv_path}"
    args.out.write_text(render(comparison))
    fields = ["cohort", "kind", "implementation", "placement", "size", "case", "operation", "work", "operations", "unit", "examined_rows", "returned_rows", "body_before", "body_after", "body_change_percent", "inner_before", "inner_after", "inner_change_percent"]
    with csv_path.open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=fields, extrasaction="ignore")
        writer.writeheader()
        for name in ("map", "collections", "matched", "mixed"):
            writer.writerows({"cohort": name, **row} for row in comparison[name]["rows"])
    print(args.out)
    print(csv_path)


if __name__ == "__main__":
    main()
