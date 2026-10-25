#!/usr/bin/env python3
"""Strict round-8 comparisons against the accepted 114639 gzip control.

Canonical bench/run.sh owns measurements, archives and cleanup. This adapter only
reads completed archives and writes a new comparison directory. Historical
reporters remain unchanged. Screens are explicitly one candidate trial versus
three control trials; confirmations/full suites use three versus three.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
from statistics import median

from suite_adapter import load_selected

ROOT = Path(__file__).resolve().parents[4]
PIN_SHA = "29915129f38807f9593e1a54a1d9441d9bf45139d3c0c191c7a85dcc828a8483"
METRICS = ("instructions", "loop_instructions")
FIELDS = ("kind", "placement", "size", "operation")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def local(path):
    path = Path(path).resolve()
    require(path.is_relative_to(ROOT) and path.is_file(), f"missing repository-local input: {path}")
    return path


def sha(path):
    with local(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path):
    return json.loads(local(path).read_text())


def record(path):
    path = local(path)
    return {"path": str(path.relative_to(ROOT)), "sha256": sha(path), "bytes": path.stat().st_size}


def baseline_metadata(path):
    require(sha(path) == PIN_SHA, "baseline metadata is not the exact reviewed round-8 pin")
    pin = read(path)
    for name, expected in pin["inputs"].items():
        require(sha(ROOT / name) == expected, "pinned baseline input changed: " + name)
    return pin


def fixture_sources(manifest):
    return {name: value for name, value in manifest.items() if not name.startswith("../")}


def require_fixture(manifest, pin, *, candidate=False):
    field = "candidate_benchmark_source_sha256" if candidate else "benchmark_source_sha256"
    require(fixture_sources(manifest) == pin[field], "benchmark runner/protocol/fixture/catalog/tooling source differs from reviewed pin")


def full_cohorts(pin):
    return [(kind, placement, size) for kind in pin["baseline_kinds"]
            for placement in ("retained", "stable") for size in (100, 10000, 100000)]


def load_baseline(path):
    pin = baseline_metadata(path)
    raw_path = ROOT / pin["baseline_api"]
    raw, groups, inventory, evidence = load_selected(raw_path, full_cohorts(pin), 3)
    require(len(groups) == pin["baseline_case_rows"] and len(raw["samples"]) == pin["baseline_samples"], "baseline case/sample pin differs")
    require(len(raw["provenance"]["source_manifest"]) == pin["baseline_source_inputs"], "baseline source-count pin differs")
    require(raw["provenance"]["runner_sha256"] == pin["runner_sha256"], "baseline runner pin differs")
    require({f"artifacts/api/{name}.wasm": entry["sha256"] for name, entry in raw["artifacts"].items()} == pin["baseline_wasms"], "baseline Wasm pin differs")
    require_fixture(raw["provenance"]["source_manifest"], pin)
    proof = {"raw": record(raw_path), "metadata": record(path), "commit": pin["baseline_commit"],
             "evidence": [record(p) for p in sorted(set(evidence))]}
    return raw, groups, inventory, proof


def compatible(candidate, baseline, candidate_inventory, baseline_inventory, pin):
    for field in ("metric", "memory_metric", "fixture"):
        require(candidate[field] == baseline[field], "measurement/workload differs: " + field)
    # One reviewed description successor only; never mutate either raw input.
    wording = pin["editorial_successor"]
    field = wording["workload_field"]
    expected = dict(baseline["workload"])
    require(expected[field] == wording["old_text"], "baseline workload wording differs from reviewed predecessor")
    expected[field] = wording["new_text"]
    require(candidate["workload"] == expected, "measurement/workload differs beyond reviewed wording")
    for field in ("pocketic_sha256", "pocketic_version", "toolchain"):
        require(candidate["provenance"][field] == baseline["provenance"][field], "runner/runtime differs: " + field)
    require(baseline["provenance"]["runner_sha256"] == pin["runner_sha256"]
            and candidate["provenance"]["runner_sha256"] == pin["candidate_runner_sha256"],
            "runner/runtime differs from exact reviewed binary pair")
    require_fixture(baseline["provenance"]["source_manifest"], pin)
    require_fixture(candidate["provenance"]["source_manifest"], pin, candidate=True)
    require(candidate_inventory == baseline_inventory, "frozen catalog/oracle coverage differs")


def logical_request(value, node_store):
    """Only NodeStore handle bytes vary; their counts and encoded widths stay exact."""
    if isinstance(value, list):
        return [logical_request(item, node_store) for item in value]
    if not isinstance(value, dict):
        return value
    result = {}
    for key, item in value.items():
        if node_store and key == "ids":
            require(isinstance(item, list) and all(isinstance(identity, list) and all(type(b) is int and 0 <= b <= 255 for b in identity) for identity in item), "invalid opaque NodeStore request identity")
            result[key] = {"opaque_node_id_widths": [len(identity) for identity in item]}
        else:
            result[key] = logical_request(item, node_store)
    return result


def request_contract(sample):
    node_store = sample["kind"] == "node-store"
    result = {field: sample[field] for field in ("operations", "unit", "messages", "methods", "read") if field in sample}
    for field in ("prepare", "finalize", "checks"):
        if field in sample:
            result[field] = logical_request(sample[field], node_store)
    result["entries"] = [sample[field]["state"]["entries"] for field in ("memory_before", "memory_after")]
    result["steps"] = []
    for step in sample["steps"]:
        row = {"entries": [step[field]["state"]["entries"] for field in ("memory_before", "memory_after")]}
        if "request" in step:
            row["request"] = logical_request(step["request"], node_store)
        result["steps"].append(row)
    return result


def repeated(values):
    return all(value == values[0] for value in values) if len(values) > 1 else None


def spread(values):
    return max(values) - min(values) if len(values) > 1 else None


def flatten(snapshot):
    result = {"capacity." + name: snapshot[name] for name in ("wasm_capacity_bytes", "stable_capacity_bytes", "total_capacity_bytes")}
    counters = snapshot["state"]["counters"]
    require(len(dict(counters)) == len(counters), "duplicate memory counter")
    result.update({"counter." + name: value for name, value in counters})
    result["state.entries"] = snapshot["state"]["entries"]
    return result


def snapshots(sample, when):
    if when != "max_observed":
        return [sample["memory_" + when]]
    return [sample["memory_before"], sample["memory_after"],
            *[step[field] for step in sample["steps"] for field in ("memory_before", "memory_after")]]


def memory_values(samples, when, metric):
    values = []
    for sample in samples:
        observed = [flatten(snapshot).get(metric) for snapshot in snapshots(sample, when)]
        require(all(v is None for v in observed) or all(type(v) is int and v >= 0 for v in observed), "memory availability changes within measured boundaries")
        values.append(max(observed) if observed[0] is not None else None)
    require(all(v is None for v in values) or all(v is not None for v in values), "memory availability changes between trials")
    return values


def memory_change(old, new):
    if old is None and new is None:
        return "unavailable"
    if old is None:
        return "added metric"
    if new is None:
        return "removed metric"
    return "unchanged" if new == old else "increased" if new > old else "decreased"


def memory_comparison(key, old, new, when):
    metrics = set().union(*(flatten(snapshot).keys() for sample in old + new for snapshot in snapshots(sample, when)))
    rows = []
    for metric in sorted(metrics):
        a, b = memory_values(old, when, metric), memory_values(new, when, metric)
        av, bv = median(a) if a[0] is not None else None, median(b) if b[0] is not None else None
        rows.append(dict(zip(FIELDS, key), snapshot=when, metric=metric, old=av, new=bv,
                         delta=bv-av if av is not None and bv is not None else None, change=memory_change(av, bv),
                         reference_trials=len(old), candidate_trials=len(new), old_repeated=repeated(a), new_repeated=repeated(b),
                         old_min=min(a) if av is not None else None, old_max=max(a) if av is not None else None,
                         new_min=min(b) if bv is not None else None, new_max=max(b) if bv is not None else None))
    return rows


def calculate(candidate, baseline):
    require(candidate and candidate.keys() <= baseline.keys(), "candidate cases absent from baseline")
    instructions, memory, population, repetition = [], [], [], []
    for key, new in sorted(candidate.items()):
        old = baseline[key]
        require(len(old) == 3 and len(new) in (1, 3), "expected one/three candidate trials against three control trials")
        expected = request_contract(old[0])
        require(all(request_contract(sample) == expected for sample in old + new), f"logical request/operation/entry contract differs: {key}")
        row = dict(zip(FIELDS, key), reference_trials=len(old), candidate_trials=len(new),
                   **{field: new[0][field] for field in ("operations", "unit", "messages")})
        repeat = dict(zip(FIELDS, key), trials=len(new))
        for metric in METRICS:
            a, b = [sample[metric] for sample in old], [sample[metric] for sample in new]
            av, bv = median(a), median(b)
            row.update({"old_" + metric: av, "new_" + metric: bv, "delta_" + metric: bv-av,
                        "percent_" + metric: 100*(bv-av)/av if av else None,
                        "old_" + metric + "_min": min(a), "old_" + metric + "_max": max(a),
                        "new_" + metric + "_min": min(b), "new_" + metric + "_max": max(b),
                        "old_" + metric + "_spread": spread(a), "new_" + metric + "_spread": spread(b)})
            repeat[metric + "_spread"] = spread(b)
        for field in ("memory_before", "memory_after", "steps"):
            repeat[field + "_repeated"] = repeated([sample[field] for sample in new])
        instructions.append(row)
        repetition.append(repeat)
        for when in ("before", "after", "max_observed"):
            own = memory_comparison(key, old, new, when)
            memory.extend(own)
            if key[3] == "populate" and when == "after":
                population.extend(own)
    residuals = [row for row in instructions if any(row["delta_" + metric] > 0 for metric in METRICS)]
    changes = [row for row in memory if row["change"] not in ("unchanged", "unavailable")]
    tables = {"instructions.csv": instructions, "regressions.csv": residuals, "population-memory.csv": population,
              "operation-memory.csv": memory, "memory-changes.csv": changes, "repetition.csv": repetition}
    counts = {metric: {"improved": sum(r["delta_" + metric] < 0 for r in instructions),
                       "regressed": sum(r["delta_" + metric] > 0 for r in instructions),
                       "unchanged": sum(r["delta_" + metric] == 0 for r in instructions)} for metric in METRICS}
    repeated_run = all(len(samples) == 3 for samples in candidate.values())
    summary = {"cases": len(candidate), "samples": sum(map(len, candidate.values())), "counts": counts,
               "body_or_inner_regressions": len(residuals), "repetition_established": repeated_run,
               "exact_instruction_repetition": all(r[m + "_spread"] == 0 for r in repetition for m in METRICS) if repeated_run else None,
               "exact_memory_repetition": all(r["memory_before_repeated"] and r["memory_after_repeated"] for r in repetition) if repeated_run else None,
               "exact_step_repetition": all(r["steps_repeated"] for r in repetition) if repeated_run else None,
               "memory": {name: sum(row["change"] == name for row in memory)
                          for name in ("unchanged", "increased", "decreased", "added metric", "removed metric", "unavailable")}}
    return summary, tables


def csv_bytes(rows, fields):
    stream = io.StringIO(newline="")
    writer = csv.DictWriter(stream, fields, lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue().encode()


def compare(args):
    pin = baseline_metadata(args.baseline_metadata)
    full = full_cohorts(pin)
    if args.mode == "full":
        require(args.profile is None, "full mode derives the complete cohort set; omit --profile")
        selected, trials = full, 3
    else:
        require(args.profile is not None, "screen/confirm requires an explicit frozen profile")
        selected, trials = read(args.profile), 1 if args.mode == "screen" else 3
        require({tuple(row) for row in selected} <= set(full), "profile includes cohorts outside control")
        require({row[2] for row in selected} == {100, 10000, 100000},
                "round-8 screen/confirm profiles require all three sizes: 100, 10000, 100000")
    baseline, old, baseline_inventory, baseline_proof = load_baseline(args.baseline_metadata)
    raw, new, inventory, evidence = load_selected(args.candidate, selected, trials)
    compatible(raw, baseline, inventory, baseline_inventory, pin)
    summary, tables = calculate(new, old)
    identity = getattr(args, "candidate_metadata", None)
    if identity:
        require(isinstance(read(identity), dict), "candidate metadata must be a JSON object")
    summary.update(schema_version=1, status="complete", mode=args.mode, trials=trials, cohorts=selected,
                   scope="full 13-family three-trial suite" if args.mode == "full" else f"{len(selected)}-cohort " + ("EXPLORATORY one-trial screen versus three control trials" if trials == 1 else "three-trial focused confirmation"),
                   baseline=baseline_proof, candidate=record(args.candidate),
                   candidate_evidence=[record(p) for p in sorted(set(evidence))],
                   tool_inputs=[record(Path(__file__)), record(Path(__file__).with_name("suite_adapter.py"))],
                   profile=record(args.profile) if args.profile else None,
                   candidate_metadata=record(identity) if identity else None,
                   candidate_metadata_scope="Optional owner-supplied experiment context; compiled archives and execution receipts remain the measured-source proof.",
                   editorial_successor=pin["editorial_successor"],
                   oracle_policy="Exact pinned runner binary pair and reviewed description-only source successor; protocol/fixture/catalog, requests/operations/entry counts and verified per-run logical oracles are unchanged. Opaque NodeStore identity bytes are not cross-layout values; unordered Hash/RTree results and spatial visited counts retain the frozen runner's existing semantics.",
                   memory_scope="Committed before/after and maximum observed message-boundary snapshots, not allocation traffic, intra-call peaks or dirty pages.", tables={})
    encoded = {}
    for name, rows in tables.items():
        template = tables["instructions.csv"] if name == "regressions.csv" else tables["operation-memory.csv"] if name == "memory-changes.csv" else rows
        fields = list(template[0])
        encoded[name] = csv_bytes(rows, fields)
        summary["tables"][name] = {"rows": len(rows), "sha256": hashlib.sha256(encoded[name]).hexdigest()}
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "comparison output must be a new repository directory")
    output.mkdir(parents=True)
    for name, content in encoded.items():
        (output / name).write_bytes(content)
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({key: summary[key] for key in ("scope", "cases", "samples", "counts", "body_or_inner_regressions")}))
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline-metadata", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--profile", type=Path)
    parser.add_argument("--candidate-metadata", type=Path, help="optional frozen candidate.json context; no acceptance inference")
    parser.add_argument("--mode", choices=("screen", "confirm", "full"), required=True)
    parser.add_argument("--output", type=Path, required=True)
    compare(parser.parse_args())


if __name__ == "__main__":
    main()
