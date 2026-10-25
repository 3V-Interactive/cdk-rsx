#!/usr/bin/env python3
"""Render the focused hybrid report from a complete, fingerprinted run."""
import argparse
import csv
import os
import re
from pathlib import Path

repo = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("input", nargs="?", type=Path, default=repo / "research/archive/benchmarks/native-results/hybrid")
parser.add_argument("--report", type=Path, default=repo / "research/archive/benchmarks/reports/hybrid.md")
args = parser.parse_args()
output = args.input.resolve()
document = args.report.resolve()
rows = list(csv.DictReader((output / "summary.csv").open()))
opened = list(csv.DictReader((output / "open.csv").open()))
assert [row["workload"] for row in rows] == [
    "retained_get", "stable_get", "retained_replace", "stable_replace"
]
assert [row["stage"] for row in opened] == ["kernel_open", "root_open"]
entries = int(rows[0]["entries_per_map"])
operations = int(rows[0]["operations"])
assert all(int(row["entries_per_map"]) == entries and int(row["operations"]) == operations for row in rows)

report = f"""# Historical hybrid routing measurements

These measurements retain their recorded source and workload; they do not qualify
the current SDK. The original benchmark executable was retired.
The original runner staged a complete run, hashed the executable, recorded its
environment, rejected source changes during build or execution, and only then
published the result. All three source fingerprints match.

One `Store<HybridMemory<CountingMemory<VecMemory>, CountingMemory<VecMemory>>>`
provides independent physical meters. Setup alternates insertion into retained
and stable maps, each containing {entries:,} `u64` keys and values. Both memories
reopen before measurement and map handles are recovered from the retained root.
Each row performs {operations:,} deterministic varied-key operations through fresh
kernel read/transaction scopes. The cases share the graph; lookups run before
replacements. Measured operations use recovered handles directly, excluding
per-operation root decoding, kernel opening and the IC host adapter.

Counts include successful requested backing reads/writes, allocator metadata and
rollback journal reads. They are **not distinct bytes, IC instructions, physical
page faults or replica I/O**. Native elapsed times include instrumentation and
assertions. These are diagnostic single samples, not a statistical comparison
between IC storage modes.

| Workload | Retained bytes read | Stable bytes read | Retained bytes written | Stable bytes written | Native elapsed ms |
| --- | ---: | ---: | ---: | ---: | ---: |
"""
for row in rows:
    columns = [f'`{row["workload"]}`']
    columns.extend(f'{int(row[name]):,}' for name in (
        "retained_read_bytes", "stable_read_bytes", "retained_write_bytes", "stable_write_bytes"
    ))
    columns.append(f'{int(row["elapsed_ns"]) / 1_000_000:.3f}')
    report += "| " + " | ".join(columns) + " |\n"
report += """
Retained lookup and replacement make **zero stable backing calls after opening**.
Stable operations access their stable collection bytes and shared retained
metadata. Placement is checked explicitly rather than inferred from counters.
Both lookup workloads perform zero writes and zero growth. Opening traffic is
separately measured in [open.csv](open.csv):

| Stage | Retained reads | Retained requested bytes | Stable reads | Stable requested bytes |
| --- | ---: | ---: | ---: | ---: |
"""
for row in opened:
    report += "| " + " | ".join([f'`{row["stage"]}`'] + [
        f'{int(row[field]):,}' for field in (
            "retained_reads", "retained_read_bytes", "stable_reads", "stable_read_bytes"
        )
    ]) + " |\n"
report += """
Untimed checks recover stable Cell handles from retained Maps and retained Cell
handles from stable Maps, check saved placement and pin counts, mutate both,
reopen, and verify the resulting values. Every changed and unchanged key is
checked against an independent oracle, including the opposite map. These checks
are outside measured counter snapshots.

Artifacts: [summary.csv](summary.csv), [open.csv](open.csv),
[environment](environment.md), [executable hash](executable.sha256), and the
three `source-*.sha256` manifests. The [scaling suite](../scaling/README.md)
separately measures fresh kernel/root binding and larger resource populations.
Earlier native and locality matrices remain historical results.
"""
text = re.sub(r"(?<=\]\()([^\n)]+)(?=\))", lambda match: Path(os.path.relpath(output / match.group(1), document.parent)).as_posix(), report)
document.parent.mkdir(parents=True, exist_ok=True)
document.write_text(text)
print(document)
