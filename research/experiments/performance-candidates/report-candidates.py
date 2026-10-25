#!/usr/bin/env python3
"""Render one candidate's frozen gate/point evidence without altering inputs.

--gate DIRECTORY --points FILE [--previous-points FILE] --output NEW.md
Standalone/composition labels come from the gate's archived candidate.json.
"""
import argparse
import csv
import importlib.util
import json
import math
import os
from pathlib import Path
from statistics import median

SPEC = importlib.util.spec_from_file_location("candidate_report_gate", Path(__file__).with_name("gate.py"))
gate = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gate)
ROOT, require = gate.ROOT, gate.require
METRICS = ("instructions", "loop_instructions")
ORACLE = ("operation", "population_before", "keys", "operations", "returned_rows", "examined_rows", "request", "output", "unchanged_baseline_keys_verified")


def csv_rows(path):
    with path.open(newline="") as stream:
        return list(csv.DictReader(stream))


def close(actual, expected, message):
    require(math.isclose(float(actual), expected, rel_tol=1e-12, abs_tol=1e-9), message)


def verify_csv(rows, candidate, references):
    """Compare published CSV values against already validated raw groups."""
    wanted = {(name, *key) for name in references for key in candidate}
    observed = set()
    for row in rows:
        key = row["kind"], row["placement"], int(row["size"]), row["operation"]
        identity = row["reference"], *key
        require(identity in wanted and identity not in observed, "CSV has duplicate or unexpected cases")
        observed.add(identity)
        old, new = references[row["reference"]][key], candidate[key]
        require(int(row["candidate_trials"]) == len(new) and int(row["reference_trials"]) == len(old), "CSV trial count differs")
        require(all(int(row[k]) == r[k] for k in ("operations", "messages") for r in old + new)
                and all(row["unit"] == r["unit"] for r in old + new), "CSV workload differs")
        for metric in METRICS:
            a, b = median(r[metric] for r in old), median(r[metric] for r in new)
            for field, value in ((f"old_{metric}", a), (f"new_{metric}", b), (f"delta_{metric}", b-a)):
                close(row[field], value, "CSV instruction median/delta differs")
            if a:
                close(row[f"percent_{metric}"], 100*(b/a-1), "CSV instruction percentage differs")
    require(observed == wanted, "CSV is missing cases/references")


