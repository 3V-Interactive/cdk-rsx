#!/usr/bin/env python3
"""Publish absolute measurements from the frozen expanded 13-family suite.

The accepted 014045 pin is lineage only: changed runner/fixture means no numeric
before/after path. Historical comparison helpers and evidence remain untouched.
No measurements or builds; both commands write only a new output destination.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import os
from pathlib import Path
import re
import statistics

from validate_suite import NEW_KINDS, ROOT, load_suite, require, sha

PIN_SHA = "ea8a591e549f72aacad151d37d788df8c9071b5bc9d5e1510aa36a2b8550dbef"
METRICS = ("instructions", "loop_instructions")
IDENTITY = ("kind", "placement", "size", "operation")


def local(path):
    path = Path(path).resolve()
    require(path.is_relative_to(ROOT) and path.is_file(), f"missing repository-local input: {path}")
    return path


def read(path):
    return json.loads(local(path).read_text())


def record(path):
    path = local(path)
    return {"path": str(path.relative_to(ROOT)), "sha256": sha(path), "bytes": path.stat().st_size}


def records(paths):
    return [record(path) for path in sorted({local(path) for path in paths})]


def lineage(path):
    path = local(path)
    require(sha(path) == PIN_SHA, "lineage metadata is not the reviewed new-collections pin")
    saved = read(path)
    for name, digest in saved["inputs"].items():
        require(sha(local(ROOT / name)) == digest, "pinned historical input changed: " + name)
    return saved


def stats(values):
    require(values and all(type(v) is int and v >= 0 for v in values), "expected nonnegative integer measurements")
    return {"median": statistics.median(values), "min": min(values), "max": max(values), "spread": max(values) - min(values)}


def instruction_rows(groups):
    rows = []
    for key, samples in sorted(groups.items()):
        first = samples[0]
        row = dict(zip(IDENTITY, key), trials=len(samples))
        for name in ("operations", "unit", "messages", "methods"):
            require(all(s[name] == first[name] for s in samples), f"trial workload varies: {key}")
            row[name] = ";".join(first[name]) if name == "methods" else first[name]
        for metric in METRICS:
            row.update({metric + "_" + name: value for name, value in stats([s[metric] for s in samples]).items()})
        rows.append(row)
    return rows


def flatten(snapshot):
    result = {"capacity." + name: snapshot[name] for name in ("wasm_capacity_bytes", "stable_capacity_bytes", "total_capacity_bytes")}
    counters = snapshot["state"]["counters"]
    require(len(dict(counters)) == len(counters), "duplicate memory counter")
    result.update({"counter." + name: value for name, value in counters})
    result["state.entries"] = snapshot["state"]["entries"]
    require(all(value is None or type(value) is int and value >= 0 for value in result.values()), "invalid memory value")
    return result


def memory_stats(snapshots, metric):
    values = [flatten(s).get(metric) for s in snapshots]
    available = all(value is not None for value in values)
    require(available or all(value is None for value in values), "memory availability varies across trials")
    return {"available": available, "median": statistics.median(values) if available else None,
            "min": min(values) if available else None, "max": max(values) if available else None,
            "repeated": all(value == values[0] for value in values)}


def memory_rows(groups, *, populations):
    rows = []
    for key, samples in sorted(groups.items()):
        if populations and key[3] != "populate":
            continue
        for when in (("memory_after",) if populations else ("memory_before", "memory_after")):
            snapshots = [s[when] for s in samples]
            metrics = set().union(*(flatten(s).keys() for s in snapshots))
            for metric in sorted(metrics):
                rows.append(dict(zip(IDENTITY, key), snapshot=when, metric=metric, trials=len(snapshots),
                                 **memory_stats(snapshots, metric)))
    return rows


def csv_text(rows):
    require(rows, "empty result table")
    stream = io.StringIO(newline="")
    fields = list(dict.fromkeys(name for row in rows for name in row))
    writer = csv.DictWriter(stream, fields, lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue()


def analyze(baseline_metadata, candidate):
    history = lineage(baseline_metadata)
    candidate = local(candidate)
    data, groups, _, evidence = load_suite(candidate, NEW_KINDS)
    instructions = instruction_rows(groups)
    population = memory_rows(groups, populations=True)
    memory = memory_rows(groups, populations=False)
    paths = evidence + [Path(__file__), Path(__file__).with_name("validate_suite.py"), baseline_metadata]
    tables = {"instructions.csv": instructions, "population-memory.csv": population, "operation-memory.csv": memory}
    summary = {"schema_version": 1, "scope": "absolute-only expanded suite; no before/after comparison",
               "status": "validated full suite; acceptance is an owner decision",
               "historical_lineage": {"commit": history["baseline_commit"], "api": record(ROOT / history["baseline_api"]), "metadata": record(baseline_metadata)},
               "candidate": record(candidate), "cases": len(groups), "samples": len(data["samples"]),
               "trials": data["trials"], "kinds": sorted(data["kinds"]), "sizes": data["sizes"], "placements": data["placements"],
               "exact_counter_repetition": all(r[m + "_spread"] == 0 for r in instructions for m in METRICS),
               "exact_population_memory_repetition": all(r["repeated"] for r in population),
               "workload": data["workload"], "metric": data["metric"], "memory_metric": data["memory_metric"],
               "inputs": records(paths), "tables": {}}
    encoded = {name: csv_text(rows).encode() for name, rows in tables.items()}
    for name, content in encoded.items():
        summary["tables"][name] = {"sha256": hashlib.sha256(content).hexdigest(), "rows": len(tables[name])}
    return summary, encoded


def summarize(args):
    summary, encoded = analyze(args.baseline_metadata, args.candidate)
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "summary output must be a new repository directory")
    output.mkdir(parents=True)
    for name, content in encoded.items():
        (output / name).write_bytes(content)
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    return summary


def number(value):
    if value is None or value == "":
        return "unavailable"
    value = float(value)
    return f"{value:,.0f}" if value.is_integer() else f"{value:,.3f}".rstrip("0").rstrip(".")


def load_summary(directory):
    summary = read(directory / "summary.json")
    require(summary["historical_lineage"]["metadata"]["sha256"] == PIN_SHA, "summary uses another lineage pin")
    for saved in summary["inputs"] + [summary["candidate"], summary["historical_lineage"]["api"]]:
        require(record(ROOT / saved["path"]) == saved, "summary input changed: " + saved["path"])
    rebuilt, encoded = analyze(ROOT / summary["historical_lineage"]["metadata"]["path"], ROOT / summary["candidate"]["path"])
    require(rebuilt == summary, "summary no longer matches verified raw suite")
    tables = {}
    for name, content in encoded.items():
        path = local(directory / name)
        require(path.read_bytes() == content, "CSV arithmetic differs from verified raw suite: " + name)
        with path.open(newline="") as stream:
            tables[name] = list(csv.DictReader(stream))
    return summary, tables


def labeled(value):
    label, sep, path = value.partition("=")
    require(label and sep and path, "expected LABEL=PATH")
    return label, local(path)


def render(args):
    summary, tables = load_summary(args.summary)
    full_report, decision = local(args.full_report), local(args.decision_record)
    raw_links = re.findall(r"\[api\.json\.gz\]\(([^)]+)\)", full_report.read_text())
    require(any((full_report.parent / target).resolve() == (ROOT / summary["candidate"]["path"]).resolve() for target in raw_links), "full report does not link exact candidate gzip raw")
    qualifications = [labeled(value) for value in args.qualification]
    require({"native", "ic"} <= {label for label, _ in qualifications}, "native and IC qualification links are required")
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "report output must be a new repository Markdown file")
    def link(path, label=None):
        return f"[{label or path.name}]({os.path.relpath(path, output.parent)})"
    def table(headers, rows):
        lines.extend(["", "| " + " | ".join(headers) + " |", "|" + "|".join("---" for _ in headers) + "|"])
        lines.extend("| " + " | ".join(str(v).replace("|", "\\|") for v in row) + " |" for row in rows)
    history = summary["historical_lineage"]
    lines = ["# Expanded collection benchmark measurements", "",
             f"The frozen catalog contains **{summary['cases']:,} cases / {summary['samples']:,} samples**, across {len(summary['kinds'])} families, both placements and three sizes, with {summary['trials']} trials. All instruction and memory measurements below are **absolute results**.", "",
             "The runner and fixture changed for this expanded suite. There is no nine-family before/after percentage or optimization claim here. Accepted `014045` at `" + history["commit"] + "` is retained only as " + link(ROOT / history["metadata"]["path"], "historical lineage") + "; its matched optimization report remains unchanged. No historical baseline is invented for the four new families.", "",
             "Acceptance and qualification are recorded in " + link(decision, "the integration decision") + ". " + link(full_report, "Canonical full suite report") + ".", "",
             summary["metric"], "", summary["memory_metric"], "",
             "Read operations execute with immutable Store access inside an update, not as query calls. Body includes scope entry/exit; inner excludes it. Neither includes Candid or host oracle costs, and neither is a whole IC-call cost. Multi-message rows sum bounded calls; batch totals are not single-operation costs.", "",
             "RTree paged loops run inside one update with an in-memory cursor. They do not measure decoded client pagination across messages, which readmits cursor frames.", "",
             "Counting collections encode `Some(u64)` as a numeric `State.entries`. Bloom uses null because exact cardinality is unavailable; no count is inferred or replaced with zero. Cell and Blob sizes are bytes; Bloom sizes are configured capacities; other sizes denote entries unless the row states otherwise.", "",
             "Instruction counters " + ("repeat exactly" if summary["exact_counter_repetition"] else "have recorded variation") + "; population memory " + ("repeats exactly" if summary["exact_population_memory_repetition"] else "has recorded variation") + " across trials. Min/max/spread remain in CSV."]
    for field in ("new_collection_trace", "radix_auxiliary_trace", "hash_split_probe", "bloom_size_unit"):
        lines.extend(["", summary["workload"][field] + "."])
    lines.extend(["", "## Every measured operation", "", link(args.summary / "instructions.csv", "All instruction statistics") + "; " + link(args.summary / "operation-memory.csv", "every operation's committed before/after memory") + ". Different collection traces are not an algorithm comparison. Bloom false-positive observations and exact output oracles remain in the canonical full report/raw; membership positives are not an exact count."])
    table(["Collection / placement", "Size", "Operation", "Operations / unit", "Messages", "Body median", "Inner median"],
          [[r["kind"] + " / " + r["placement"], number(r["size"]), r["operation"], number(r["operations"]) + " / " + r["unit"], r["messages"], number(r["instructions_median"]), number(r["loop_instructions_median"])] for r in tables["instructions.csv"]])
    lines.extend(["", "## Population memory", "", "Absolute committed medians after population. Store allocation overlaps IC capacity, so these columns must not be summed. Unavailable values remain explicit. " + link(args.summary / "population-memory.csv", "Every population metric and trial min/max") + "."])
    memory = {(r["kind"], r["placement"], int(r["size"]), r["metric"]): r for r in tables["population-memory.csv"]}
    def memory_value(key, metric):
        row = memory.get((*key, metric))
        return number(row["median"]) if row else "unavailable"
    table(["Collection / placement", "Size", "Entries", "Allocated Store bytes", "Wasm capacity bytes", "Stable capacity bytes"],
          [[k[0] + " / " + k[1], number(k[2]), *[memory_value(k, m) for m in ("state.entries", "counter.allocated_block_bytes", "capacity.wasm_capacity_bytes", "capacity.stable_capacity_bytes")]] for k in sorted({key[:3] for key in memory})])
    lines.extend(["", "## Qualification and exact inputs", ""])
    for label, path in qualifications:
        lines.append("- " + label + ": " + link(path))
    inputs = {saved["path"]: saved for saved in summary["inputs"]}
    inputs[history["api"]["path"]] = history["api"]
    for path in [args.summary / "summary.json", full_report, decision, *[p for _, p in qualifications], Path(__file__), *[args.summary / name for name in summary["tables"]]]:
        saved = record(path)
        inputs[saved["path"]] = saved
    lines.extend(["", "Raw `.json.gz` hashes identify the exact compressed artifact. The source ledger separately preserves original input bytes and archived gzip bytes; no redundant uncompressed merged raw is created. Archived coverage verifies executable declarations/catalogs. Exclusion prose omitted from source archives is attested by its original publication receipt, not requalified against mutable documentation."])
    table(["Input", "SHA-256"], [[link(ROOT / name, name), "`" + saved["sha256"] + "`"] for name, saved in sorted(inputs.items())])
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    command = sub.add_parser("summarize")
    command.add_argument("--baseline-metadata", type=Path, required=True)
    command.add_argument("--candidate", type=Path, required=True)
    command.add_argument("--output", type=Path, required=True)
    command = sub.add_parser("report")
    command.add_argument("--summary", type=Path, required=True)
    command.add_argument("--full-report", type=Path, required=True)
    command.add_argument("--decision-record", type=Path, required=True)
    command.add_argument("--qualification", action="append", default=[])
    command.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.command == "summarize":
        summary = summarize(args)
        print(json.dumps({key: summary[key] for key in ("scope", "cases", "samples")}))
    else:
        content = render(args)
        with args.output.open("x") as stream:
            stream.write(content)
        print(f"Wrote {args.output}: {len(content.splitlines())} lines")


if __name__ == "__main__":
    main()
