#!/usr/bin/env python3
"""Render measured native, locality and IC results without inferring IC tariffs."""
import argparse
import csv
import json
import os
import re
from pathlib import Path

if not __debug__:
    raise SystemExit("Run without Python optimization so evidence checks remain enabled.")

root = Path(__file__).resolve().parent.parent
repo = root.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("input", nargs="?", type=Path, default=repo / "research/archive/benchmarks/native-results")
parser.add_argument("--report", type=Path, default=repo / "research/archive/benchmarks/reports/native.md")
args = parser.parse_args()
results = args.input.resolve()
document = args.report.resolve()
native = results / "native"
archive = results / "before-locality-20261015T183237Z"
rows = list(csv.DictReader((native / "summary.csv").open()))
kernel = {row["workload"]: row for row in rows if row["backend"] == "kernel_vec_instrumented"}
assert len(rows) == 32, "expected the complete native matrix"
assert len({row["samples"] for row in rows}) == 1, "sample counts differ"
samples = int(rows[0]["samples"])
environment = (native / "environment.md").read_text()
warmups = int(re.search(r"Warmups per workload: (\d+)", environment).group(1))
manifests = [(native / name).read_bytes() for name in (
    "source-before-build.sha256", "source-after-build.sha256", "source-after-run.sha256")]
assert manifests[0] == manifests[1] == manifests[2], "source edits invalidate recorded build/run"
for metric in ("median_read_calls_per_op", "median_read_bytes_per_op", "median_write_calls_per_op", "median_write_bytes_per_op"):
    assert kernel["nested_control_blob_1024"][metric] == kernel["nested_control_blob_1048576"][metric], "payload independence changed"
old_rows = list(csv.DictReader((archive / "native/summary.csv").open()))
old = {row["workload"]: row for row in old_rows if row["backend"] == "kernel_vec_instrumented"}
for name, row in kernel.items():
    assert row["operations"] == old[name]["operations"], (name, "trace length changed")
    assert row["checksum"] == old[name]["checksum"], (name, "logical result changed")

selected = [
    ("map_get_1", "Singleton map get, fresh view"),
    ("map_get_1024", "1,024-entry map get, fresh view"),
    ("map_get_1024_same_view", "1,024-entry map get, shared view"),
    ("map_get_10000", "10,000-entry map get, fresh view"),
    ("map_insert_1024_per_tx", "Map insert, separate transaction"),
    ("map_replace_1024", "Map replace"),
    ("map_delete_1024", "Map delete"),
    ("deque_push_pop_1024", "Deque push/pop"),
    ("ring_push_1024_capacity128", "History-ring append/evict"),
    ("rtree_query_1024_points", "Complete paginated R-tree query"),
    ("map_create_retire_reclaim_256", "Complete eight-entry map lifetime"),
]
lines = [
    "# Historical V1 measurement report", "",
    "These measurements retain their recorded source and workload; they do not qualify the current SDK.", "",
    "These measurements exercise the namespaced-handle kernel and revised Map layout.",
    "They report the costs and tradeoffs of specific traces, not a production throughput",
    "promise or a general claim that V1 beats Motoko or other persistence libraries.", "",
    "Native/locality results retain their recorded source snapshots. Later module",
    "upgrade helpers, structural schemas, root catalogs and application examples",
    "are outside those matrices; current IC samples include the upgrade qualification",
    "probe. None of these timing tables benchmarks the upgrade helpers themselves.", "",
    "## Current native matrix", "",
    f"The matrix contains {len(rows)} rows, each with {warmups} discarded warmup(s) and",
    f"{samples} fresh-state samples. Times below are medians on the recorded native host.",
    "They include CountingMemory instrumentation and native transaction journals, but",
    "exclude setup and post-operation verification. Build inputs stayed unchanged",
    "during the recorded build/run. Requested bytes are not IC pages or instructions.",
    "The harness exercises low-level Store access to preserve the earlier logical",
    "trace; it does not charge the high-level Module catalog API used by app examples.", "",
    "See the [methodology](../../docs/benchmarks.md), [raw samples](native/samples.csv),",
    "[full summary](native/summary.csv), [environment/executable hash](native/environment.md)",
    "and [source fingerprints](native/source-after-run.sha256).", "",
    "| Workload | Median µs/useful operation | Read calls/op | Read bytes/op | Write bytes/op |",
    "| --- | ---: | ---: | ---: | ---: |",
]
for name, label in selected:
    row = kernel[name]
    lines.append(f"| {label} | {float(row['median_ns_per_op']) / 1000:.3f} | {float(row['median_read_calls_per_op']):.3f} | {float(row['median_read_bytes_per_op']):.3f} | {float(row['median_write_bytes_per_op']):.3f} |")
