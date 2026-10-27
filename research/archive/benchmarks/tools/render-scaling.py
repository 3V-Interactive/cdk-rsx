#!/usr/bin/env python3
"""Render the native scalability report from one completed full suite."""
import argparse
import csv
import os
import re
from pathlib import Path

repo = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("input", nargs="?", type=Path, default=repo / "research/archive/benchmarks/native-results/scaling")
parser.add_argument("--report", type=Path, default=repo / "research/archive/benchmarks/reports/scaling.md")
args = parser.parse_args()
output = args.input.resolve()
document = args.report.resolve()
rows = list(csv.DictReader((output / "summary.csv").open()))


def row(workload, scale):
    matches = [value for value in rows if value["workload"] == workload and int(value["scale"]) == scale]
    assert len(matches) == 1, (workload, scale)
    return matches[0]


def total(value, field):
    return int(value["retained_" + field]) + int(value["stable_" + field])


def table(headers, values):
    result = "| " + " | ".join(headers) + " |\n"
    result += "| " + " | ".join("---" for _ in headers) + " |\n"
    result += "".join("| " + " | ".join(str(cell) for cell in value) + " |\n" for value in values)
    return result + "\n"


report = """# Historical native scalability qualification

These measurements retain their recorded source and workload; they do not qualify the current SDK.

This report comes from the complete `run-scaling.sh` suite. Every case completed
its invariant assertions. These are requested backing-operation counts from two
instrumented native VecMemory stores, including allocator and rollback-journal
traffic. They are **not IC instructions, stable-memory syscall timings, physical
page faults, or a platform-capacity qualification**. Each case has one execution;
elapsed time in the CSV is diagnostic, not a statistical timing comparison.

See [methodology and assertions](../../scaling.md), [raw rows](summary.csv),
[environment](environment.md), [executable hash](executable.sha256), and
[build inputs](source-before-build.sha256). The build/run source lists must match.

## Opening and descriptor scale

The root catalog was deliberately created after all filler resources. The
many-owner case creates one retirement queue per resource. `root_open` includes
root binding and reading its scalar record, separately from kernel opening.

"""
values = []
for scale in [0, 64, 1024, 8192, 70000]:
    opened = row("open_retired_many_owners", scale)
    root = row("root_open_retired_many_owners", scale)
    values.append([f"{scale:,}", total(opened, "reads"), total(opened, "read_bytes"), total(root, "reads"), total(root, "read_bytes")])
report += table(["Retired resources / owners", "Store reads", "Store requested bytes", "Root reads", "Root requested bytes"], values)
report += """The live-resource and single-owner retirement cases enforce identical kernel
opening counters at the same scales. Root lookup has bounded directory/index
work; it does not scan intervening descriptors. A 70,000-resource image crosses
the former 65,536-descriptor cap, but does not test the full platform memory limit.

## Populated-child attachment and unchanged references

Raw attachment uses the unknown-rank plugin path and a shallow pinned parent;
the benchmark also asserts that a real cycle is rejected and rolled back. Typed
attachment inserts a saved stable ModuleRef into a live parent's Map. Its stable
payload is not read. Counts include transaction writes and allocator work.

"""
values = []
for scale in [0, 64, 1024, 8192]:
    raw = row("attach_populated_child", scale)
    typed = row("typed_attach_module", scale)
    scalar = row("scalar_with_unchanged_child", scale)
    values.append([f"{scale:,}", total(raw, "read_bytes"), total(typed, "read_bytes"), total(scalar, "read_bytes"), scalar["stable_reads"]])
report += table(["Child descendants", "Raw attach read bytes", "Typed attach read bytes", "64 scalar edits read bytes", "Scalar stable reads"], values)
report += """Attachment costs do not grow with the child's descendants. Raw unknown-rank
graphs still have a bounded ancestor-cycle check; arbitrary deep/wide ancestry is
not covered by this shallow-parent workload. Scalar edits preserve the unchanged
child's pin and persisted values. Their measured range excludes final checks.

## Point lookups with direct descriptor locations

Every fresh lookup reopens the kernel and root, reads a Map entry and follows its
Cell handle. Cells alternate retained/stable placement. The batched case opens
once and resolves the same 256 varied keys through one read view. Both verify
the same independent value oracle and make no writes.

"""
values = []
for scale in [1024, 8192, 70000]:
    fresh = row("fresh_view_lookup", scale)
    batch = row("batched_view_lookup", scale)
    n = int(fresh["operations"])
    values.append([f"{scale:,}", f"{total(fresh, 'reads') / n:.1f}", f"{total(fresh, 'read_bytes') / n:.1f}", f"{total(batch, 'reads') / n:.1f}", f"{total(batch, 'read_bytes') / n:.1f}"])
