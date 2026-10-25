#!/usr/bin/env python3
"""Render a combined full-suite comparison against an explicit pinned round baseline.

First run compact-access-bench/compare.py on the two full raw suites. Then:
  report-final.py --baseline-metadata FILE --comparison DIR --points FILE --full-report FILE
    --decision-record FILE --qualification LABEL=FILE [--qualification ...]
    --candidate DISPOSITION=REPORT [--candidate ...] --output NEW.md
All input paths must exist. This tool writes only its new Markdown output.
"""
import argparse
import importlib.util
import os
from pathlib import Path
import re

# Reuse audited validators without editing the historical reporting module.
SPEC = importlib.util.spec_from_file_location("historical_final_report", Path(__file__).resolve().parents[1] / "performance-candidates/report-final.py")
core = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(core)
report, gate, ROOT, require = core.report, core.gate, core.ROOT, core.require
REPRESENTATIVE = {
    "map": ("get_hit_single", "put_new_single"), "set": ("contains-hit-32", "insert-new-one"),
    "deque": ("get_hit_single", "push_back_single"), "history-ring": ("get_hit_single", "push_overwrite_single"),
    "append-log": ("get_hit_single", "append_single"), "node-store": ("get-single", "insert-single"),
    "rtree": ("search-point-hit", "insert-single"), "cell": ("get", "set_same_size"),
    "blob": ("read_range_middle128", "append_chunk16000"),
}


def labeled_path(value):
    label, separator, name = value.partition("=")
    require(separator and label.strip() and name, "expected LABEL=PATH")
    path = Path(name).resolve()
    require(path.is_relative_to(ROOT) and path.is_file(), f"missing repository-local evidence: {name}")
    return label, path


def population(sample):
    memory = sample["memory_after"]
    return {**{k: memory[k] for k in ("wasm_capacity_bytes", "stable_capacity_bytes", "total_capacity_bytes")},
            **dict(memory["state"]["counters"])}


def load_full(directory, baseline):
    summary = gate.read(directory / "api-comparison.json")
    require(summary["baseline"]["sha256"] == baseline["inputs"][baseline["baseline_api"]]
            and (ROOT / summary["baseline"]["path"]).resolve() == (ROOT / baseline["baseline_api"]).resolve(), "comparison does not use the pinned full baseline")
    catalog_path = gate.BENCH / "api-coverage.json"
    catalog = gate.read(catalog_path)["case_catalog"]
    samples, raw, populations = {}, {}, {}
    for phase in ("baseline", "candidate"):
        saved = summary[phase]
        path = (ROOT / saved["path"]).resolve()
        require(path.is_relative_to(ROOT) and gate.digest(path) == saved["sha256"], "full raw hash/path differs")
        if phase == "candidate" and saved == summary["baseline"]:
            samples[phase], raw[phase] = samples["baseline"], raw["baseline"]
        else:
            values, data, _ = gate.load_baseline(path, catalog)
            samples[phase], raw[phase] = gate.grouped(values), data
        require(raw[phase]["provenance"]["source_manifest"]["api-coverage.json"] == gate.digest(catalog_path), "full-suite catalog source differs")
        require(len(samples[phase]) == 2004 and len(raw[phase]["samples"]) == 6012, "expected full 54-cohort/2004-case/6012-sample matrix")
        populations[phase] = {}
        for key, group in samples[phase].items():
            if key[3] == "populate":
                metrics = population(group[0])
                require(all(population(s) == metrics for s in group), "population metrics do not repeat across trials")
                populations[phase][key[:3]] = metrics
    require({f"artifacts/api/{k}.wasm": a["sha256"] for k, a in raw["baseline"]["artifacts"].items()} == baseline["baseline_wasms"], "baseline Wasm matrix differs from pin")
    require(raw["baseline"]["provenance"]["runner_sha256"] == baseline["runner_sha256"]
            and len(raw["baseline"]["provenance"]["source_manifest"]) == baseline["baseline_source_inputs"], "baseline runner/source count differs from pin")
    gate.compatible(raw["candidate"], raw["baseline"])
    require(samples["candidate"].keys() == samples["baseline"].keys(), "full workload matrices differ")
    rows = report.csv_rows(directory / "api-comparison.csv")
    for row in rows:
        row.update(reference="baseline", candidate_trials=row["trials"], reference_trials=row["trials"])
    report.verify_csv(rows, samples["candidate"], {"baseline": samples["baseline"]})
    require(summary["rows"] == 2004 and summary["samples"] == 6012, "comparison counts differ")
    for row in rows:
        key = row["kind"], row["placement"], int(row["size"]), row["operation"]
        for metric in report.METRICS:
            report.close(row[f"new_trial_spread_{metric}"], gate.spread([s[metric] for s in samples["candidate"][key]]), "candidate trial spread differs")
    require(summary["body_improved_rows"] == sum(float(r["delta_instructions"]) < 0 for r in rows)
            and summary["body_regressed_rows"] == sum(float(r["delta_instructions"]) > 0 for r in rows), "summary body counts differ")
    require(summary["exact_candidate_counter_repetition"] == all(float(r[f"new_trial_spread_{m}"]) == 0 for r in rows for m in report.METRICS), "summary repetition differs")
    expected = {(k, p, n, metric) for (k, p, n), values in populations["baseline"].items()
                for metric in values.keys() & populations["candidate"][k, p, n].keys()}
    observed = set()
    for row in report.csv_rows(directory / "population-memory-comparison.csv"):
        key = row["kind"], row["placement"], int(row["size"])
        identity = *key, row["metric"]
        require(row["operation"] == "populate" and identity in expected and identity not in observed, "unexpected/duplicate population metric")
        observed.add(identity)
        a, b = [populations[p][key][row["metric"]] for p in ("baseline", "candidate")]
        for field, value in (("old", a), ("new", b), ("delta", b-a)):
            report.close(row[field], value, "population memory CSV differs")
    require(observed == expected, "incomplete population memory comparison")
    return summary, rows, raw, populations