lines += [
    "", "A complete lifetime includes create, eight puts, retire and finished reclamation.",
    "Deque operations count both pushes and pops. R-tree operations are complete queries",
    "including all four-result continuation pages; exact returned membership is checked.", "",
    "## Change from the archived baseline", "",
    "The [previous report and data](before-locality-20261015T183237Z/README.md) are preserved",
    "with their original fingerprints. Logical operation counts and checksums match the",
    "new matrix. Several mechanisms changed together: image-qualified handles, Map key",
    "indices and packed value storage, and allocator placement. This comparison does",
    "not isolate any one change. Host timing can vary between runs; requested byte/call",
    "counts are deterministic for these traces. Regressions are shown alongside savings.", "",
    "| Workload | Before µs/op | Current µs/op | Before read B/op | Current read B/op | Before write B/op | Current write B/op |",
    "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
]
for name, label in selected:
    before, now = old[name], kernel[name]
    lines.append(f"| {label} | {float(before['median_ns_per_op'])/1000:.3f} | {float(now['median_ns_per_op'])/1000:.3f} | {float(before['median_read_bytes_per_op']):.3f} | {float(now['median_read_bytes_per_op']):.3f} | {float(before['median_write_bytes_per_op']):.3f} | {float(now['median_write_bytes_per_op']):.3f} |")
lines += [
    "", "A separate value fetch can reduce unrelated bytes while increasing lookups and",
    "validation work. Physical locality and lower copied-byte totals therefore do not",
    "by themselves imply lower native time or fewer IC instructions. Placement choices",
    "also have a capacity cost; the next table exposes that cost for equal logical data.", "",
    "| Shape | Before backing B | Current backing B | Before allocated B | Current allocated B | Current group-reserved B | Current groups |",
    "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
]
for name, label in [("many_maps_get_100x8", "100 maps × 8 entries"), ("one_map_get_800", "One map × 800 entries"),
                    ("many_maps_get_1000x8", "1,000 maps × 8 entries"), ("one_map_get_8000", "One map × 8,000 entries")]:
    before, now = old[name], kernel[name]
    lines.append(f"| {label} | {before['physical_bytes']} | {now['physical_bytes']} | {before['allocated_bytes']} | {now['allocated_bytes']} | {now['group_reserved_bytes']} | {now['allocation_groups']} |")
