#!/usr/bin/env python3
"""Plan/run an explicit 16-cohort gate and compare its workers without a full-suite merge.

Build inputs must already exist in DIRECTORY: source-before-build.json,
source-manifest.json, source-inputs.tar.gz and compiler-input-audit.json.
DIRECTORY must be under bench/ (normally bench/results/<run>-focused), because
the ordinary API runner restricts its outputs to that tree.
No builds or canister changes are performed. Official planning/launch checks remain intact.
Compare --previous accepts either full raw JSON or a completed focused directory.
After a successful comparison, only that run's worker .jsonl recovery journals
are removed; complete api.json results and receipts remain.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import csv
import importlib.util
import json
import os
from pathlib import Path
import shutil
import signal
from statistics import median
import tarfile
import threading

ROOT = Path(__file__).resolve().parents[3]
BENCH = ROOT / "bench"
SIZES = {"map": 100000, "set": 100000, "cell": 10000, "node-store": 100000,
         "deque": 100000, "history-ring": 100000, "append-log": 100000, "blob": 100}
COHORTS = [(kind, placement, size) for kind, size in SIZES.items() for placement in ("retained", "stable")]
BUILD_FILES = ("source-before-build.json", "source-manifest.json", "source-inputs.tar.gz", "compiler-input-audit.json")


def module(name, filename):
    spec = importlib.util.spec_from_file_location(name, BENCH / "tools" / filename)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


PLANNER = module("focused_official_planner", "plan-api-shards.py")
LAUNCHER = module("focused_official_launcher", "run-api-shards.py")
require, digest = LAUNCHER.require, LAUNCHER.digest


def read(path):
    return json.loads(Path(path).read_text())


def save(path, value):
    LAUNCHER.publish_json(path, value)


def selection(worker):
    require(all(len(worker[k]) == 1 for k in ("kinds", "placements", "sizes")), "worker must own one cohort")
    return worker["kinds"][0], worker["placements"][0], worker["sizes"][0]


def verify_archive(directory, manifest):
    import hashlib
    with tarfile.open(directory / "source-inputs.tar.gz") as archive:
        for relative, expected in manifest.items():
            data = archive.extractfile("inputs/" + relative.replace("../", "_parent/")).read()
            require(hashlib.sha256(data).hexdigest() == expected, f"archived source mismatch: {relative}")


def plan(args):
    directory = args.directory.resolve()
    require(directory.is_relative_to(ROOT), "directory must stay in this repository")
    require(directory.is_relative_to(BENCH), "ordinary API output must stay under bench/; use bench/results/<run>-focused")
    require(args.label and all(c.isalnum() or c in "-_" for c in args.label), "invalid gate label")
    require(not (directory / "plan.json").exists(), "plan already exists")
    for name in BUILD_FILES:
        require((directory / name).is_file(), f"missing prebuilt input: {name}")
    manifest = read(directory / "source-manifest.json")
    require(manifest == read(directory / "source-before-build.json") == read(BENCH / "artifacts/source-manifest.json"), "build manifests differ")
    verify_archive(directory, manifest)
    audit = read(directory / "compiler-input-audit.json")
    require(audit["missing"] == [], "compiler audit has missing inputs")
    require(all(f"{k}-{p}" in audit["dependencies"] for k, p, _ in COHORTS), "compiler audit misses a selected artifact")
    environment = dict(os.environ, BENCH_KINDS=",".join(SIZES), BENCH_PLACEMENTS="retained,stable",
                       BENCH_SIZES="100,10000,100000", BENCH_TRIALS="3")
    result = PLANNER.make_plan(BENCH, runner=args.runner, environment=environment)
    require(digest(directory / "source-manifest.json") == result["source_manifest_sha256"], "archived manifest bytes differ from planned manifest")
    result["planning_superset"] = result.pop("configuration")
    result["workers"] = [w for w in result["workers"] if selection(w) in COHORTS]
    require(len(result["workers"]) == 16 and {selection(w) for w in result["workers"]} == set(COHORTS), "wrong explicit union")
    result.update(subset_label=args.label, selection_kind="explicit_union", focused_cohorts=COHORTS,
                  configuration={"selection_kind": "explicit_union", "cohorts": COHORTS, "trials": 3},
                  scope="16-cohort optimization gate; not a Cartesian full suite or merged publication")
    inputs = directory / "focused-inputs"
    inputs.mkdir()
    archived = {name: digest(directory / name) for name in BUILD_FILES}
    def copy(source, name):
        target = inputs / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
        require(digest(source) == digest(target), "copy changed during planning")
        archived[str(target.relative_to(directory))] = digest(target)
        return target
    result["runner"] = str(copy(Path(result["runner"]), "api-runner"))
    for relative, expected in result["artifacts"].items():
        copied = copy(BENCH / relative, "artifacts/" + Path(relative).name)
        require(digest(copied) == expected, "artifact changed during planning")
    for source, name in [(Path(__file__), "focused-gates.py"), (Path(PLANNER.__file__), "planner.py"),
                         (Path(LAUNCHER.__file__), "launcher.py"), (BENCH / "api-coverage.json", "catalog.json")]:
        copy(source, name)
    result["focused_input_hashes"] = archived
    PLANNER.write_plan(result, directory / "plan.json", ROOT)
    print(f"PLANNED: {args.label}; 16 explicit cohorts, three trials each; {directory / 'plan.json'}")


def frozen(directory, planned):
    actual = {name: digest(directory / name) for name in planned["focused_input_hashes"]}
    require(actual == planned["focused_input_hashes"], "frozen gate input changed")
    require(planned["selection_kind"] == "explicit_union" and set(map(tuple, planned["focused_cohorts"])) == set(COHORTS), "wrong gate selection")
    require(len(planned["workers"]) == 16 and {selection(w) for w in planned["workers"]} == set(COHORTS), "duplicate/missing cohort")
    require(all(w["trials"] == 3 for w in planned["workers"]), "gate requires three trials")
    require(actual["focused-inputs/api-runner"] == planned["runner_sha256"], "archived runner differs from plan")
    for artifact, expected in planned["artifacts"].items():
        require(actual["focused-inputs/artifacts/" + Path(artifact).name] == expected, "archived artifact differs from plan")
    return actual


def run(args):
    directory = args.directory.resolve()
    require(not (directory / "focused-run.json").exists(), "gate run already recorded")
    planned = read(directory / "plan.json")
    before = frozen(directory, planned)
    require(digest(__file__) == before["focused-inputs/focused-gates.py"] and digest(LAUNCHER.__file__) == before["focused-inputs/launcher.py"], "launch tooling changed after planning")
    cancel = threading.Event()
    for number in (signal.SIGINT, signal.SIGTERM):
        signal.signal(number, lambda *_: cancel.set())
    result = {"scope": planned["scope"], "subset_label": planned["subset_label"], "status": "failed",
              "plan_sha256": digest(directory / "plan.json"), "before": before}
    try:
        outcome = LAUNCHER.run(directory / "plan.json", jobs=args.jobs, cancel=cancel)
        result["execution_sha256"] = digest(directory / "execution.json")
        result["after"] = frozen(directory, planned)
        result["status"] = outcome["status"]
    except BaseException as error:
        result["error"] = LAUNCHER.error_text(error)
    finally:
        save(directory / "focused-run.json", result)
    print(f"{result['status'].upper()}: 16-cohort gate; {directory / 'focused-run.json'}")
    return 0 if result["status"] == "complete" else 1


def expected(catalog):
    return {(k, p, n, case["operation"], trial) for k, p, n in COHORTS
            for case in catalog[k] for trial in (1, 2, 3)}


def sample_key(row):
    return tuple(row[k] for k in ("kind", "placement", "size", "operation", "trial"))


def select_samples(raw, catalog, only_cohort=None):
    require(raw["status"] == "complete", "raw results are incomplete")
    target = expected(catalog)
    if only_cohort is not None:
        target = {k for k in target if k[:3] == only_cohort}
    rows = {}
    for row in raw["samples"]:
        key = sample_key(row)
        if only_cohort is not None:
            require(key[:3] == only_cohort, "worker contains an unselected cohort")
        elif key[:3] not in COHORTS:
            continue
        require(key in target and key not in rows and row["verified"], "unexpected, duplicate or unverified sample")
        rows[key] = row
    require(rows.keys() == target, "incomplete focused catalog/case/trial matrix")
    return rows


def flatten(memory):
    return {**{f"capacity.{k}": memory[k] for k in ("wasm_capacity_bytes", "stable_capacity_bytes", "total_capacity_bytes")},
            **{f"counter.{k}": v for k, v in memory["state"]["counters"]}}


def summarize(candidate, references, output, provenance, label):
    instructions, memories, repetition = [], [], []
    groups = sorted({k[:4] for k in candidate})
    for key in groups:
        new = [candidate[*key, trial] for trial in (1, 2, 3)]
        metadata = {field: new[0][field] for field in ("operations", "unit", "messages", "methods")}
        require(all(all(row[f] == v for f, v in metadata.items()) for row in new), "candidate workload differs across trials")
        repeat = dict(zip(("kind", "placement", "size", "operation"), key))
        for metric in ("instructions", "loop_instructions"):
            repeat[f"{metric}_spread"] = max(r[metric] for r in new) - min(r[metric] for r in new)
        for phase in ("before", "after"):
            repeat[f"memory_{phase}_repeated"] = all(r[f"memory_{phase}"] == new[0][f"memory_{phase}"] for r in new)
        repeat["steps_repeated"] = all(r["steps"] == new[0]["steps"] for r in new)
        repetition.append(repeat)
        for name, reference in references.items():
            old = [reference[*key, trial] for trial in (1, 2, 3)]
            require(all(all(row[f] == v for f, v in metadata.items()) for row in old), f"reference workload differs: {name} {key}")
            row = dict(zip(("kind", "placement", "size", "operation"), key)) | {"reference": name, "trials": 3, **metadata}
            row.pop("methods")
            for metric in ("instructions", "loop_instructions"):
                a, b = median(r[metric] for r in old), median(r[metric] for r in new)
                row.update({f"old_{metric}": a, f"new_{metric}": b, f"delta_{metric}": b-a,
                            f"percent_{metric}": 100*(b/a-1), f"old_{metric}_spread": max(r[metric] for r in old)-min(r[metric] for r in old),
                            f"new_{metric}_spread": repeat[f"{metric}_spread"]})
            instructions.append(row)
            if key[3] == "populate":
                a, b = [flatten(r["memory_after"]) for r in old], [flatten(r["memory_after"]) for r in new]
                for metric in sorted(set(a[0]) | set(b[0])):
                    av, bv = [x.get(metric) for x in a], [x.get(metric) for x in b]
                    old_value = median(av) if all(v is not None for v in av) else None
                    new_value = median(bv) if all(v is not None for v in bv) else None
                    memories.append(dict(zip(("kind", "placement", "size", "operation"), key)) | {"reference": name, "metric": metric,
                        "old": old_value, "new": new_value, "delta": None if old_value is None or new_value is None else new_value-old_value,
                        "old_repeated": all(v == av[0] for v in av), "new_repeated": all(v == bv[0] for v in bv)})
    summary = {"status": "complete", "scope": "Explicit 16-cohort gate; not a Cartesian full suite or full-suite publication",
               "subset_label": label, "cohorts": COHORTS, "trials": 3, "case_rows": len(groups), "samples": len(candidate),
               "provenance": provenance, "repetition": repetition, "comparisons": {}}
    summary["exact_candidate_instruction_repetition"] = all(r["instructions_spread"] == r["loop_instructions_spread"] == 0 for r in repetition)
    summary["exact_candidate_memory_repetition"] = all(r["memory_before_repeated"] and r["memory_after_repeated"] for r in repetition)
    summary["exact_candidate_step_repetition"] = all(r["steps_repeated"] for r in repetition)
    for name in references:
        rows = [r for r in instructions if r["reference"] == name]
        summary["comparisons"][name] = {"rows": len(rows), "body_improved": sum(r["delta_instructions"] < 0 for r in rows),
            "body_regressed": sum(r["delta_instructions"] > 0 for r in rows), "body_unchanged": sum(r["delta_instructions"] == 0 for r in rows),
            "largest_regressions_absolute": sorted((r for r in rows if r["delta_instructions"] > 0), key=lambda r: -r["delta_instructions"])[:15],
            "largest_regressions_percent": sorted((r for r in rows if r["delta_instructions"] > 0), key=lambda r: -r["percent_instructions"])[:15]}
    output.mkdir(parents=True, exist_ok=True)
    for name, rows in (("instructions.csv", instructions), ("population-memory.csv", memories), ("repetition.csv", repetition)):
        with (output / name).open("x", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=list(rows[0])); writer.writeheader(); writer.writerows(rows)
    save(output / "focused-summary.json", summary)
    print(f"COMPARED: {len(candidate)} samples / {len(groups)} cases / 16 explicit cohorts; {output}")


def load_gate(directory):
    """Validate and read a focused union directly from its frozen worker receipts."""
    directory = Path(directory).resolve(); planned = read(directory / "plan.json")
    frozen(directory, planned)
    execution, run_result = read(directory / "execution.json"), read(directory / "focused-run.json")
    require(execution["status"] == run_result["status"] == "complete", "gate execution did not complete")
    require(digest(directory / "execution.json") == run_result["execution_sha256"], "execution receipt changed")
    require(execution["plan_sha256"] == run_result["plan_sha256"] == digest(directory / "plan.json"), "executed plan differs")
    require(execution["before"]["status"] == execution["after"]["status"] == "verified", "launcher source guards failed")
    catalog = read(directory / "focused-inputs/catalog.json")["case_catalog"]
    manifest = read(directory / "source-manifest.json")
    candidate, raw_inputs, observed, representative = {}, [], set(), None
    workers = {w["id"]: w for w in planned["workers"]}
    require(len(execution["workers"]) == 16, "wrong executed worker count")
    for receipt in execution["workers"]:
        worker = workers[receipt["id"]]; cohort = selection(worker)
        require(cohort not in observed, "cohort executed twice"); observed.add(cohort)
        require(receipt["status"] == "complete" and receipt["driver_cleanup"]["reaped"] and receipt["temporary_removed"]
                and all(s["stopped"] for s in receipt["server_cleanup"]), "worker cleanup not verified")
        path = directory / receipt["output"]
        require(digest(path) == receipt["sha256"], "worker raw hash differs from execution")
        raw = read(path)
        for field in ("kinds", "placements", "sizes", "trials"):
            require(raw[field] == worker[field], "worker selection differs")
        require(raw["provenance"]["source_manifest"] == manifest and raw["provenance"]["runner_sha256"] == planned["runner_sha256"], "worker source/runner provenance differs")
        kind, placement, _ = cohort; artifact = raw["artifacts"][f"{kind}-{placement}"]
        require(set(raw["artifacts"]) == {f"{kind}-{placement}"} and artifact["target"] == "wasm64", "unexpected worker artifacts/target")
        require(artifact["sha256"] == planned["artifacts"][f"artifacts/api/{kind}-{placement}.wasm"], "worker artifact differs")
        if representative is None:representative = raw
        for field in ("metric", "memory_metric", "fixture", "workload"):
            require(raw[field] == representative[field], "worker fixture differs")
        require(raw["provenance"]["pocketic_sha256"] == representative["provenance"]["pocketic_sha256"], "worker PocketIC differs")
        selected = select_samples(raw, catalog, cohort)
        require(not candidate.keys() & selected.keys(), "worker samples overlap"); candidate.update(selected)
        raw_inputs.append({"path": str(path.relative_to(ROOT)), "sha256": digest(path)})
    require(observed == set(COHORTS) and candidate.keys() == expected(catalog), "focused union incomplete")
    provenance = {"kind": "focused_gate", "path": str(directory.relative_to(ROOT)), "scope": planned["scope"],
        "workers": raw_inputs, "plan_sha256": digest(directory / "plan.json"),
        "execution_sha256": digest(directory / "execution.json"), "focused_run_sha256": digest(directory / "focused-run.json"),
        "build_and_input_hashes": planned["focused_input_hashes"],
        "artifact_hashes": planned["artifacts"], "runner_sha256": planned["runner_sha256"]}
    return candidate, representative, catalog, planned, provenance


def load_reference(path, catalog):
    path = Path(path).resolve()
    if path.is_dir():
        samples, raw, _, _, provenance = load_gate(path)
        require(samples.keys() == expected(catalog), "focused reference has a different catalog/case/trial matrix")
        return samples, raw, provenance
    raw = read(path)
    full_matrix = {(kind, placement, size, case["operation"], trial)
                   for kind in PLANNER.KINDS for placement in PLANNER.PLACEMENTS
                   for size in PLANNER.SIZES for case in catalog[kind] for trial in (1, 2, 3)}
    require(all(sorted(raw[field]) == sorted(values) for field, values in
                (("kinds", PLANNER.KINDS), ("placements", PLANNER.PLACEMENTS), ("sizes", PLANNER.SIZES)))
            and raw["trials"] == 3 and len(raw["samples"]) == len(full_matrix)
            and {sample_key(row) for row in raw["samples"]} == full_matrix
            and all(row["verified"] for row in raw["samples"]),
            "file references require the complete canonical API matrix; pass a completed focused directory for a subset")
    return select_samples(raw, catalog), raw, {"kind": "full_raw", "path": str(path.relative_to(ROOT)), "sha256": digest(path)}


def cleanup_journals(directory, proof):
    """Remove only redundant journals named by a successfully compared execution."""
    directory = Path(directory).resolve()
    execution = read(directory / "execution.json")
    summary = read(directory / "comparison/focused-summary.json")
    require(execution["status"] == summary["status"] == "complete", "failed runs retain recovery journals")
    require(digest(directory / "execution.json") == summary["provenance"]["execution_sha256"]
            == proof["execution_sha256"], "cleanup execution differs from compared evidence")
    require(len(execution["workers"]) == 16, "cleanup requires the complete 16-cohort gate")
    journals = []
    for worker in execution["workers"]:
        raw = directory / worker["output"]
        require(worker["status"] == "complete" and raw.name == "api.json" and not raw.is_symlink(),
                "unexpected cleanup output path")
        raw = raw.resolve()
        require(raw.is_relative_to(directory / "workers"), "cleanup output escapes worker directory")
        require(digest(raw) == worker["sha256"], "raw result changed before journal cleanup")
        journal = raw.with_suffix(".jsonl")
        require(not journal.is_symlink(), "refusing a symlink recovery journal")
        journals.append(journal)
    removed, absent = [], []
    for journal in journals:
        if journal.exists():
            size = journal.stat().st_size
            journal.unlink()
            removed.append({"path": str(journal.relative_to(directory)), "bytes": size})
        else:
            absent.append(str(journal.relative_to(directory)))
    save(directory / "comparison/journal-cleanup.json", {"status": "complete",
        "execution_sha256": proof["execution_sha256"], "removed": removed, "already_absent": absent,
        "bytes_reclaimed": sum(row["bytes"] for row in removed), "preserved": "All api.json results and execution/build/comparison receipts"})


def compare(args):
    directory = args.directory.resolve()
    candidate, representative, catalog, planned, provenance = load_gate(directory)
    references, reference_inputs = {}, {}
    previous_name = "previous-focused" if args.previous.is_dir() else "previous-230515"
    for name, path in (("old-205256", args.old), (previous_name, args.previous)):
        samples, raw, reference_provenance = load_reference(path, catalog)
        for field in ("metric", "memory_metric", "fixture", "workload"):
            require(raw[field] == representative[field], f"reference fixture differs: {name}")
        require(raw["provenance"]["pocketic_sha256"] == representative["provenance"]["pocketic_sha256"], "reference PocketIC differs")
        references[name], reference_inputs[name] = samples, reference_provenance
    provenance.update(references=reference_inputs, generator_sha256=digest(__file__))
    summarize(candidate, references, directory / "comparison", provenance, planned["subset_label"])
    cleanup_journals(directory, provenance)


def self_check(args):
    require("self-check" in args.output.name and not args.output.exists(), "use a new explicitly named self-check directory")
    raw = read(args.raw); catalog = read(BENCH / "api-coverage.json")["case_catalog"]
    rows = select_samples(raw, catalog)
    summarize(rows, {"same-input-offline-control": rows}, args.output,
              {"mode": "OFFLINE SELF-CHECK ONLY; no canisters executed or cleanup claimed", "raw_sha256": digest(args.raw)}, "self-check")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    p = commands.add_parser("plan"); p.add_argument("directory", type=Path); p.add_argument("--runner", type=Path, required=True); p.add_argument("--label", required=True)
    p = commands.add_parser("run"); p.add_argument("directory", type=Path); p.add_argument("--jobs", type=LAUNCHER.positive_integer, default=8)
    p = commands.add_parser("compare"); p.add_argument("directory", type=Path); p.add_argument("--old", type=Path, required=True); p.add_argument("--previous", type=Path, required=True, help="complete full raw JSON or completed focused gate directory")
    p = commands.add_parser("self-check"); p.add_argument("--raw", type=Path, required=True); p.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    for field in ("directory", "output"):
        if hasattr(args, field):
            require(getattr(args, field).resolve().is_relative_to(ROOT), "all gate outputs must stay in this repository")
    return {"plan": plan, "run": run, "compare": compare, "self-check": self_check}[args.command](args) or 0


if __name__ == "__main__":
    raise SystemExit(main())