report += table(["Cells", "Fresh reads / key", "Fresh bytes / key", "Batched reads / key", "Batched bytes / key"], values)
report += """This reports the real metadata cost of point access, rather than implying a
constant-size kernel anchor makes complete lookups free. Descriptor locations
resolve directly. Bounded metadata caching helps a batch; collection tree depth,
owner/kind indexes and cache misses still cost reads.

The suite also interleaves writes to 16 maps, eight in each tier, then checks
4,096 reads per tier covering 512 distinct keys per 1,024-entry map. Retained-only searches make
zero stable calls; the stable cases read their payload backing. Setup writes are
outside those lookup counters.

## Bounded recursive disposal

The disposal request is measured separately from reclaiming. Every reclaim turn
reopens and has an eight-work-unit allowance. The worst row is one actual whole
turn selected by combined requested read bytes, not a synthetic sum of maxima.
An externally shared child stays readable after its parent's disposal; removing
the last alias finishes the pending disposal and all requested resources vanish.

"""
values = []
for scale in [0, 64, 1024, 8192]:
    request = row("dispose_request", scale)
    whole = row("dispose_reclaim_total", scale)
    worst = row("dispose_reclaim_worst_read", scale)
    values.append([f"{scale:,}", total(request, "read_bytes"), whole["operations"], total(worst, "read_bytes"), total(worst, "write_bytes")])
report += table(["Descendants", "Request read bytes", "Reclaim turns", "Worst turn read bytes", "That turn write bytes"], values)
report += """Bounded work units still include owner-index and edge-index traversal. Worst-turn
byte traffic increases with path depth; the allowance is not an IC instruction
limit. The total number of turns grows with the graph being disposed.

## Dynamic recursive upgrades

Each unique child appears twice in the root map and contains a separately placed
grandchild module plus a four-entry nested map. Modules alternate placement, with
nested maps in the opposite tier. Every turn reopens. The converted graph retains
one replacement per shared child, correct recursive values and original placement;
source handles become stale and final live-resource count returns to baseline.

"""
values = []
for scale in [16, 128, 1024]:
    copy = row("dynamic_upgrade_copy_total", scale)
    worst = row("dynamic_upgrade_copy_worst_read", scale)
    items = row("dynamic_upgrade_max_charged_items", scale)
    byte_budget = row("dynamic_upgrade_max_charged_bytes", scale)
    values.append([f"{scale:,}", copy["operations"], copy["checksum"], total(worst, "read_bytes"), items["checksum"], byte_budget["checksum"]])
report += table(["Unique children", "Copy turns", "Charged copy items", "Worst copy read bytes", "Max turn charged items", "Max turn charged bytes"], values)
report += f"""All {len(rows)} saved rows belong to completed workload assertions. Copy work is
scheduled with a 16-item / 64-KiB logical allowance. The measured requested bytes
include metadata, allocator and journal access, so they can be much larger than
charged encoded-item bytes. The CSV separately records activation, cleanup,
reclamation and actual worst read/write turns. Converter code may replay; the
assertions concern durable replacement identity and values, not Rust invocation
counts. Native completion does not establish an IC instruction ceiling or prove
arbitrarily expensive application constructors fit one message.
"""
def link(match):
    target = (repo / "research/archive/benchmarks/native-guides/scaling.md"
              if match.group(1) == "../../scaling.md" else output / match.group(1))
    return Path(os.path.relpath(target, document.parent)).as_posix()

text = re.sub(r"(?<=\]\()([^\n)]+)(?=\))", link, report)
document.parent.mkdir(parents=True, exist_ok=True)
document.write_text(text)
print(document)
