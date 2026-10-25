#!/usr/bin/env python3
"""Render deterministic requested-byte/region diagnostics; never infer IC faults."""
import argparse
import csv
import os
import re
from pathlib import Path

if not __debug__:
    raise SystemExit("Run without Python optimization so measurement assertions remain enabled.")

repo = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("input", nargs="?", type=Path, default=repo / "research/archive/benchmarks/native-results/locality")
parser.add_argument("--report", type=Path, default=repo / "research/archive/benchmarks/reports/locality.md")
args = parser.parse_args()
root = args.input.resolve()
document = args.report.resolve()
rows = list(csv.DictReader((root / "summary.csv").open()))
assert len(rows) == 20, "expected the complete 20-row locality matrix"
lookup = {(row["placement"], row["value_bytes"], row["workload"]): row for row in rows}
assert set(lookup) == {(placement,size,workload) for placement in ("shared","affinity") for size in ("16","1024") for workload in ("a_get_hit","a_get_miss","a_contains","mixed_get_hit","a_keys")}
for row in rows:
    assert int(row["unrelated_map_bytes"]) == 0
    if row["workload"] in ("a_get_miss", "a_contains", "a_keys"):
        assert int(row["value_bytes_read"]) == 0
    else:
        assert int(row["value_bytes_read"]) == int(row["value_bytes"]) * int(row["operations"])
for (placement, size, workload), row in lookup.items():
    small = lookup[placement, "16", workload]
    assert row["index_bytes"] == small["index_bytes"], (placement, size, workload)
    assert row["index_reads"] == small["index_reads"]
    assert row["checksum"] == small["checksum"]
    assert row["checksum"] == lookup["shared", size, workload]["checksum"]

lines = [
    "# Historical interleaved map locality diagnostics", "",
    "These measurements retain their recorded source and workload; they do not qualify the current SDK.", "",
    "Three maps receive inserts in repeating A/B/C order. Each map has "
    f"{rows[0]['entries_per_map']} distinct even keys. Values are either 16 or 1,024 encoded bytes. "
    "The deterministic lookup trace uses the same keys in both cases. Missing keys are the intervening odd keys.", "",
    "`affinity` is the public allocator path. `shared` is a diagnostic StoreWrite wrapper that creates the same "
    "groups but directs `alloc_in` to the global shared allocator. Both use the same split Map layout; this "
    "does not compare with the older inline-value implementation.", "",
    "The assertions checked every hit's complete value, every miss, every key in the full scan, and zero "
    "collection bytes from another map. Each hit fetched exactly one selected payload allocation and exactly "
    "the encoded value bytes. Misses, contains checks and key scans fetched zero value payload bytes. "
    "Index byte requests and checksums were equal for 16-byte and 1,024-byte values.", "",
    "## Requested bytes and address regions", "",
    "Counts below are backing Memory::read requests. Metadata includes descriptor and allocation validation. "
    "Index and value counts identify collection-content reads after those checks. Distinct regions are the "
    "union of touched byte ranges during the complete workload; category regions can overlap and must not "
    "be added. `4K/op` sums distinct regions per operation then divides by operation count.", "",
    "| Placement | Value bytes | Workload | Ops | Metadata B/op | Index B/op | Value B/op | Distinct 4K | Distinct 64K | 4K/op |",
    "|---|---:|---|---:|---:|---:|---:|---:|---:|---:|",
]
for row in rows:
    ops = int(row["operations"])
    avg = lambda field: f"{int(row[field])/ops:.2f}"
    lines.append(f"| {row['placement']} | {row['value_bytes']} | {row['workload']} | {ops} | "
                 f"{avg('metadata_bytes')} | {avg('index_bytes')} | {avg('value_bytes_read')} | "
                 f"{row['distinct_4k']} | {row['distinct_64k']} | {avg('sum_operation_4k')} |")
allocations = list(csv.DictReader((root / "allocation.csv").open()))
lines += ["", "## Allocation after setup", "",
    "Group-reserved bytes include space kept for future allocations in the same group. Values below are "
    "committed allocator statistics after all setup inserts; they are not additional read traffic. "
    "Reservation includes live grouped allocations as well as unused fragments; do not add it to allocated bytes.", "",
    "| Placement | Value bytes | Backing bytes | Allocated bytes | Group-reserved bytes | Groups |",
    "|---|---:|---:|---:|---:|---:|",
]
for row in allocations:
    lines.append(f"| {row['placement']} | {row['value_bytes']} | {row['physical_bytes']} | "
                 f"{row['allocated_bytes']} | {row['group_reserved_bytes']} | {row['allocation_groups']} |")
lines += ["", "## Scope and reproduction", "",
    "These measurements do **not** count IC faults, disk reads, CPU cache misses, instructions, or cycles. "
    "Both retained and stable backends use this logical allocation layout, but their physical access costs "
    "must be measured on the IC separately. Tracing intentionally adds native bookkeeping, so no wall-time "
    "speedup is claimed. Each lookup uses a fresh read view; the full key scan uses one view and its cursor. "
    "Region overlap can be beneficial for mixed-map access and does not by itself prove a slowdown.", "",
    "Setup transactions and reopening are excluded. Group reservation is reported separately in `allocation.csv`. "
    "A growing group may retain empty fragments until explicit trimming/reclamation; reservation is a cost, "
    "not free locality.", "",
    "The original benchmark executable was retired. [CSV rows](summary.csv), [allocation rows](allocation.csv), "
    "[environment](environment.md), source fingerprints before/after build and measurement, and the copied "
    "executable hash retain the recorded source scope.", "",
]
text = re.sub(r"(?<=\]\()([^\n)]+)(?=\))", lambda match: Path(os.path.relpath(root / match.group(1), document.parent)).as_posix(), "\n".join(lines))
document.parent.mkdir(parents=True, exist_ok=True)
document.write_text(text)
print(document)