lines += [
    "", "Allocated bytes count live buddy blocks; group-reserved bytes include grouped",
    "live blocks and unused fragments. They overlap and must not be added. Backing",
    "capacity is a grow-only high-water mark. Direct supplied handles are used for",
    "the many-map lookup rows; an additional parent lookup is a separate cost.", "",
    "## Payload separation and reclamation", "",
]
control = kernel["nested_control_blob_1048576"]
churn = kernel["map_create_retire_reclaim_256"]
lines += [
    "Resolving a parent map's `(Cell<u64>, Blob)` handles and setting the scalar child",
    f"requests exactly {float(control['median_read_bytes_per_op']):g} read bytes and {float(control['median_write_bytes_per_op']):g} write bytes with either a 1 KiB or",
    "a 1 MiB blob. The timed operation requests none of the blob's contents. This",
    "validates the handle-based representation, not arbitrary field projection inside",
    "an opaque serialized record.", "",
    "After warming one complete map lifetime, 256 further create/populate/retire/reclaim",
    "cycles preserve allocated-block counts, allocated bytes, group counts/reservations",
    "and logical/physical high-water marks. Live and retired resource counts return to",
    f"zero; {int(churn['allocated_bytes']):,} allocated bytes remain for the reusable descriptor directory.",
    "Cleanup is included in the timed operation; no deferred cleanup debt is omitted.",
    "This eight-entry trace remains compact. Its zero group counts do not qualify",
    "promoted-tree group reclamation or fragmentation patterns.", "",
    "## Controlled locality comparison", "",
    "The [interleaved-map report](locality/REPORT.md) and [methodology](../locality.md)",
    "compare automatic placement with a diagnostic shared-allocation wrapper using",
    "the same revised Map representation. Three maps receive inserts in A/B/C order.",
    "This isolates placement more closely than the historical layout comparison above.", "",
]
locality_path = results / "locality/summary.csv"
if locality_path.exists():
    local = list(csv.DictReader(locality_path.open()))
    lookup = {(row["placement"], row["value_bytes"], row["workload"]): row for row in local}
    lines += [
        "| Placement | Value bytes | Contains: index B/op | Contains: payload B/op | Contains: distinct 4 KiB regions | Contains: distinct 64 KiB regions |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    for size in ("16", "1024"):
        for placement in ("shared", "affinity"):
            row = lookup[placement, size, "a_contains"]
            n = int(row["operations"])
            lines.append(f"| {placement} | {size} | {int(row['index_bytes'])/n:.1f} | {int(row['value_bytes_read'])/n:.1f} | {row['distinct_4k']} | {row['distinct_64k']} |")
    lines.append("")
lines += [
    "That harness checks no unrelated B/C collection content is read for A-only work,",
    "zero value payload bytes for misses/contains/key scans, and exactly the selected",
    "value bytes for hits. Index bytes are invariant between 16-byte and 1,024-byte",
    "values. Its aligned region unions are requested-address footprints, not IC faults,",
    "cache misses or charged pages. A smaller whole-trace union may coexist with more",
    "regions per operation; mixed-map access can have different tradeoffs. No timing",
    "speedup is inferred from these tracing measurements.", "",
    "## Matched IC samples", "",
]
ic_path = root / "tests/ic/measurements.json"
if ic_path.exists():
    ic = json.loads(ic_path.read_text())
    profile = ic.get("memory_profile", {}).get("profile", "see recorded configuration")
    lines += [
        "The [PocketIC harness](../../tests/ic/README.md) compares retained main-memory",
        "and public stable64 adapters using the same current kernel/map format and app",
        "API within that pair. The [recorded JSON](../../tests/ic/measurements.json)",
        "contains exact workload/configuration, compiler/server data and Wasm hashes.",
        f"The recorded retained profile is `{profile}`.",
        f"There are **{ic['repetitions']} measured execution(s) per workload**, without confidence intervals.",
        "Counters cover the entrypoint body, reopen and operation loop, excluding final",
        "reply/tail and possible post-return costs. They are not cycles or complete",
        "replicated execution charges.", "",
        "Current IC app operations include Module root validation/encoding, whereas the",
        "native matrix intentionally keeps its low-level kernel trace. Earlier IC runs",
        "also differ in layout and/or app access path, so historical counter changes do",
        "not isolate locality or memory width. Compare retained/stable64 within the",
        "current matched pair and consult each archived run's configuration.", "",
        "| Workload | Operations | Retained instructions/op | Stable64 instructions/op | Retained vs stable64 |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for sample in ic["samples"]:
        n = sample["operations"]
        change = 100 * (sample["retained_instructions"] / sample["stable64_instructions"] - 1)
        lines.append(f"| `{sample['workload']}` | {n} | {sample['retained_instructions']/n:,.1f} | {sample['stable64_instructions']/n:,.1f} | {change:+.2f}% |")
    before_upgrade = results / "before-structural-schemas-20261015/ic-measurements.json"
    if before_upgrade.exists() and "upgrade_qualification" in ic:
        previous = {sample["workload"]: sample for sample in json.loads(before_upgrade.read_text())["samples"]}
        changes = {"read": [], "insert": [], "update": []}
        for sample in ic["samples"]:
            prior = previous[sample["workload"]]
            assert sample["operations"] == prior["operations"]
            for backend in ("retained_instructions", "stable64_instructions"):
                if sample["workload"].startswith("bench_read"):
                    category = "read"
                else:
                    category = "insert" if sample["workload"] == "ordered_insert_empty_map" else "update"
                changes[category].append(100 * (sample[backend] / prior[backend] - 1))
        read_change = (
            "the rebuilt binary preserves all four read counters exactly."
            if all(value == 0 for value in changes["read"])
            else f"read counter changes range from {min(changes['read']):+.3f}% to {max(changes['read']):+.3f}%."
        )
        lines += [
            "", "Compared with the [pre-structural-schema IC snapshot](before-structural-schemas-20261015/README.md),",
            read_change + " Insert counter changes range from",
            f"{min(changes['insert']):+.3f}% to {max(changes['insert']):+.3f}%, and update counter changes range from",
            f"{min(changes['update']):+.3f}% to {max(changes['update']):+.3f}%. Operation traces remain the same, but root catalogs,",
            "structural record fingerprints and fixture attachment binding changed.",
            "The binary also includes a same-shape semantic-revision probe. This",
            "comparison establishes the measured difference, not its cause.", "",
        ]
    prior_ic_path = results / "ic-wasm64-before-locality-2026-10-15.json"
    if prior_ic_path.exists():
        prior_ic = json.loads(prior_ic_path.read_text())
        prior_samples = {sample["workload"]: sample for sample in prior_ic["samples"]}
        lines += [
            "", "Read counters regressed relative to the [archived Wasm64 run](ic-wasm64-before-locality-2026-10-15.json).",
            "The following retained-backend comparison makes that regression explicit;",
            "Module access, identities, Map representation and placement changed together,",
            "so it does not attribute the increase to one feature.", "",
            "| Read workload | Archived retained instructions/op | Current retained instructions/op | Change |",
            "| --- | ---: | ---: | ---: |",
        ]
        for sample in ic["samples"]:
            if sample["workload"] not in ("bench_read_hot", "bench_read_varied"):
                continue
            before = prior_samples[sample["workload"]]
            old_per_op = before["retained_instructions"] / before["operations"]
            current_per_op = sample["retained_instructions"] / sample["operations"]
            change = 100 * (current_per_op / old_per_op - 1)
            lines.append(f"| `{sample['workload']}` | {old_per_op:,.1f} | {current_per_op:,.1f} | {change:+.2f}% |")
    lines += [
        "", "These paired values describe this encoded layout and checked byte-access API.",
        "They do not measure a future direct-field retained representation and cannot",
        "establish that every collection or workload should use one backend.", "",
    ]
else:
    lines += ["No completed IC sample file was present when this report was rendered.", ""]
lines += [
    "## Remaining costs and scope", "",
    "- The explicit 16,384-byte blob chunks in the native stress case need the next",
    "  32 KiB buddy class once the 96-byte block header is included. `Blob::new`",
    "  defaults to 16,000-byte chunks fitting a 16 KiB block; stress-case allocation",
    "  numbers therefore do not describe that default.",
    "- Metadata checks, extra value lookups, codecs, retention and transaction journals",
    "  remain measurable costs. Separate index/value storage is not free.",
    "- A group's unused reservation can preserve locality for future work but retains",
    "  capacity until trimming/reclamation. Small-map and large-map policies should",
    "  remain justified by both footprint and execution measurements.",
    "- Native std::BTreeMap lacks persistent identity, schema, rollback and ownership",
    "  obligations. Its rows are a nonpersistent reference, not an IC backend comparison.",
    "- Adversarial keys/spatial distributions, fragmentation, complex sharing, migration",
    "  under load, actual dirty regions, peak heap and complete execution costs need",
    "  broader qualification. This suite does not benchmark Motoko/mo:fast or",
    "  ic-stable-structures.", "",
]
def link(match):
    original = (root / "benchmarks/results" / match.group(1)).resolve()
    if original.is_relative_to(root / "benchmarks/results"):
        target = results / original.relative_to(root / "benchmarks/results")
    elif original.is_relative_to(root / "benchmarks"):
        target = repo / "research/archive/benchmarks/native-guides" / original.relative_to(root / "benchmarks")
    elif original.is_relative_to(root / "docs"):
        target = repo / "docs" / original.relative_to(root / "docs")
    else:
        target = original
    return Path(os.path.relpath(target, document.parent)).as_posix()

text = re.sub(r"(?<=\]\()([^\n)]+)(?=\))", link, "\n".join(lines))
document.parent.mkdir(parents=True, exist_ok=True)
document.write_text(text)
print(document)