def load_gate_report(directory):
    candidate, raw, catalog, plan, proof = gate.load_gate(directory)
    summary = gate.read(directory / "comparison/summary.json")
    require(summary["status"] == "complete" and all(summary["provenance"][k] == v for k, v in proof.items()), "summary gate provenance differs")
    require(summary["label"] == plan["candidate_label"] and summary["mode"] == plan["mode"]
            and summary["trials"] == plan["trials"] and summary["cohorts"] == plan["cohorts"], "summary selection differs")
    references, reference_artifacts = {}, {}
    for name, saved in summary["provenance"]["references"].items():
        if saved["kind"] == "canonical_full_raw":
            rows, reference_raw, actual = gate.load_baseline(ROOT / saved["path"], catalog)
        else:
            rows, reference_raw, previous_catalog, _, actual = gate.load_gate(ROOT / saved["path"])
            require(all(catalog[k] == previous_catalog[k] for k, _, _ in plan["cohorts"]), "reference catalog differs")
        require(actual == saved, "reference provenance differs")
        gate.compatible(raw, reference_raw)
        references[name] = gate.grouped(rows)
        reference_artifacts[name] = reference_raw.get("artifacts", {})
    candidate = gate.grouped(candidate)
    require(summary["case_rows"] == len(candidate) and summary["samples"] == sum(map(len, candidate.values())), "summary sample counts differ")
    rows = csv_rows(directory / "comparison/instructions.csv")
    verify_csv(rows, candidate, references)
    require(summary["repetition_established"] == (plan["trials"] > 1), "summary repetition scope differs")
    for field, expected in (
        ("exact_instruction_repetition", all(all(gate.spread([r[m] for r in group]) == 0 for m in METRICS) for group in candidate.values())),
        ("exact_memory_repetition", all(all(gate.repeated([r[m] for r in group]) for m in ("memory_before", "memory_after")) for group in candidate.values())),
        ("exact_step_repetition", all(gate.repeated([r["steps"] for r in group]) for group in candidate.values()))):
        require(summary[field] == (expected if plan["trials"] > 1 else None), "summary repetition claim differs")
    for name in references:
        own = [r for r in rows if r["reference"] == name]
        counts = dict(rows=len(own), body_improved=sum(float(r["delta_instructions"]) < 0 for r in own),
                      body_regressed=sum(float(r["delta_instructions"]) > 0 for r in own), body_unchanged=sum(float(r["delta_instructions"]) == 0 for r in own))
        require(summary["comparisons"][name] == counts, "summary comparison counts differ")
    identity_record = proof["candidate_identity"]
    require(identity_record is not None, "report requires frozen candidate identity/composition")
    identity_path = directory / identity_record["archive"]
    require(gate.digest(identity_path) == identity_record["sha256"], "candidate identity differs")
    identity = gate.read(identity_path)
    require(identity["name"] == summary["label"] and identity.get("composition"), "missing/mismatched candidate composition")
    require(identity["source_build_sha256"] == proof["input_hashes"]["source-before-build.json"], "candidate identity/build differs")
    memory = csv_rows(directory / "comparison/population-memory.csv")
    expected_memory = set()
    for name, reference in references.items():
        for key, new in candidate.items():
            if key[3] != "populate":
                continue
            old = reference[key]
            a, b = [gate.flatten(r["memory_after"]) for r in old], [gate.flatten(r["memory_after"]) for r in new]
            for metric in set(a[0]) | set(b[0]):
                expected_memory.add((name, *key, metric))
    observed_memory = set()
    for row in memory:
        key = row["kind"], row["placement"], int(row["size"]), row["operation"]
        record = row["reference"], *key, row["metric"]
        require(record in expected_memory and record not in observed_memory, "unexpected/duplicate population memory row")
        observed_memory.add(record)
        values = []
        for phase, samples in (("old", references[row["reference"]][key]), ("new", candidate[key])):
            metrics = [gate.flatten(r["memory_after"]).get(row["metric"]) for r in samples]
            value = median(metrics) if all(v is not None for v in metrics) else None
            require(row[phase] == "" if value is None else float(row[phase]) == value, "population memory median differs")
            values.append(value)
        require(row["delta"] == "" if None in values else float(row["delta"]) == values[1]-values[0], "population memory delta differs")
    require(observed_memory == expected_memory, "incomplete population memory CSV")
    runtime = {k: raw["provenance"][k] for k in ("pocketic_sha256", "pocketic_version")}
    return summary, identity, rows, memory, reference_artifacts, runtime


def load_points(path):
    summary = gate.read(path)
    require(summary["rows"] == 104 and summary["samples"] == 624, "point comparison matrix differs")
    groups, raw_reports = {}, {}
    for label, source in summary["evidence"].items():
        source_path = ROOT / source["path"]
        require(gate.digest(source_path) == source["sha256"], "point raw hash differs")
        raw = gate.read(source_path)
        require(raw["status"] == "complete" and raw["trials"] == 3 and raw["size"] == 100000, "incomplete point cohort")
        require(gate.digest(Path(raw["provenance"]["artifact"]["path"])) == raw["provenance"]["artifact"]["sha256"], "point artifact bytes differ")
        require(len(raw["populations"]) == 3 and all(p["baseline_verified_rows"] == 100000
                and p["memory"]["state"]["entries"] == 100000 for p in raw["populations"]), "point population not fully verified")
        rows = {}
        for sample in raw["samples"]:
            key = sample["case"], sample["trial"]
            require(sample["verified"] is True and key not in rows, "duplicate/unverified point sample")
            rows[key] = sample
        cases = {k[0] for k in rows}
        require(len(cases) == 52 and set(rows) == {(c, t) for c in cases for t in (1, 2, 3)}, "point case/trial matrix differs")
        groups[label], raw_reports[label] = rows, raw
    require(set(groups) == {f"{phase}-{placement}" for phase in ("old", "new") for placement in ("retained", "stable")}, "point cohort labels differ")
    result = []
    for placement in ("retained", "stable"):
        old, new = raw_reports[f"old-{placement}"], raw_reports[f"new-{placement}"]
        require(old["metric"] == new["metric"] and old["workload"] == new["workload"], "point intervals/workload differ")
        require(all(old["provenance"][k] == new["provenance"][k] for k in
                    ("runner_sha256", "runner_sources", "pocketic_version", "pocketic_sha256")), "point runner/PocketIC differs")
        a, b = groups[f"old-{placement}"], groups[f"new-{placement}"]
        require(a.keys() == b.keys(), "point cases differ")
        for case in sorted({k[0] for k in a}):
            aa, bb = [a[case, t] for t in (1, 2, 3)], [b[case, t] for t in (1, 2, 3)]
            require(all(all(r.get(f) == aa[0].get(f) for f in ORACLE) for r in aa + bb), "point logical oracle differs")
            require(all(r["memory_after"]["state"]["entries"] == aa[0]["memory_after"]["state"]["entries"] for r in aa + bb), "point postcall size differs")
            row = dict(kind="map", placement=placement, size=100000, operation=case)
            for metric in METRICS:
                require(len({r[metric] for r in aa}) == len({r[metric] for r in bb}) == 1, "point counters do not repeat")
                av, bv = median(r[metric] for r in aa), median(r[metric] for r in bb)
                row.update({f"old_{metric}": av, f"new_{metric}": bv, f"delta_{metric}": bv-av})
            result.append(row)
    distributions = summary["position_distributions"]
    require(len(distributions) == 6 and {(d["placement"], d["operation"]) for d in distributions}
            == {(p, op) for p in ("retained", "stable") for op in ("insert-new", "lookup-hit", "lookup-miss")}, "point distribution set differs")
    for distribution in distributions:
        selected = [r for r in result if r["placement"] == distribution["placement"]
                    and r["operation"].startswith(distribution["operation"] + "-rank-")]
        require(len(selected) == distribution["probe_keys"] == (4 if distribution["operation"] == "lookup-miss" else 8), "point probe count differs")
        for metric in METRICS:
            for phase in ("old", "new"):
                values = [r[f"{phase}_{metric}"] for r in selected]
                require(distribution[f"{phase}_{metric}"] == {"min": min(values), "median": median(values), "max": max(values)}, "point distribution differs")
    return summary, result, raw_reports


