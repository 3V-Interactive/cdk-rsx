#!/usr/bin/env python3
"""Render a curated comparison from frozen API and point evidence; never build.

Usage: report-comparison.py --api-csv FILE --api-json FILE --points-csv FILE
  --points-json FILE --full-report FILE [--upstream DIR]
  [--previous-points DIR] --output NEW.md
Use --self-check only for an explicitly named disposable historical-input test.
"""
import argparse
from collections import defaultdict
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import re
from statistics import median

ROOT = Path(__file__).resolve().parents[3]
KINDS = ("map", "set", "deque", "history-ring", "append-log", "node-store", "rtree", "cell", "blob")
PLACEMENTS = ("retained", "stable")
API_KEY = ("kind", "placement", "size", "operation")
POINT_FIELDS = ("case", "trial", "operation", "population_before", "keys", "operations",
                "returned_rows", "examined_rows", "request", "output", "unchanged_baseline_keys_verified")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def read_json(path, expected=None):
    path = ROOT / path
    require(expected is None or digest(path) == expected, f"hash mismatch: {path}")
    return json.loads(path.read_text())


def read_csv(path):
    with Path(path).open(newline="") as stream:
        rows = list(csv.DictReader(stream))
    strings = {"kind", "placement", "operation", "case", "unit"}
    return [{k: v if k in strings else float(v) for k, v in row.items()} for row in rows]


def key(row):
    return tuple(row[field] for field in API_KEY)


def verify_api(entry, comparison, phase):
    raw = read_json(entry["path"], entry["sha256"])
    require(raw["status"] == "complete" and raw["trials"] == 3, "API run must be complete with three trials")
    groups = defaultdict(list)
    for row in raw["samples"]:
        require(row["verified"], "unverified API sample")
        groups[key(row)].append(row)
    require(set(groups) == set(comparison), "API CSV and raw case matrix differ")
    populations = {}
    for k, samples in groups.items():
        require(sorted(s["trial"] for s in samples) == [1, 2, 3], f"API trials: {k}")
        row = comparison[k]
        for field in ("operations", "unit", "messages"):
            require(all(s[field] == row[field] for s in samples), f"API metadata: {k} {field}")
        for metric in ("instructions", "loop_instructions"):
            require(median(s[metric] for s in samples) == row[f"{phase}_{metric}"], f"API median: {k} {metric}")
            if phase == "new":
                require(max(s[metric] for s in samples) - min(s[metric] for s in samples) == row[f"new_trial_spread_{metric}"], "API spread mismatch")
        if k[3] == "populate":
            require(all(s["memory_after"] == samples[0]["memory_after"] for s in samples), "population memory differs across trials")
            populations[k[:3]] = samples[0]["memory_after"]
    return {k: raw[k] for k in ("metric", "workload", "artifacts", "provenance")}, populations


def verify_points(raw):
    require(raw["status"] == "complete" and raw["size"] == 100_000 and raw["trials"] == 3, "incomplete point run")
    groups = defaultdict(list)
    for row in raw["samples"]:
        require(row["verified"], "unverified point sample")
        groups[row["case"]].append(row)
    require(len(groups) == 52 and len(raw["samples"]) == 156, "point matrix must be 52 cases x three trials")
    for rows in groups.values():
        require(sorted(r["trial"] for r in rows) == [1, 2, 3], "point trial matrix")
    require(len(raw["populations"]) == 3 and all(p["baseline_verified_rows"] == 100_000
        and p["memory"]["state"]["entries"] == 100_000 for p in raw["populations"]), "point population not fully verified")
    return groups


def oracle(raw):
    return {(r["case"], r["trial"]): {k: r[k] for k in POINT_FIELDS if k in r}
            | {"postcall_entries": r["memory_after"]["state"]["entries"]} for r in raw["samples"]}


def point_value(groups, operation, metric="instructions"):
    rows = [rows for case, rows in groups.items() if case.startswith(operation + "-rank-")]
    require(len(rows) == (4 if operation == "lookup-miss" else 8), f"wrong point distribution: {operation}")
    return median(median(r[metric] for r in group) for group in rows)


def point_case_value(groups, case, metric):
    if case in ("lookup-hit", "lookup-miss", "insert-new"):
        return point_value(groups, case, metric)
    return median(row[metric] for row in groups[case])


def number(value):
    return f"{value:,.0f}" if float(value).is_integer() else f"{value:,.1f}"


