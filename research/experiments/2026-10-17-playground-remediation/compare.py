#!/usr/bin/env python3
"""Strict focused comparison against the published round-eight final control.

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

ROOT = Path(__file__).resolve().parents[3]
REPORTING = ROOT / "research/experiments/2026-10-17-round8/reporting"
sys.path.insert(0, str(REPORTING))
from matched import calculate, csv_bytes, fixture_sources, record, require
from suite_adapter import load_selected

BASELINE = ROOT / "bench/results/2026-10-17-141508/merged/api.json.gz"
CONTROL = ROOT / "research/artifacts/2026-10-17-playground-remediation/performance"


def archived_wasm_flags(raw_path):
    archive_path = Path(raw_path).resolve().parent.parent / "source-inputs.tar.gz"
    with tarfile.open(archive_path, "r:gz") as archive:
        member = archive.extractfile("inputs/_parent/ver1/.cargo/config.toml")
        require(member is not None, "archived compiler profile absent")
        return tomllib.loads(member.read().decode())["target"]["wasm64-unknown-unknown"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    pin = json.loads((CONTROL / "plan.json").read_text())
    require(hashlib.sha256(BASELINE.read_bytes()).hexdigest() == pin["baseline_raw_sha256"],
            "published control bytes changed")
    full_kinds = ("map", "set", "deque", "history-ring", "append-log", "node-store",
                  "rtree", "cell", "blob", "radix-map", "hash-map", "hash-set", "bloom-filter")
    full = [(kind, placement, size) for kind in full_kinds
            for placement in ("retained", "stable") for size in (100, 10000, 100000)]
    old_raw, old, old_inventory, old_evidence = load_selected(BASELINE, full, 3)
    new_raw, new, new_inventory, new_evidence = load_selected(args.candidate, pin["profile"], 3)
    for field in ("metric", "memory_metric", "fixture", "workload"):
        require(new_raw[field] == old_raw[field], "measurement contract differs: " + field)
    for field in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain"):
        require(new_raw["provenance"][field] == old_raw["provenance"][field],
                "runtime/compiler control differs: " + field)
    require(old_raw["provenance"]["runner_sha256"] == pin["baseline_runner_sha256"], "runner pin differs")
    require(old_raw["provenance"]["pocketic_sha256"] == pin["pocketic_sha256"], "server pin differs")
    require(fixture_sources(old_raw["provenance"]["source_manifest"])
            == fixture_sources(new_raw["provenance"]["source_manifest"]),
            "benchmark fixture/runner/protocol/catalog/tooling source differs")
    require(old_inventory == new_inventory, "coverage/catalog differs")
    wasm_flags = archived_wasm_flags(BASELINE)
    require(wasm_flags == archived_wasm_flags(args.candidate), "canonical Wasm target flags differ")
    require(all(sample["implementation"] == f'{sample["kind"]}-{sample["placement"]}'
                for raw in (old_raw, new_raw) for sample in raw["samples"]),
            "sample implementation identity differs")
    summary, tables = calculate(new, old)
    require(summary["cases"] == pin["case_count"] and summary["samples"] == pin["sample_count"],
            "selected case/sample count differs")

    # Keep every measured message, including long population/clear/copy cases.
    # Per-trial full-step equality remains in the reused repetition table.
    step_rows = []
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
                            "old_" + metric + "_spread": max(old_values) - min(old_values),
                            "new_" + metric + "_spread": max(new_values) - min(new_values)})
            step_rows.append(row)
    tables["steps.csv"] = step_rows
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
        comparison="Published exact three-trial round-eight baseline versus freshly measured three-trial candidate",
        scope="Six families, 100 and 100000 entries/bytes, retained and stable; complete selected catalogs",
        profile=pin["profile"],
        baseline=record(BASELINE), candidate=record(args.candidate),
        plan=record(CONTROL / "plan.json"),
        runtime_controls={field: new_raw["provenance"][field]
                          for field in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain")},
        canonical_wasm_target=wasm_flags,
        changed_source_inputs=changed_sources,
        oracle_policy="Identical fixture/runner/protocol/catalog sources and exact runner binary. Every sample passed the existing logical oracles. Requests, operations and entry counts match after only opaque NodeStore identity bytes are normalized by encoded width.",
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
                    tables["operation-memory.csv"] if name == "memory-changes.csv" else rows)
        encoded = csv_bytes(rows, list(template[0]))
        (output / name).write_bytes(encoded)
        summary["tables"][name] = {"rows": len(rows), "sha256": hashlib.sha256(encoded).hexdigest()}
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({field: summary[field] for field in
                     ("cases", "samples", "counts", "body_or_inner_regressions", "memory",
                      "exact_instruction_repetition", "exact_memory_repetition", "exact_step_repetition")}))


if __name__ == "__main__":
    main()
