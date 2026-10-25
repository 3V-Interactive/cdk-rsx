#!/usr/bin/env python3
"""Strict full-suite comparison for the application-trial SDK fixes.

This does not build or execute benchmarks. The canonical bench runner owns the
new samples. Existing frozen readers validate complete archives before the
unchanged comparison arithmetic is reused; historical baseline pins are not
modified to accommodate this distinct experiment.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sys
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parents[4]
REPORTING = ROOT / "research/experiments/2026-10-17-round8/reporting"
sys.path.insert(0, str(REPORTING))
from matched import calculate, csv_bytes, fixture_sources, memory_comparison, record, require
from suite_adapter import load_selected

BASELINE = None
CONTROL = ROOT / "research/artifacts/2026-10-17-trial-fixes/performance"


def archived_source(raw_path, name):
    archive_path = Path(raw_path).resolve().parent.parent / "source-inputs.tar.gz"
    with tarfile.open(archive_path, "r:gz") as archive:
        member = archive.extractfile("inputs/" + name)
        require(member is not None, "archived source absent: " + name)
        return member.read()


def archived_wasm_flags(raw_path):
    return tomllib.loads(archived_source(raw_path, "_parent/ver1/.cargo/config.toml").decode())["target"]["wasm64-unknown-unknown"]


def compatible_benchmark_sources(old_raw, new_raw, candidate):
    old = fixture_sources(old_raw["provenance"]["source_manifest"])
    new = fixture_sources(new_raw["provenance"]["source_manifest"])
    old_lock, new_lock = old.pop("Cargo.lock"), new.pop("Cargo.lock")
    require(old == new, "benchmark fixture/runner/protocol/catalog/tooling source differs")
    if old_lock == new_lock:
        return None
    before = tomllib.loads(archived_source(BASELINE, "Cargo.lock").decode())
    after = tomllib.loads(archived_source(candidate, "Cargo.lock").decode())
    for package in before["package"]:
        if package["name"] == "cdk-rsx-store":
            require("ic_principal" not in package["dependencies"], "baseline already has expected new edge")
            package["dependencies"] = sorted(package["dependencies"] + ["ic_principal"])
    require(before == after, "lockfile differs beyond the existing Store-to-ic_principal dependency edge")
    return {"file": "bench/Cargo.lock", "old_sha256": old_lock, "new_sha256": new_lock,
            "change": "cdk-rsx-store enables its existing ic_principal dependency through the SDK Principal default; package/version set unchanged"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--singleton-screen", action="store_true", help="Explicit two-family/two-size diagnostic screen; never a full-suite acceptance")
    args = parser.parse_args()
    global BASELINE
    pin = json.loads((CONTROL / "plan.json").read_text())
    BASELINE = ROOT / pin["baseline_api"]
    require(hashlib.sha256(BASELINE.read_bytes()).hexdigest() == pin["baseline_raw_sha256"],
            "frozen baseline control bytes changed")
    full_kinds = ("map", "set", "deque", "history-ring", "append-log", "node-store",
                  "rtree", "cell", "blob", "radix-map", "hash-map", "hash-set", "bloom-filter")
    full = [(kind, placement, size) for kind in full_kinds
            for placement in ("retained", "stable") for size in (100, 10000, 100000)]
    old_raw, old, old_inventory, old_evidence = load_selected(BASELINE, full, 3)
    selected_profile = [(kind, placement, size) for kind in ("cell", "map")
        for placement in ("retained", "stable") for size in (100, 10000)] if args.singleton_screen else pin["profile"]
    new_raw, new, new_inventory, new_evidence = load_selected(args.candidate, selected_profile, 3)
    for field in ("metric", "memory_metric", "fixture", "workload"):
        require(new_raw[field] == old_raw[field], "measurement contract differs: " + field)
    for field in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain"):
        require(new_raw["provenance"][field] == old_raw["provenance"][field],
                "runtime/compiler control differs: " + field)
    require(old_raw["provenance"]["runner_sha256"] == pin["baseline_runner_sha256"], "runner pin differs")
    require(old_raw["provenance"]["pocketic_sha256"] == pin["pocketic_sha256"], "server pin differs")
    reviewed_lock_edge = compatible_benchmark_sources(old_raw, new_raw, args.candidate)
    require(old_inventory == new_inventory, "coverage/catalog differs")
    wasm_flags = archived_wasm_flags(BASELINE)
    require(wasm_flags == archived_wasm_flags(args.candidate), "canonical Wasm target flags differ")
    require(all(sample["implementation"] == f'{sample["kind"]}-{sample["placement"]}'
                for raw in (old_raw, new_raw) for sample in raw["samples"]),
            "sample implementation identity differs")
    selected_old_groups = {key: old[key] for key in new}
    summary, tables = calculate(new, selected_old_groups)
    for name in ("population-memory.csv", "operation-memory.csv", "memory-changes.csv"):
        for row in tables[name]:
            row["percent"] = 100 * row["delta"] / row["old"] if row["old"] and row["delta"] is not None else None
    expected_cases = sum(len(new_inventory["case_catalog"][kind]) for kind, _, _ in selected_profile) if args.singleton_screen else pin["case_count"]
    require(summary["cases"] == expected_cases and summary["samples"] == expected_cases * 3,
            "selected case/sample count differs")

    # Keep every measured message, including long population/clear/copy cases.
    # Per-trial full-step equality remains in the reused repetition table.
    step_rows = []
    step_memory_changes = []
    step_memory_counts = {name: 0 for name in
        ("unchanged", "increased", "decreased", "added metric", "removed metric", "unavailable")}
    for key, samples in sorted(new.items()):
        before = old[key]
        require(all(len(sample["steps"]) == len(samples[0]["steps"])
                    for sample in before + samples), f"step count differs: {key}")
        for index in range(len(samples[0]["steps"])):
            row = dict(zip(("kind", "placement", "size", "operation"), key), step=index)
            for metric in ("instructions", "loop_instructions"):
                old_values = [sample["steps"][index][metric] for sample in before]
                new_values = [sample["steps"][index][metric] for sample in samples]
                row.update({"old_" + metric: sorted(old_values)[1],
                            "new_" + metric: sorted(new_values)[1],
                            "delta_" + metric: sorted(new_values)[1] - sorted(old_values)[1],
                            "percent_" + metric: 100 * (sorted(new_values)[1] - sorted(old_values)[1]) / sorted(old_values)[1] if sorted(old_values)[1] else None,
                            "old_" + metric + "_spread": max(old_values) - min(old_values),
                            "new_" + metric + "_spread": max(new_values) - min(new_values)})
            step_rows.append(row)
            for when in ("before", "after"):
                memory_rows = memory_comparison(key, [s["steps"][index] for s in before],
                    [s["steps"][index] for s in samples], when)
                for memory in memory_rows:
                    step_memory_counts[memory["change"]] += 1
                    if memory["change"] not in ("unchanged", "unavailable"):
                        memory.update(step=index, percent=100 * memory["delta"] / memory["old"]
                            if memory["old"] and memory["delta"] is not None else None)
                        step_memory_changes.append(memory)
    tables["steps.csv"] = step_rows
    tables["step-memory-changes.csv"] = step_memory_changes
    summary["step_memory"] = step_memory_counts
    summary["step_counts"] = {metric: {"improved": sum(row["delta_" + metric] < 0 for row in step_rows),
        "unchanged": sum(row["delta_" + metric] == 0 for row in step_rows),
        "regressed": sum(row["delta_" + metric] > 0 for row in step_rows)}
        for metric in ("instructions", "loop_instructions")}
    tables["artifacts.csv"] = [dict(implementation=name,
        old_bytes=old_raw["artifacts"][name]["bytes"], new_bytes=artifact["bytes"],
        delta_bytes=artifact["bytes"] - old_raw["artifacts"][name]["bytes"],
        old_sha256=old_raw["artifacts"][name]["sha256"], new_sha256=artifact["sha256"])
        for name, artifact in sorted(new_raw["artifacts"].items())]
    old_sources = old_raw["provenance"]["source_manifest"]
    new_sources = new_raw["provenance"]["source_manifest"]
    changed_sources = [dict(path=path, old_sha256=old_sources.get(path), new_sha256=new_sources.get(path))
                       for path in sorted(old_sources.keys() | new_sources.keys())
                       if old_sources.get(path) != new_sources.get(path)]
    selected_old = [old[key] for key in new]
    summary["baseline_exact_instruction_repetition"] = all(
        len({sample[metric] for sample in samples}) == 1
        for samples in selected_old for metric in ("instructions", "loop_instructions"))
    summary["baseline_exact_memory_repetition"] = all(
        all(sample[field] == samples[0][field] for sample in samples)
        for samples in selected_old for field in ("memory_before", "memory_after"))
    summary["baseline_exact_step_repetition"] = all(
        all(sample["steps"] == samples[0]["steps"] for sample in samples)
        for samples in selected_old)
    summary.update(
        schema_version=1,
        status="complete",
        comparison="Fresh exact three-trial 976a31e baseline versus freshly measured three-trial candidate",
        scope="Diagnostic singleton screen: Cell/Map at100/10000, both placements, complete selected catalogs; not full-suite acceptance" if args.singleton_screen else "Full thirteen-family matrix, 100/10000/100000 entries/bytes/capacity, retained and stable; complete catalogs",
        profile=selected_profile,
        baseline=record(BASELINE), candidate=record(args.candidate),
        plan=record(CONTROL / "plan.json"),
        runtime_controls={field: new_raw["provenance"][field]
                          for field in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain")},
        canonical_wasm_target=wasm_flags,
        reviewed_lock_edge=reviewed_lock_edge,
        changed_source_inputs=changed_sources,
        oracle_policy="Identical fixture/runner/protocol/catalog sources and exact runner binary; only the reviewed existing-dependency lockfile edge differs among benchmark inputs. Every sample passed the existing logical oracles. Requests, operations and entry counts match after only opaque NodeStore identity bytes are normalized by encoded width.",
        memory_scope="Committed before/after and maximum observed message-boundary snapshots; excludes allocation traffic, transient peak, stack high-water and dirty-region charges.",
        baseline_evidence=[record(path) for path in old_evidence],
        candidate_evidence=[record(path) for path in new_evidence],
        comparator_inputs=[record(Path(__file__)), record(REPORTING / "matched.py"),
                           record(REPORTING / "suite_adapter.py")],
        per_message_steps=len(step_rows),
        tables={},
    )
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "output must be a new repository directory")
    output.mkdir(parents=True)
    for name, rows in tables.items():
        template = (tables["instructions.csv"] if name == "regressions.csv" else
                    tables["operation-memory.csv"] if name == "memory-changes.csv" else
                    [dict(tables["operation-memory.csv"][0], step=0)]
                        if name == "step-memory-changes.csv" and not rows else rows)
        encoded = csv_bytes(rows, list(template[0]))
        (output / name).write_bytes(encoded)
        summary["tables"][name] = {"rows": len(rows), "sha256": hashlib.sha256(encoded).hexdigest()}
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({field: summary[field] for field in
                     ("cases", "samples", "counts", "body_or_inner_regressions", "memory",
                      "exact_instruction_repetition", "exact_memory_repetition", "exact_step_repetition")}))


if __name__ == "__main__":
    main()