def counts(rows, metric):
    return " / ".join(str(sum(test(float(r[f"delta_{metric}"])) for r in rows))
                      for test in (lambda x: x < 0, lambda x: x > 0, lambda x: x == 0))


def baseline_metadata(path):
    path = path.resolve()
    require(path.is_relative_to(ROOT) and path.is_file(), "baseline metadata must be a repository-local file")
    saved = gate.read(path)
    require(re.fullmatch(r"[0-9a-f]{40}", saved["baseline_commit"]) is not None, "baseline commit is not a full hash")
    for name, expected in saved["inputs"].items():
        target = (ROOT / name).resolve()
        require(target.is_relative_to(ROOT) and target.is_file() and gate.digest(target) == expected, "pinned baseline input differs: " + name)
    required = {saved["baseline_api"]} | {saved["baseline_points"] + f"/new-{p}/results.json" for p in ("retained", "stable")}
    lineage = saved.get("baseline_point_lineage")
    if lineage:
        require(set(lineage) == {"comparison", "test_only_refreeze"}, "unsupported baseline point lineage")
        required.update(lineage.values())
    require(required <= saved["inputs"].keys(), "baseline inputs lack required raw/lineage pins")
    return saved


def point_bindings(baseline, points, raw_points, api_raw):
    """Only the pinned historical baseline may use its existing one-test proof."""
    lineage = baseline.get("baseline_point_lineage")
    lineage_path = None
    if lineage:
        historical, _, historical_raw = report.load_points(ROOT / lineage["comparison"])
        for placement in ("retained", "stable"):
            expected = baseline["baseline_points"] + f"/new-{placement}/results.json"
            require(historical["evidence"][f"new-{placement}"] == {"path": expected, "sha256": baseline["inputs"][expected]}, "baseline lineage identifies other points")
        lineage_path = core.validate_test_refreeze(ROOT / lineage["test_only_refreeze"], ROOT / baseline["baseline_api"], api_raw["baseline"], historical, historical_raw)
    for phase, api_phase in (("old", "baseline"), ("new", "candidate")):
        for placement in ("retained", "stable"):
            point = raw_points[f"{phase}-{placement}"]
            if phase == "old":
                expected = baseline["baseline_points"] + f"/new-{placement}/results.json"
                require(points["evidence"][f"old-{placement}"] == {"path": expected, "sha256": baseline["inputs"][expected]}, "point control is not the pinned baseline")
            require(point["provenance"]["artifact"]["sha256"] == api_raw[api_phase]["artifacts"][f"map-{placement}"]["sha256"], "point/full-suite Map artifact differs")
            require(point["provenance"]["artifact_build"]["content"] == api_raw[api_phase]["provenance"]["source_manifest"]
                    or (phase == "old" and lineage_path is not None), "point/full-suite source differs; candidate requires exact source")
            require(all(point["provenance"][k] == api_raw[api_phase]["provenance"][k] for k in ("pocketic_sha256", "pocketic_version")), "point/full-suite PocketIC differs")
    return lineage_path


