#!/usr/bin/env python3
"""Refresh a compact appendix from frozen upstream controls and current RSX points."""
import argparse
import importlib.util
import os
from pathlib import Path


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


REPORT = module("upstream_candidate_report", Path(__file__).with_name("report-candidates.py"))
ROOT, gate, require = REPORT.ROOT, REPORT.gate, REPORT.require
MATCH = module("frozen_upstream_matching", ROOT / "research/experiments/compact-access-bench/report-comparison.py")


def render(points_path, upstream, output):
    points, _, raw = REPORT.load_points(points_path)
    reference = raw["new-retained"]
    groups = {}
    paths = [ROOT / points["evidence"][f"new-{p}"]["path"] for p in ("retained", "stable")]
    for placement in ("retained", "stable"):
        require(MATCH.oracle(raw[f"new-{placement}"]) == MATCH.oracle(reference), "RSX placement oracle differs")
        groups[f"RSX {placement}"] = MATCH.verify_points(raw[f"new-{placement}"])
    for backing in ("direct", "managed"):
        path = upstream / f"upstream-{backing}/results.json"
        control = gate.read(path)
        groups[f"Upstream {backing}"] = MATCH.verify_points(control)
        require(MATCH.oracle(control) == MATCH.oracle(reference), "upstream request/result/neighbor/length oracle differs")
        require(control["workload"]["trace_sha256"] == reference["workload"]["trace_sha256"], "upstream key trace differs")
        require(all(control["provenance"][k] == reference["provenance"][k] for k in ("pocketic_sha256", "pocketic_version")), "upstream PocketIC differs")
        artifact = control["provenance"]["artifact"]
        require(artifact["target"] == "wasm32" and gate.digest(Path(artifact["path"])) == artifact["sha256"], "frozen upstream Wasm differs")
        paths.append(path)
    cases = ["lookup-hit", "lookup-miss", "insert-new", "insert-new-rank-99999", "insert-new-split-candidate-rank-325",
             "insert-new-batch32-neighbor", "insert-new-batch32-scatter", "insert-new-batch32-append",
             "predicate-find-first", "predicate-find-middle", "predicate-find-last", "predicate-find-miss"]
    order = ("Upstream direct", "Upstream managed", "RSX retained", "RSX stable")
    lines = ["# Frozen upstream Map reference", "", "The same 100,000-entry key trace, all 52 logical requests/results, inserted-key/neighbor checks and population lengths match across three trials on the same PocketIC binary. These tables reuse frozen upstream measurements; no new canisters were run.", "",
        "**Body instruction intervals**, excluding Candid and host snapshots/verification. Upstream includes thread-local map access; RSX includes root scope entry/exit and ownership machinery. Read requests execute inside updates, not actual queries. Values are medians; hit/insert distributions cover eight positions and misses four positions.", "",
        "| Case | Upstream direct | Upstream managed | RSX retained | RSX stable |", "|---|---:|---:|---:|---:|"]
    for case in cases:
        values = [MATCH.point_case_value(groups[name], case, "instructions") for name in order]
        lines.append(f"| {case} | " + " | ".join(REPORT.number(v) for v in values) + " |")
    lines.extend(["", "Direct upstream places its BTreeMap directly in stable memory; managed upstream uses its MemoryManager. Both upstream canisters are wasm32; RSX is wasm64, with rooted module ownership and retained/stable placement. This compares deployed stacks rather than isolating tree algorithms or pointer width.", "",
        "Predicate find has matching ascending predicates/results but different value materialization: upstream LazyEntry reads a value only for the matching row, while the RSX fixture's pair cursor decodes each visited value. An upstream miss therefore reads no value payloads. The historical split-candidate key does not imply equivalent tree shapes. Batch 32 rows are complete one-call totals.", "", "Exact raw inputs:", ""])
    for path in paths:
        lines.append(f"- [{path.parent.name}]({os.path.relpath(path, output.parent)}) — `{gate.digest(path)}`")
    lines.extend(["", f"[Point comparison provenance]({os.path.relpath(points_path, output.parent)}); [methodology and materialization detail]({os.path.relpath(ROOT/'research/2026-10-16-upstream-map-comparison.md',output.parent)}).",
                  "", f"Appendix helper SHA-256: `{gate.digest(__file__)}`. Frozen matching helper: `{gate.digest(MATCH.__file__)}`.", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--points", type=Path, required=True)
    parser.add_argument("--upstream", type=Path, default=ROOT / "research/artifacts/2026-10-16-upstream-map-points/measurements")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "appendix must be a new repository-local file")
    content = render(args.points.resolve(), args.upstream.resolve(), output)
    with output.open("x") as stream:
        stream.write(content)
    print(f"REPORTED: {output}; {len(content.splitlines())} lines")


if __name__ == "__main__":
    main()