def change(old, new):
    return f"{100 * (new / old - 1):+.1f}%"


def transition(row, metric="instructions"):
    old, new = row[f"old_{metric}"], row[f"new_{metric}"]
    return f"{number(old)} → {number(new)} ({change(old, new)})"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("api-csv", "api-json", "points-csv", "points-json", "full-report", "output"):
        parser.add_argument("--" + name, required=True, type=Path)
    parser.add_argument("--upstream", type=Path)
    parser.add_argument("--previous-points", type=Path,
                        help="point-only checkpoint directory containing new-retained/new-stable/results.json")
    parser.add_argument("--self-check", action="store_true")
    args = parser.parse_args()
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "output must be new and repository-local")
    require(not args.self_check or "self-check" in output.name, "test output must say self-check")
    full_report = args.full_report.resolve()
    text = full_report.read_text()
    require(args.self_check or "Experimental candidate, not the accepted final layout" not in text, "rejected experimental report requires --self-check")
    apis, points = read_csv(args.api_csv), read_csv(args.points_csv)
    api_info, point_info = read_json(args.api_json), read_json(args.points_json)
    api = {key(row): row for row in apis}
    point = {(r["placement"], r["case"]): r for r in points}
    require(len(apis) == len(api) == api_info["rows"] == 2004 and api_info["samples"] == 6012, "expected full API matrix")
    require(len(points) == len(point) == point_info["rows"] == 104 and point_info["samples"] == 624, "expected point comparison matrix")
    for rows in (apis, points):
        for row in rows:
            for metric in ("instructions", "loop_instructions"):
                expected = 100 * (row[f"new_{metric}"] / row[f"old_{metric}"] - 1)
                require(math.isclose(expected, row[f"percent_{metric}"], abs_tol=1e-9), "percentage mismatch")
    old_api, old_memory = verify_api(api_info["baseline"], api, "old")
    new_api, new_memory = verify_api(api_info["candidate"], api, "new")
    require(old_api["metric"] == new_api["metric"] and old_api["workload"] == new_api["workload"], "API intervals/fixtures differ")
    raw_links = re.findall(r"\[api\.json\]\(([^)]+)\)", text)
    require(any((full_report.parent / path).resolve() == (ROOT / api_info["candidate"]["path"]).resolve()
                for path in raw_links), "full report does not link the exact candidate raw results")
    improved = sum(r["new_instructions"] < r["old_instructions"] for r in apis)
    regressed = sum(r["new_instructions"] > r["old_instructions"] for r in apis)
    require((improved, regressed) == (api_info["body_improved_rows"], api_info["body_regressed_rows"]), "overall counts mismatch")
    raw_points, grouped_points = {}, {}
    for phase in ("old", "new"):
        for placement in PLACEMENTS:
            label = f"{phase}-{placement}"
            evidence = point_info["evidence"][label]
            raw = read_json(evidence["path"], evidence["sha256"])
            groups = verify_points(raw)
            raw_points[label], grouped_points[label] = raw, groups
            expected_api = old_api if phase == "old" else new_api
            require(raw["provenance"]["artifact"]["sha256"] == expected_api["artifacts"][f"map-{placement}"]["sha256"], "point/API artifacts differ")
            for case, samples in groups.items():
                row = point[placement, case]
                for metric in ("instructions", "loop_instructions"):
                    require(median(s[metric] for s in samples) == row[f"{phase}_{metric}"], "point CSV median mismatch")
                for metric in ("allocated_blocks", "allocated_block_bytes"):
                    require(all(s["memory_delta"]["counters"][metric] == row[f"{phase}_delta_{metric}"] for s in samples), "point allocation mismatch")
    reference = raw_points["old-retained"]
    require(old_api["provenance"]["pocketic_sha256"] == new_api["provenance"]["pocketic_sha256"]
            == reference["provenance"]["pocketic_sha256"], "API and point PocketIC binaries differ")
    for raw in raw_points.values():
        require(oracle(raw) == oracle(reference), "point request/result mismatch")
        for field in ("runner_sha256", "runner_sources", "pocketic_sha256", "pocketic_version"):
            require(raw["provenance"][field] == reference["provenance"][field], f"RSX runtime mismatch: {field}")
    previous_points = {}
    if args.previous_points:
        for placement in PLACEMENTS:
            path = args.previous_points / f"new-{placement}/results.json"
            raw = read_json(path)
            groups = verify_points(raw)
            require(raw["placement"] == placement and raw["provenance"]["artifact"]["target"] == "wasm64", "checkpoint placement/target differs")
            require(oracle(raw) == oracle(reference), "checkpoint request/result/neighbor/length mismatch")
            for field in ("metric", "workload"):
                require(raw[field] == reference[field], f"checkpoint {field} differs")
            for field in ("runner_sha256", "runner_sources", "pocketic_sha256", "pocketic_version"):
                require(raw["provenance"][field] == reference["provenance"][field], f"checkpoint runtime mismatch: {field}")
            previous_points[placement] = (path, raw, groups, digest(path))
    upstream = {}
    if args.upstream:
        for kind in ("direct", "managed"):
            path = args.upstream / f"upstream-{kind}/results.json"
            raw = read_json(path)
            groups = verify_points(raw)
            require(oracle(raw) == oracle(reference), "upstream logical oracle does not match RSX")
            require(raw["workload"]["trace_sha256"] == reference["workload"]["trace_sha256"], "upstream trace differs")
            require(raw["provenance"]["pocketic_sha256"] == reference["provenance"]["pocketic_sha256"], "upstream PocketIC differs")
            require(raw["provenance"]["artifact"]["target"] == "wasm32", "unexpected upstream target")
            upstream[kind] = (path, raw, groups)

    def link(label, path):
        return f"[{label}]({os.path.relpath((ROOT / path).resolve(), output.parent)})"

    lines = ["# Store and collection optimization comparison", ""]
    if args.self_check:
        lines += ["**GENERATOR SELF-CHECK ONLY: historical rejected input, not accepted optimization results.**", ""]
    lines += [f"The full suite has **{improved:,} improved, {regressed:,} regressed and {len(apis)-improved-regressed:,} unchanged rows** out of {len(apis):,}; {api_info['samples']:,} verified samples, three trials per row. These counts weight every case equally and are not an aggregate application speedup.", "",
        "Instructions are measured method-body intervals: body includes root admission/finalization; inner includes service and collection work. Candid, host snapshots and verification are excluded. These are not whole IC-call totals. Multi-message cases sum their bounded calls; batch 32 is one call containing 32 operations.", "",
        "## Persisted 100,000-entry Map", "", "The point fixture restores one fully verified spaced-key map before every measured update. Medians cover eight hit/insert positions and four misses; the separately labeled key 651 historical split candidate is excluded from those distributions. A candidate label does not assert the current tree shape.", "",
        "| Placement | Case | Old body / inner | Final body / inner | Body change |", "|---|---|---:|---:|---:|"]
    point_cases = [("lookup-hit", "Hit median"), ("lookup-miss", "Miss median"), ("insert-new", "One-insert median"),
                   ("insert-new-rank-99999", "Tail insert"), ("insert-new-split-candidate-rank-325", "Historical split candidate"),
                   *[(f"insert-new-batch32-{p}", f"Batch 32 {p} total") for p in ("neighbor", "scatter", "append")]]
    for placement in PLACEMENTS:
        for case, label in point_cases:
            values = {}
            for phase in ("old", "new"):
                for metric in ("instructions", "loop_instructions"):
                    values[phase, metric] = (point_value(grouped_points[f"{phase}-{placement}"], case, metric)
                        if case in ("lookup-hit", "lookup-miss", "insert-new") else point[placement, case][f"{phase}_{metric}"])
            pairs = [f"{number(values[p, 'instructions'])} / {number(values[p, 'loop_instructions'])}" for p in ("old", "new")]
            lines.append(f"| {placement} | {label} | {' | '.join(pairs)} | {change(values['old','instructions'], values['new','instructions'])} |")
    lines += ["", "Net committed allocation changes for tail / historical split-candidate inserts (blocks, bytes): " + "; ".join(
        f"{p} " + ", ".join(f"{label}: {number(point[p,c]['old_delta_allocated_blocks'])}/{number(point[p,c]['old_delta_allocated_block_bytes'])} → {number(point[p,c]['new_delta_allocated_blocks'])}/{number(point[p,c]['new_delta_allocated_block_bytes'])}"
        for c,label in (("insert-new-rank-99999","tail"),("insert-new-split-candidate-rank-325","candidate"))) for p in PLACEMENTS) + ". Net counters do not measure allocation/free traffic.", ""]
    if previous_points:
        lines += ["## Immediate point checkpoint → final", "",
            "This checkpoint contributes only the matched 52-case Map point matrix per placement. Its separate 16-cohort gate is not a full API suite. Body and inner columns use the same measured intervals as above.", "",
            "| Placement | Case | Checkpoint body / inner | Final body / inner | Body / inner change |", "|---|---|---:|---:|---:|"]
        for placement in PLACEMENTS:
            before, after = previous_points[placement][2], grouped_points[f"new-{placement}"]
            for case, label in point_cases:
                old = [point_case_value(before, case, m) for m in ("instructions", "loop_instructions")]
                new = [point_case_value(after, case, m) for m in ("instructions", "loop_instructions")]
                pair = lambda values: " / ".join(number(v) for v in values)
                lines.append(f"| {placement} | {label} | {pair(old)} | {pair(new)} | {change(old[0],new[0])} / {change(old[1],new[1])} |")
        lines.append("")
    if upstream:
        lines += ["## Upstream stable-structures reference", "",
            "Each value is median body / inner instructions; the original, checkpoint and final RSX cohorts share their root-scoped intervals.", "",
            "| Implementation | Target / placement | Hit body / inner | Miss body / inner | One-insert body / inner |", "|---|---|---:|---:|---:|"]
        cohorts = [(f"Original RSX {p}", f"wasm64 / {p}", grouped_points[f"old-{p}"]) for p in PLACEMENTS]
        cohorts += [(f"Checkpoint RSX {p}", f"wasm64 / {p}", previous_points[p][2]) for p in previous_points]
        cohorts += [(f"Final RSX {p}", f"wasm64 / {p}", grouped_points[f"new-{p}"]) for p in PLACEMENTS]
        cohorts += [(f"Upstream {k}", "wasm32 / stable", value[2]) for k,value in upstream.items()]
        for name, target, groups in cohorts:
            lines.append(f"| {name} | {target} | " + " | ".join(" / ".join(number(point_value(groups,o,m)) for m in ("instructions","loop_instructions")) for o in ("lookup-hit","lookup-miss","insert-new")) + " |")
        lines += ["", "All 52 logical requests and their returned values/checksums, inserted-key/neighbor checks and population lengths match across the three-trial fixtures, on the same PocketIC binary and key trace. The runners and implementations differ: upstream uses a thread-local BTreeMap, directly on stable memory or through MemoryManager; RSX includes rooted module access, ownership and lifetime machinery. Wasm32 versus wasm64 and these different guarantees prevent attributing a gap solely to the tree algorithm. Upstream is a measured reference, not a drop-in equivalent.", ""]
    lines += ["## Map API across sizes", "", "This API fixture has its own fixed probe keys; its single-key rows differ from the preceding multi-position distributions. Values are body totals: old → final (change).", "",
              "| Entries | Case | Messages | Retained | Stable |", "|---:|---|---:|---:|---:|"]
    for size in (100, 10_000, 100_000):
        for operation in ("get_hit_single", "put_new_single", "put_existing_single", "iter_full", "keys_full", "clear_all_bounded1024"):
            rr = [api["map",p,size,operation] for p in PLACEMENTS]
            require(rr[0]["messages"] == rr[1]["messages"], "placement message counts differ")
            lines.append(f"| {size:,} | {operation} | {number(rr[0]['messages'])} | {' | '.join(transition(r) for r in rr)} |")
    representatives = {"map":("get_hit_single","put_new_single"), "set":("contains-hit-32","insert-new-one"),
        "deque":("get_hit_single","push_back_single"), "history-ring":("get_hit_single","push_overwrite_single"),
        "append-log":("get_hit_single","append_single"), "node-store":("get-single","insert-single"),
        "rtree":("search-point-hit","insert-single"), "cell":("get","set_same_size"), "blob":("read_range_middle128","append_chunk16000")}
    lines += ["", "## Representative operations across collections", "", "Population is 100,000 entries, or 100,000 bytes for Cell/Blob. Values are body totals; the declared operation count/unit prevents interpreting a 32-key or byte operation as a single lookup.", "",
              "| Collection | Case | Count / unit | Retained old → final | Stable old → final |", "|---|---|---:|---:|---:|"]
    for kind in KINDS:
        for operation in representatives[kind]:
            rr = [api[kind,p,100_000,operation] for p in PLACEMENTS]
            require((rr[0]['operations'],rr[0]['unit']) == (rr[1]['operations'],rr[1]['unit']), "placement units differ")
            lines.append(f"| {kind} | {operation} | {number(rr[0]['operations'])} / {rr[0]['unit']} | {' | '.join(transition(r) for r in rr)} |")
    lines += ["", "## Regressions", "", "Material rows below have either ≥5% and ≥10,000 additional body instructions, or ≥1,000,000 additional instructions. Selection combines the five largest absolute and five largest percentage regressions, without counting a row twice. All remaining cases are in the full report.", "",
              "| Collection / placement | Size | Case | Messages | Old body | Final body | Change |", "|---|---:|---|---:|---:|---:|---:|"]
    material = [r for r in apis if r['new_instructions'] > r['old_instructions'] and
        ((r['percent_instructions'] >= 5 and r['new_instructions']-r['old_instructions'] >= 10_000) or r['new_instructions']-r['old_instructions'] >= 1_000_000)]
    selected = {}
    for metric in (lambda r:r['new_instructions']-r['old_instructions'], lambda r:r['percent_instructions']):
        for row in sorted(material, key=lambda r:(-metric(r),key(r)))[:5]:selected[key(row)] = row
    for row in selected.values():
        lines.append(f"| {row['kind']} / {row['placement']} | {number(row['size'])} | {row['operation']} | {number(row['messages'])} | {number(row['old_instructions'])} | {number(row['new_instructions'])} | {change(row['old_instructions'],row['new_instructions'])} |")
    if not selected:lines.append("| — | — | No rows meet the stated threshold | — | — | — | — |")
    lines += ["", "## Memory after population", "", "100,000 entries or Cell/Blob bytes. Values are old → final committed bytes. Allocated Store bytes and IC capacities are different, overlapping measures; do not sum them. No dirty-page, temporary peak or cycle measurements are claimed.", "",
              "| Collection | Placement | Allocated Store bytes | Wasm capacity | Stable capacity |", "|---|---|---:|---:|---:|"]
    for kind in KINDS:
        for placement in PLACEMENTS:
            memories = [m[kind,placement,100_000] for m in (old_memory,new_memory)]
            metrics = [dict(m['state']['counters']) for m in memories]
            pairs = [f"{number(metrics[0]['allocated_block_bytes'])} → {number(metrics[1]['allocated_block_bytes'])}"]
            pairs += [f"{number(memories[0][name])} → {number(memories[1][name])}" for name in ('wasm_capacity_bytes','stable_capacity_bytes')]
            lines.append(f"| {kind} | {placement} | {' | '.join(pairs)} |")
    lines += ["", "## Evidence", "",
        f"{link('Full API report',full_report)}; {link('API comparison CSV',args.api_csv)}; {link('API provenance JSON',args.api_json)}; {link('point comparison CSV',args.points_csv)}; {link('point provenance JSON',args.points_json)}. Source checksums, compiler inputs and artifact hashes remain with those frozen runs. This generator cross-checks every displayed/CSV median against the raw samples and requires the point and API Map artifact hashes to match.", "",
        "Raw API runs: " + "; ".join(link(phase,api_info[phase]['path']) for phase in ('baseline','candidate')) + ". Point runs: " + "; ".join(link(label,e['path']) for label,e in sorted(point_info['evidence'].items())) + "."]
    if upstream:lines += ["", "Upstream raw runs: " + "; ".join(link(kind,value[0]) for kind,value in upstream.items()) + ". Their embedded provenance records the wasm32 builds and source hashes."]
    if previous_points:
        lines += ["", "Immediate checkpoint raw runs (point-only): " + "; ".join(link(p,value[0]) + f" (`{value[3]}`)" for p,value in previous_points.items()) + ". Their embedded provenance records source and artifact hashes; no matching full-suite artifact is assumed."]
    lines += ["", f"Generator SHA-256: `{digest(__file__)}`. API CSV/JSON: `{digest(args.api_csv)}` / `{digest(args.api_json)}`. Point CSV/JSON: `{digest(args.points_csv)}` / `{digest(args.points_json)}`.", ""]
    require(len(lines) <= 200, f"curated report too long: {len(lines)} lines")
    output.parent.mkdir(parents=True,exist_ok=True)
    with output.open('x') as stream:stream.write('\n'.join(lines))
    print(f"PASS: {len(apis)} API rows, {len(points)} point rows; {len(lines)} report lines; {output}")


if __name__ == '__main__':
    main()