def number(value):
    if value in (None, ""):
        return "unavailable"
    value = float(value)
    return f"{value:,.0f}" if value.is_integer() else f"{value:,.1f}"


def regressions(rows):
    return sorted((r for r in rows if any(float(r[f"delta_{m}"]) > 0 for m in METRICS)),
                  key=lambda r: (r["kind"], int(r["size"]), r["operation"], r["placement"]))


def render(directory, point_path, immediate_path, output):
    summary, identity, rows, memory, reference_artifacts, runtime = load_gate_report(directory)
    points, point_rows, raw_points = load_points(point_path)
    for placement in ("retained", "stable"):
        for phase, proof in (("new", summary["provenance"]), ("old", summary["provenance"]["references"]["baseline"])):
            raw = raw_points[f"{phase}-{placement}"]
            require(all(raw["provenance"][k] == value for k, value in runtime.items()), "gate/point PocketIC differs")
            if phase == "new":
                artifact = proof["artifact_hashes"].get(f"artifacts/api/map-{placement}.wasm")
                manifest = gate.read(directory / "source-manifest.json")
                require(raw["provenance"]["artifact_build"]["content"] == manifest, "gate/point candidate source differs")
            else:
                artifact = reference_artifacts["baseline"][f"map-{placement}"]["sha256"]
            require(artifact is None or raw["provenance"]["artifact"]["sha256"] == artifact, "gate/point Map Wasm differs")
    def link(path, label=None):
        path = Path(path)
        return f"[{label or path.name}]({os.path.relpath(path, output.parent)})"
    lines = [f"# {summary['label']}", "", f"**{summary['scope']}.** Composition: **{identity['composition']}**. {identity.get('scope', '')} Base commit: `{identity['baseline_commit']}`.", "",
        f"The gate has {summary['case_rows']:,} cases and {summary['samples']:,} verified samples. Its counter/memory repetition is "
        + ("unestablished: this is a single-trial screen." if summary["trials"] == 1 else "reported in the three-trial summary.")
        + " The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.", "",
        "Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.", "",
        "| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |",
        "|---|---:|---:|---:|"]
    for name, counts in summary["comparisons"].items():
        own = [r for r in rows if r["reference"] == name]
        inner = [sum(float(r["delta_loop_instructions"]) < 0 for r in own), sum(float(r["delta_loop_instructions"]) > 0 for r in own), sum(float(r["delta_loop_instructions"]) == 0 for r in own)]
        lines.append(f"| {name} | {own[0]['candidate_trials']} / {own[0]['reference_trials']} | {counts['body_improved']} / {counts['body_regressed']} / {counts['body_unchanged']} | {' / '.join(map(str, inner))} |")
    lines.extend(["", "Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.", ""])
    def table(title, selected):
        lines.extend([title, ""])
        if not selected:
            lines.extend(["No rows regress in either measured interval.", ""])
            return
        lines.extend(["| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |",
                      "|---|---:|---|---:|---:|---:|---:|---:|---:|"])
        for row in selected:
            values = [number(row[f"{phase}_{metric}"]) for metric in METRICS for phase in ("old", "new", "delta")]
            lines.append(f"| {row['kind']} / {row['placement']} | {number(row['size'])} | {row['operation']} | " + " | ".join(values) + " |")
        lines.append("")
    def point_section(title, info, values):
        medians = []
        for distribution in info["position_distributions"]:
            row = dict(kind="map", placement=distribution["placement"], size=100000, operation=distribution["operation"] + " position median")
            for metric in METRICS:
                a, b = distribution[f"old_{metric}"]["median"], distribution[f"new_{metric}"]["median"]
                row.update({f"old_{metric}": a, f"new_{metric}": b, f"delta_{metric}": b-a})
            medians.append(row)
        table(title, medians)
        selected = [r for r in values if r["operation"] in ("insert-new-rank-99999", "insert-new-split-candidate-rank-325",
                    "insert-new-batch32-neighbor", "insert-new-batch32-scatter", "insert-new-batch32-append")]
        require(len(selected) == 10, "point tail/split/batch cases differ")
        table("Tail, historical split candidate and batch totals", selected)
        table("All point regressions in either interval", regressions(values))
    point_section("## Map points against baseline (100,000 entries)", points, point_rows)
    if immediate_path:
        immediate, immediate_rows, immediate_raw = load_points(immediate_path)
        require("previous-candidate" in summary["provenance"]["references"], "immediate points require an identified previous gate")
        previous_proof = summary["provenance"]["references"]["previous-candidate"]
        for placement in ("retained", "stable"):
            require(immediate["evidence"][f"new-{placement}"] == points["evidence"][f"new-{placement}"], "immediate point candidate differs")
            artifact = previous_proof["artifact_hashes"].get(f"artifacts/api/map-{placement}.wasm")
            require(artifact is not None and immediate_raw[f"old-{placement}"]["provenance"]["artifact"]["sha256"] == artifact, "immediate point checkpoint differs")
        point_section("## Incremental Map points against previous candidate", immediate, immediate_rows)
    for name in summary["comparisons"]:
        table(f"## All gate regressions against {name} in either interval", regressions([r for r in rows if r["reference"] == name]))
    changed = [r for r in memory if r["delta"] == "" or float(r["delta"]) != 0]
    lines.extend(["## Population memory", "", "Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.", ""])
    if changed:
        lines.extend(["| Reference | Collection / placement | Size | Metric | Old | New | Delta |", "|---|---|---:|---|---:|---:|---:|"])
        for row in changed:
            lines.append(f"| {row['reference']} | {row['kind']} / {row['placement']} | {number(row['size'])} | {row['metric']} | {number(row['old'])} | {number(row['new'])} | {number(row['delta'])} |")
        lines.append("")
    lines.extend([f"{len(memory)-len(changed):,} population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.", "", "## Exact inputs", ""])
    paths = [directory / "comparison" / name for name in ("summary.json", "instructions.csv", "population-memory.csv", "journal-cleanup.json")]
    paths += [directory / name for name in ("plan.json", "execution.json", "candidate-run.json", "source-manifest.json", "compiler-input-audit.json")]
    paths += [directory / summary["provenance"]["candidate_identity"]["archive"], point_path]
    if immediate_path:
        paths.append(immediate_path)
    for name, saved in summary["provenance"]["references"].items():
        path = ROOT / saved["path"]
        paths.append(path / "comparison/summary.json" if path.is_dir() else path)
    for info in (points,) if not immediate_path else (points, immediate):
        paths += [ROOT / source["path"] for source in info["evidence"].values()]
    for path in dict.fromkeys(paths):
        lines.append(f"- {link(path)} — `{gate.digest(path)}`")
    lines.extend(["", f"Report helper SHA-256: `{gate.digest(__file__)}`. Raw measurements and frozen candidate identity were read only.", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--gate", type=Path, required=True)
    parser.add_argument("--points", type=Path, required=True)
    parser.add_argument("--previous-points", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "output must be a new repository-local file")
    content = render(args.gate.resolve(), args.points.resolve(), args.previous_points.resolve() if args.previous_points else None, output)
    with output.open("x") as stream:
        stream.write(content)
    print(f"REPORTED: {output}; {len(content.splitlines())} lines")


if __name__ == "__main__":
    main()
