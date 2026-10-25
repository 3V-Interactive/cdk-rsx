#!/usr/bin/env python3
"""Report a complete focused gate without requiring or claiming Map point runs."""
import argparse
import importlib.util
import os
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("round_pinned_report", Path(__file__).with_name("report-final.py"))
round_report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(round_report)
report, gate = round_report.report, round_report.gate
ROOT, require, number = report.ROOT, report.require, report.number
SELECTED = {"populate", "get_hit_single", "get_hit_batch32", "iter_full", "iter_from_middle32", "read_page_middle32",
            "push_back_single", "push_overwrite_single", "append_single", "truncate_front_budget256",
            "prune_before_budget256", "search-pages-budget-128", "search-point-hit", "insert-single"}


def load(directory, pin_path):
    baseline = round_report.baseline_metadata(pin_path)
    summary, identity, rows, memory, _, _ = report.load_gate_report(directory)
    saved = summary["provenance"]["references"]["baseline"]
    require(saved["kind"] == "canonical_full_raw" and saved["path"] == baseline["baseline_api"]
            and saved["sha256"] == baseline["inputs"][baseline["baseline_api"]], "gate uses a different baseline")
    require(identity["baseline_commit"] == baseline["baseline_commit"]
            and identity["baseline_api"] == baseline["baseline_api"]
            and (ROOT / identity["baseline_metadata"]).resolve() == pin_path.resolve(), "candidate identity uses a different baseline")
    require(identity["inputs"].get(str(pin_path.relative_to(ROOT))) == gate.digest(pin_path), "candidate does not pin this baseline metadata")
    for name, expected in identity["inputs"].items():
        path = (ROOT / name).resolve()
        require(path.is_relative_to(ROOT) and path.is_file() and gate.digest(path) == expected, "candidate input differs: " + name)
    return baseline, summary, identity, rows, memory


def render(directory, pin_path, output):
    baseline, summary, identity, rows, memory = load(directory, pin_path)
    def link(path, label=None):
        path = Path(path).resolve()
        return f"[{label or path.name}]({os.path.relpath(path, output.parent)})"
    lines = [f"# {summary['label']}", "",
        f"**{summary['scope']}.** Composition: **{identity['composition']}**. Base commit: `{identity['baseline_commit']}`.", "",
        f"This gate covers {len(summary['cohorts']):,} explicit cohorts, {summary['case_rows']:,} complete-catalog cases and {summary['samples']:,} verified samples against pinned `{baseline['baseline_api']}`.", "",
        ("One candidate trial is compared with all three baseline trials' medians. Candidate repeatability is unestablished; the recorded repetition fields remain null."
         if summary["trials"] == 1 else "Candidate repetition is reported separately in the validated three-trial gate summary.")
        + " This is focused evidence, not final combined qualification. No Map point evidence is included and no Map point rerun is claimed.", "",
        "Read cases use immutable Store access inside update methods. Body includes scope entry/exit but excludes Candid and host verification; inner excludes scope entry/exit. Neither is a whole IC-call cost. Batch and multi-message rows are complete case totals.", ""]
    if any(c[0] == "rtree" for c in summary["cohorts"]):
        lines.extend(["RTree full paged loops run within one update using an in-memory cursor, so transient admission survives between pages. They do not measure client pagination across messages: decoded cursors readmit their frames.", ""])
    lines.extend(["| Reference | Collection / placement | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |",
                  "|---|---|---:|---:|"])
    for reference in summary["comparisons"]:
        own = [r for r in rows if r["reference"] == reference]
        for kind, placement in sorted({(r["kind"], r["placement"]) for r in own}):
            selected = [r for r in own if (r["kind"], r["placement"]) == (kind, placement)]
            lines.append(f"| {reference} | {kind} / {placement} | {round_report.counts(selected, 'instructions')} | {round_report.counts(selected, 'loop_instructions')} |")
    lines.extend(["", "Baseline deltas describe the whole recorded composition. A previous-candidate reference, when present, describes that checkpoint's incremental change; these gains are not additive or an aggregate application speedup."])
    def table(title, selected):
        lines.extend(["", title, ""])
        if not selected:
            lines.append("No matching rows.")
            return
        lines.extend(["| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |",
                      "|---|---:|---|---:|---:|---:|---:|---:|---:|"])
        for row in selected:
            values = [number(row[f"{phase}_{metric}"]) for metric in report.METRICS for phase in ("old", "new", "delta")]
            lines.append(f"| {row['kind']} / {row['placement']} | {number(row['size'])} | {row['operation']} | " + " | ".join(values) + " |")
    for reference in summary["comparisons"]:
        own = [r for r in rows if r["reference"] == reference]
        largest = {k: max(int(r["size"]) for r in own if r["kind"] == k) for k in {r["kind"] for r in own}}
        table(f"## Selected operations at each collection's largest tested size — {reference}",
              [r for r in own if int(r["size"]) == largest[r["kind"]] and r["operation"] in SELECTED])
        table(f"## Every regression in body or inner — {reference}", report.regressions(own))
    changed = [r for r in memory if r["delta"] == "" or float(r["delta"]) != 0]
    lines.extend(["", "## Population memory", "",
        f"{len(memory)-len(changed):,} of {len(memory):,} population-memory comparison rows are unchanged. Every changed or unavailable metric follows. Store allocation counters and IC capacities overlap; do not add them. These are committed snapshots, not allocation traffic, temporary peaks or dirty-page counts.", ""])
    if changed:
        lines.extend(["| Reference | Collection / placement | Size | Metric | Old | New | Delta |", "|---|---|---:|---|---:|---:|---:|"])
        for row in changed:
            lines.append(f"| {row['reference']} | {row['kind']} / {row['placement']} | {number(row['size'])} | {row['metric']} | {number(row['old'])} | {number(row['new'])} | {number(row['delta'])} |")
    lines.extend(["", "Complete absolute memory values, capacities and trial counts are in " + link(directory / "comparison/population-memory.csv") + ".", "", "## Exact evidence", ""])
    paths = [pin_path, directory / summary["provenance"]["candidate_identity"]["archive"]]
    paths += [directory / "comparison" / name for name in ("summary.json", "instructions.csv", "population-memory.csv", "repetition.csv", "journal-cleanup.json")]
    paths += [directory / name for name in ("plan.json", "execution.json", "candidate-run.json", "source-manifest.json", "compiler-input-audit.json")]
    paths += [ROOT / name for name in identity["inputs"]]
    for saved in summary["provenance"]["references"].values():
        path = ROOT / saved["path"]
        paths.append(path / "comparison/summary.json" if path.is_dir() else path)
    for path in dict.fromkeys(paths):
        lines.append(f"- {link(path)} — `{gate.digest(path)}`")
    lines.extend(["", f"Report helper SHA-256: `{gate.digest(__file__)}`. Reused gate-report validator: `{gate.digest(report.__file__)}`; baseline adapter: `{gate.digest(round_report.__file__)}`. Frozen evidence was read only.", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("gate", "baseline-metadata", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "output must be a new repository-local file")
    content = render(args.gate.resolve(), args.baseline_metadata.resolve(), output)
    with output.open("x") as stream:
        stream.write(content)
    print(f"REPORTED: {output}; {len(content.splitlines())} lines")


if __name__ == "__main__":
    main()