def render(args):
    output = args.output.resolve()
    required = [args.full_report, args.decision_record, args.points, args.comparison / "api-comparison.json"]
    appendix = getattr(args, "upstream_appendix", None)
    if appendix:
        required.append(appendix)
    require(all(p.resolve().is_relative_to(ROOT) and p.is_file() for p in required), "required evidence path is missing")
    require(args.qualification and args.candidate, "qualification evidence and candidate disposition links are required")
    qualifications = [labeled_path(value) for value in args.qualification]
    candidates = [labeled_path(value) for value in args.candidate]
    require({"native", "ic"} <= {label.lower() for label, _ in qualifications}, "qualification links must include native=PATH and ic=PATH")
    baseline = baseline_metadata(args.baseline_metadata)
    summary, rows, raw, populations = load_full(args.comparison, baseline)
    candidate_path = (ROOT / summary["candidate"]["path"]).resolve()
    raw_links = re.findall(r"\[api\.json\]\(([^)]+)\)", args.full_report.read_text())
    require(any((args.full_report.parent / path).resolve() == candidate_path for path in raw_links), "full report does not link exact candidate raw")
    points, point_rows, point_raw = report.load_points(args.points)
    refreeze = point_bindings(baseline, points, point_raw, raw)
    def link(path, label=None):
        return f"[{label or path.name}]({os.path.relpath(path.resolve(), output.parent)})"
    lines = ["# Combined Store and collection comparison", "",
        f"Against pinned baseline `{baseline['baseline_api']}` at commit `{baseline['baseline_commit']}`: **{summary['body_improved_rows']:,} improved, {summary['body_regressed_rows']:,} regressed and {2004-summary['body_improved_rows']-summary['body_regressed_rows']:,} unchanged body rows**. The full suite covers all nine collection families, both placements, 100/10,000/100,000 sizes and three trials: 2,004 cases / 6,012 verified samples.", "",
        "These are combined before/after results, not additive attribution to standalone experiments. Case counts weight each workload equally and are not an aggregate application speedup.", "",
        "Read workloads use immutable Store access **inside the update endpoint `api_measure`**; they do not measure actual query execution. Body includes scope entry/exit but excludes Candid decoding/encoding and host verification/oracles. Inner excludes scope entry/exit. Neither is a whole IC-call cost. Multi-message cases sum bounded calls; batch totals are not single-operation costs.", "",
        "RTree full paged loops run within one update using an in-memory cursor, so transient admission survives between pages. They do not measure client pagination across messages: decoded cursors readmit their frames.", "",
        f"Candidate body and inner counters {'repeat exactly' if summary['exact_candidate_counter_repetition'] else 'have recorded variation'} across three trials; population memory metrics repeat exactly. " + link(args.full_report, "Full per-operation report") + ".", "",
        "## Every collection family", "", "Counts below are improved / regressed / unchanged, separately for body and inner.", "",
        "| Collection | Placement | Body rows | Inner rows |", "|---|---|---:|---:|"]
    for kind in gate.PLANNER.KINDS:
        for placement in gate.PLANNER.PLACEMENTS:
            own = [r for r in rows if r["kind"] == kind and r["placement"] == placement]
            lines.append(f"| {kind} | {placement} | {counts(own, 'instructions')} | {counts(own, 'loop_instructions')} |")
    if refreeze:
        lines.extend(["", "Baseline Map points retain their original pre-correction source manifest. The " + link(refreeze, "explicit test-only refreeze proof")
            + " links those points to the accepted baseline full run: only `tests/tree_access.rs` changed; all 18 Wasms, API runner and complete compiler-input audit are identical. The original partial baseline run remains cancelled; candidate points require exact candidate source identity."])
    def table(title, selected):
        lines.extend(["", title, ""])
        if not selected:
            lines.append("No row regresses in either measured interval.")
            return
        lines.extend(["| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |",
                      "|---|---:|---|---:|---:|---:|---:|---:|---:|"])
        for row in selected:
            values = [report.number(row[f"{phase}_{metric}"]) for metric in report.METRICS for phase in ("old", "new", "delta")]
            lines.append(f"| {row['kind']} / {row['placement']} | {report.number(row['size'])} | {row['operation']} | " + " | ".join(values) + " |")
    selected = []
    for distribution in points["position_distributions"]:
        row = dict(kind="map", placement=distribution["placement"], size=100000, operation=distribution["operation"] + " position median")
        for metric in report.METRICS:
            a, b = distribution[f"old_{metric}"]["median"], distribution[f"new_{metric}"]["median"]
            row.update({f"old_{metric}": a, f"new_{metric}": b, f"delta_{metric}": b-a})
        selected.append(row)
    selected += [r for r in point_rows if r["operation"] in ("insert-new-rank-99999", "insert-new-split-candidate-rank-325",
                  "insert-new-batch32-neighbor", "insert-new-batch32-scatter", "insert-new-batch32-append")]
    table("## Matched 100,000-entry Map points", selected)
    lines.extend(["", "Eight hit/insert positions and four misses use a restored, fully verified population before each update. The separate historical split candidate does not assert the current tree shape. Batch 32 rows contain 32 inserts in one call."])
    if appendix:
        lines.extend(["", "Frozen upstream direct/managed stable-memory reference: " + link(appendix, "matched Map appendix") + "."])
    by_key = {(r["kind"], r["placement"], int(r["size"]), r["operation"]): r for r in rows}
    table("## Representative operations at every size", [by_key[k, p, n, op] for k in gate.PLANNER.KINDS
          for n in gate.PLANNER.SIZES for op in REPRESENTATIVE[k] for p in gate.PLANNER.PLACEMENTS])
    lines.extend(["", "Set hit rows are batches of 32 keys; Cell `get` reads the indicated byte size. Exact operation counts, units and message counts remain in the linked full report/CSV."])
    table("## All full-suite regressions in either body or inner", report.regressions(rows))
    table("## All point regressions in either body or inner", report.regressions(point_rows))
    lines.extend(["", "## Population memory", "", "Old → combined committed measurements. Store allocations overlap IC capacity; do not sum them. These are not temporary peaks or dirty-page counts.", "",
        "| Collection / placement | Size | Allocated Store blocks | Allocated Store bytes | Wasm capacity bytes | Stable capacity bytes |",
        "|---|---:|---:|---:|---:|---:|"])
    for key in sorted(populations["baseline"]):
        values = [" → ".join(report.number(populations[phase][key].get(metric)) for phase in ("baseline", "candidate"))
                  for metric in ("allocated_blocks", "allocated_block_bytes", "wasm_capacity_bytes", "stable_capacity_bytes")]
        lines.append(f"| {key[0]} / {key[1]} | {report.number(key[2])} | " + " | ".join(values) + " |")
    lines.extend(["", "All common population counters are in " + link(args.comparison / "population-memory-comparison.csv") + "; unavailable counters remain unavailable.", "",
        "## Standalone experiments and qualification", "", "Dispositions are supplied by the measurement owner and explained in " + link(args.decision_record, "the round decision record") + ". Standalone gains are not summed to predict the combined result.", "",
        "| Disposition | Experiment evidence |", "|---|---|"])
    for disposition, path in candidates:
        lines.append(f"| {disposition} | {link(path, path.parent.name)} |")
    lines.extend(["", "Qualification evidence:", ""])
    lines.extend(f"- {link(path, label)}" for label, path in qualifications)
    lines.extend(["", "## Exact inputs", ""])
    paths = [ROOT / summary[phase]["path"] for phase in ("baseline", "candidate")]
    paths += [args.comparison / name for name in ("api-comparison.json", "api-comparison.csv", "population-memory-comparison.csv")]
    paths += [args.points, args.full_report, args.decision_record, args.baseline_metadata]
    paths += [ROOT / p for p in baseline["inputs"]]
    if refreeze:
        paths.append(refreeze)
    if appendix:
        paths.append(appendix)
    paths += [ROOT / item["path"] for item in points["evidence"].values()]
    paths += [path for _, path in qualifications + candidates]
    for path in dict.fromkeys(paths):
        lines.append(f"- {link(path)} — `{gate.digest(path)}`")
    lines.extend(["", f"Report generator SHA-256: `{gate.digest(__file__)}`; reused validator SHA-256: `{gate.digest(core.__file__)}`. Frozen measurements were read only.", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline-metadata", "comparison", "points", "full-report", "decision-record", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--qualification", action="append", required=True, help="LABEL=existing evidence; required labels native and ic, repeat for more")
    parser.add_argument("--candidate", action="append", required=True, help="DISPOSITION=existing standalone report path; repeat")
    parser.add_argument("--upstream-appendix", type=Path, help="existing matched frozen-upstream appendix to link")
    args = parser.parse_args()
    args.output = args.output.resolve()
    require(args.output.is_relative_to(ROOT) and not args.output.exists(), "output must be new and repository-local")
    for field in ("baseline_metadata", "comparison", "points", "full_report", "decision_record"):
        setattr(args, field, getattr(args, field).resolve())
    content = render(args)
    with args.output.open("x") as stream:
        stream.write(content)
    print(f"REPORTED: {args.output}; {len(content.splitlines())} lines")


if __name__ == "__main__":
    main()
