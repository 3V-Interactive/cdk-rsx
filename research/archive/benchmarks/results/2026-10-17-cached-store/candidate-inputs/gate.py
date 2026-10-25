#!/usr/bin/env python3
"""Measure explicit complete cohorts using the ordinary frozen API runner.

plan DIRECTORY --cohorts FILE --runner BINARY --label NAME [--screen]
run DIRECTORY [--jobs 8]
compare DIRECTORY [--baseline FULL_API_JSON] [--previous COMPLETED_GATE_DIRECTORY]

DIRECTORY must be new under bench/results, with the four build inputs already
present. No builds are performed. One-trial screens are exploratory; ordinary
gates use three trials. Every selected cohort runs its complete operation catalog.
Only one candidate source/artifact tree may be active during a measurement run.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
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
BASELINE = BENCH / "results/2026-10-16-234007/merged/api.json"
BUILD_FILES = ("source-before-build.json", "source-manifest.json", "source-inputs.tar.gz", "compiler-input-audit.json")
KEY_FIELDS = ("kind", "placement", "size", "operation", "trial")
SHARED_FIELDS = ("metric", "memory_metric", "fixture", "workload")


def module(name, filename):
    spec = importlib.util.spec_from_file_location(name, BENCH / "tools" / filename)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


PLANNER = module("candidate_official_planner", "plan-api-shards.py")
LAUNCHER = module("candidate_official_launcher", "run-api-shards.py")
require, digest, save = LAUNCHER.require, LAUNCHER.digest, LAUNCHER.publish_json


def read(path):
    return json.loads(Path(path).read_text())


def cohorts(values):
    require(isinstance(values, list) and values, "cohorts must be a nonempty list of [kind, placement, size] triples")
    result = []
    for row in values:
        require(isinstance(row, (list, tuple)) and len(row) == 3, "invalid cohort triple")
        kind, placement, size = row
        require(kind in PLANNER.KINDS and placement in PLANNER.PLACEMENTS
                and type(size) is int and size in PLANNER.SIZES, "cohort must use a baseline-covered kind, placement and size")
        require(tuple(row) not in result, "duplicate cohort")
        result.append(tuple(row))
    return sorted(result, key=lambda c: (-c[2], PLANNER.KINDS.index(c[0]), PLANNER.PLACEMENTS.index(c[1])))


def selection(worker):
    require(all(len(worker[k]) == 1 for k in ("kinds", "placements", "sizes")), "worker must own exactly one cohort")
    return worker["kinds"][0], worker["placements"][0], worker["sizes"][0]


def scope(selected, trials):
    mode = "EXPLORATORY one-trial screen" if trials == 1 else "three-trial focused confirmation"
    return f"{len(selected)}-cohort {mode}; not a full suite or merged publication"


def verify_archive(directory, manifest):
    with tarfile.open(directory / "source-inputs.tar.gz") as archive:
        for relative, expected in manifest.items():
            data = archive.extractfile("inputs/" + relative.replace("../", "_parent/")).read()
            require(hashlib.sha256(data).hexdigest() == expected, f"archived source differs: {relative}")


def plan(args):
    directory = args.directory.resolve()
    require(directory.is_relative_to(BENCH / "results"), "ordinary API output must stay under bench/results/")
    require(args.label and all(c.isalnum() or c in "-_" for c in args.label), "invalid candidate label")
    require(not (directory / "plan.json").exists() and not (directory / "candidate-inputs").exists(), "candidate plan already exists")
    selected, trials = cohorts(read(args.cohorts)), 1 if args.screen else 3
    for name in BUILD_FILES:
        require((directory / name).is_file(), f"missing prebuilt input: {name}")
    manifest = read(directory / "source-manifest.json")
    require(manifest == read(directory / "source-before-build.json") == read(BENCH / "artifacts/source-manifest.json"), "build manifests differ")
    verify_archive(directory, manifest)
    audit = read(directory / "compiler-input-audit.json")
    require(audit["missing"] == [] and all(f"{k}-{p}" in audit["dependencies"] for k, p, _ in selected), "compiler audit misses selected inputs")
    # Per-kind planning avoids demanding unused kind/placement artifact pairs.
    plans = []
    for kind in dict.fromkeys(c[0] for c in selected):
        own = [c for c in selected if c[0] == kind]
        environment = dict(os.environ, BENCH_KINDS=kind,
            BENCH_PLACEMENTS=",".join(dict.fromkeys(c[1] for c in own)),
            BENCH_SIZES=",".join(map(str, sorted({c[2] for c in own}))), BENCH_TRIALS=str(trials))
        plans.append(PLANNER.make_plan(BENCH, runner=args.runner, environment=environment))
    result = dict(plans[0])
    for item in plans:
        require(all(item[k] == result[k] for k in ("bench_root", "runner", "runner_sha256", "source_manifest_sha256")), "inputs changed during planning")
    require(digest(directory / "source-manifest.json") == result["source_manifest_sha256"], "archived manifest bytes differ")
    result["planning_supersets"] = [p["configuration"] for p in plans]
    result["artifacts"] = {k: v for p in plans for k, v in p["artifacts"].items()}
    workers = {selection(w): w for p in plans for w in p["workers"] if selection(w) in selected}
    require(set(workers) == set(selected), "planned union differs")
    result.update(workers=[workers[c] for c in selected], candidate_label=args.label, selection_kind="explicit_union",
        mode="screen" if args.screen else "confirm", cohorts=selected, trials=trials,
        configuration={"selection_kind": "explicit_union", "cohorts": selected, "trials": trials}, scope=scope(selected, trials))
    inputs = directory / "candidate-inputs"
    inputs.mkdir()
    archived = {name: digest(directory / name) for name in BUILD_FILES}
    def copy(source, name):
        target = inputs / name
        target.parent.mkdir(parents=True, exist_ok=True)
        before = digest(source)
        shutil.copy2(source, target)
        require(before == digest(source) == digest(target), "input changed while copying")
        archived[str(target.relative_to(directory))] = before
        return target
    result["runner"] = str(copy(Path(result["runner"]), "api-runner"))
    for relative, expected in result["artifacts"].items():
        require(digest(copy(BENCH / relative, "artifacts/" + Path(relative).name)) == expected, "artifact changed")
    for source, name in ((Path(__file__), "gate.py"), (Path(PLANNER.__file__), "planner.py"),
                         (Path(LAUNCHER.__file__), "launcher.py"), (BENCH / "api-coverage.json", "catalog.json"),
                         (args.cohorts, "cohorts.json")):
        copy(source, name)
    if getattr(args, "candidate", None):
        candidate = args.candidate.resolve()
        require(candidate.is_relative_to(ROOT) and isinstance(read(candidate), dict), "candidate identity must be a repository-local JSON object")
        target = copy(candidate, "candidate.json")
        result["candidate_identity"] = {"path": str(candidate.relative_to(ROOT)),
                                        "archive": str(target.relative_to(directory)), "sha256": digest(target)}
    result["input_hashes"] = archived
    frozen(directory, result)
    PLANNER.write_plan(result, directory / "plan.json", ROOT)
    print(f"PLANNED: {result['scope']}; {directory / 'plan.json'}")


def frozen(directory, planned):
    selected = cohorts(planned["cohorts"])
    trials = planned["trials"]
    require((planned["mode"], trials) in (("screen", 1), ("confirm", 3)), "invalid screen/confirmation trial count")
    require(planned["selection_kind"] == "explicit_union", "wrong selection kind")
    workers = planned["workers"]
    require(len(workers) == len(selected) and {selection(w) for w in workers} == set(selected)
            and len({w["id"] for w in workers}) == len(workers), "duplicate or missing planned worker")
    require(all(w["trials"] == trials for w in workers), "worker trial count differs")
    wanted_artifacts = {f"artifacts/api/{k}-{p}.wasm" for k, p, _ in selected}
    require(set(planned["artifacts"]) == wanted_artifacts, "artifact union differs")
    actual = {name: digest(directory / name) for name in planned["input_hashes"]}
    require(actual == planned["input_hashes"], "frozen candidate input changed")
    require(actual["candidate-inputs/api-runner"] == planned["runner_sha256"], "archived runner differs")
    require(cohorts(read(directory / "candidate-inputs/cohorts.json")) == selected, "cohort input differs")
    for artifact, expected in planned["artifacts"].items():
        require(actual["candidate-inputs/artifacts/" + Path(artifact).name] == expected, "archived artifact differs")
    return actual


def run(args):
    directory = args.directory.resolve()
    require(not (directory / "candidate-run.json").exists(), "candidate run already recorded")
    planned = read(directory / "plan.json")
    before = frozen(directory, planned)
    require(digest(__file__) == before["candidate-inputs/gate.py"]
            and digest(LAUNCHER.__file__) == before["candidate-inputs/launcher.py"], "launch tooling changed after planning")
    cancel = threading.Event()
    for number in (signal.SIGINT, signal.SIGTERM):
        signal.signal(number, lambda *_: cancel.set())
    result = {"scope": planned["scope"], "status": "failed", "plan_sha256": digest(directory / "plan.json"), "before": before}
    try:
        execution = LAUNCHER.run(directory / "plan.json", jobs=args.jobs, cancel=cancel)
        result.update(execution_sha256=digest(directory / "execution.json"), after=frozen(directory, planned), status=execution["status"])
    except BaseException as error:
        result["error"] = LAUNCHER.error_text(error)
    finally:
        save(directory / "candidate-run.json", result)
    print(f"{result['status'].upper()}: {planned['scope']}; {directory / 'candidate-run.json'}")
    return 0 if result["status"] == "complete" else 1


def sample_key(row):
    return tuple(row[k] for k in KEY_FIELDS)


def sample_matrix(raw, catalog, selected, trials):
    require(raw["status"] == "complete", "raw results are incomplete")
    target = {(k, p, n, case["operation"], t) for k, p, n in selected
              for case in catalog[k] for t in range(1, trials + 1)}
    methods = {k: {c["operation"]: set(c["methods"]) for c in catalog[k]} for k, _, _ in selected}
    rows = {}
    for row in raw["samples"]:
        key = sample_key(row)
        require(key in target and key not in rows and row["verified"] is True, "unexpected, duplicate or unverified sample")
        require(set(row["methods"]) == methods[key[0]][key[3]], "sample method/catalog mismatch")
        rows[key] = row
    require(rows.keys() == target, "incomplete cohort/case/trial matrix")
    return rows


def compatible(raw, reference):
    require(all(raw[k] == reference[k] for k in SHARED_FIELDS), "reference workload/metric differs")
    require(all(raw["provenance"][k] == reference["provenance"][k]
                for k in ("pocketic_sha256", "pocketic_version", "runner_sha256", "toolchain")), "reference runner/PocketIC/toolchain differs")


def worker_path(directory, output):
    path = directory / output
    require(path.name == "api.json" and not path.is_symlink(), "unexpected worker output path")
    path = path.resolve()
    require(path.is_relative_to(directory / "workers"), "worker output escapes worker directory")
    return path


def load_gate(directory):
    directory = Path(directory).resolve()
    planned = read(directory / "plan.json")
    inputs = frozen(directory, planned)
    execution, outcome = read(directory / "execution.json"), read(directory / "candidate-run.json")
    require(execution["status"] == outcome["status"] == "complete", "candidate execution did not complete")
    require(outcome["before"] == outcome["after"] == inputs, "candidate input guards differ")
    require(digest(directory / "execution.json") == outcome["execution_sha256"], "execution receipt changed")
    require(execution["plan_sha256"] == outcome["plan_sha256"] == digest(directory / "plan.json"), "executed plan differs")
    require(execution["before"]["status"] == execution["after"]["status"] == "verified", "launcher source guards failed")
    require(execution["launcher_sha256"] == inputs["candidate-inputs/launcher.py"], "executed launcher differs")
    catalog = read(directory / "candidate-inputs/catalog.json")["case_catalog"]
    manifest = read(directory / "source-manifest.json")
    workers = {w["id"]: w for w in planned["workers"]}
    require(len(execution["workers"]) == len(workers), "wrong executed worker count")
    samples, raw_inputs, observed, representative = {}, [], set(), None
    for receipt in execution["workers"]:
        require(receipt["id"] in workers and receipt["id"] not in observed, "unknown or duplicate worker receipt")
        observed.add(receipt["id"])
        worker = workers[receipt["id"]]
        require(receipt["status"] == "complete" and receipt["exit_code"] == 0
                and receipt["driver_cleanup"]["reaped"] and receipt["temporary_removed"]
                and all(s["stopped"] for s in receipt["server_cleanup"]), "worker completion/cleanup not verified")
        path = worker_path(directory, receipt["output"])
        require(digest(path) == receipt["sha256"], "worker raw hash differs")
        require(LAUNCHER.verify_output(path, worker, catalog)["samples"] == receipt["samples"], "worker sample count differs")
        raw = read(path)
        require(raw["provenance"]["source_manifest"] == manifest
                and raw["provenance"]["runner_sha256"] == planned["runner_sha256"], "worker source/runner differs")
        kind, placement, _ = selection(worker)
        name = f"{kind}-{placement}"
        require(set(raw["artifacts"]) == {name} and raw["artifacts"][name]["target"] == "wasm64", "unexpected worker artifact/target")
        require(raw["artifacts"][name]["sha256"] == planned["artifacts"][f"artifacts/api/{name}.wasm"], "executed artifact differs")
        representative = raw if representative is None else representative
        compatible(raw, representative)
        rows = sample_matrix(raw, catalog, [selection(worker)], planned["trials"])
        require(not samples.keys() & rows.keys(), "worker samples overlap")
        samples.update(rows)
        raw_inputs.append({"path": str(path.relative_to(ROOT)), "sha256": digest(path)})
    require(observed == workers.keys(), "missing worker receipt")
    provenance = {"kind": "candidate_gate", "path": str(directory.relative_to(ROOT)), "scope": planned["scope"],
        "mode": planned["mode"], "trials": planned["trials"], "workers": raw_inputs,
        "plan_sha256": digest(directory / "plan.json"), "execution_sha256": digest(directory / "execution.json"),
        "candidate_run_sha256": digest(directory / "candidate-run.json"), "input_hashes": inputs,
        "artifact_hashes": planned["artifacts"], "runner_sha256": planned["runner_sha256"],
        "candidate_identity": planned.get("candidate_identity")}
    return samples, representative, catalog, planned, provenance


def load_baseline(path, catalog):
    path = Path(path).resolve()
    require(path.is_file(), "baseline must be a complete canonical full-suite raw JSON")
    raw = read(path)
    for field, values in (("kinds", PLANNER.KINDS), ("placements", PLANNER.PLACEMENTS), ("sizes", PLANNER.SIZES)):
        require(sorted(raw[field]) == sorted(values), "baseline file is not the canonical full matrix; use a gate directory for a candidate")
    require(raw["trials"] == 3, "baseline requires three trials")
    all_cohorts = [(k, p, n) for k in PLANNER.KINDS for p in PLANNER.PLACEMENTS for n in PLANNER.SIZES]
    rows = sample_matrix(raw, catalog, all_cohorts, 3)
    require(set(raw["artifacts"]) == {f"{k}-{p}" for k in PLANNER.KINDS for p in PLANNER.PLACEMENTS}, "baseline artifact matrix differs")
    for artifact in raw["artifacts"].values():
        require(artifact["target"] == "wasm64" and digest(path.parent / artifact["path"]) == artifact["sha256"], "baseline artifact bytes differ")
    return rows, raw, {"kind": "canonical_full_raw", "path": str(path.relative_to(ROOT)), "sha256": digest(path), "trials": 3}


def flatten(memory):
    return {**{f"capacity.{k}": memory[k] for k in ("wasm_capacity_bytes", "stable_capacity_bytes", "total_capacity_bytes")},
            **{f"counter.{k}": v for k, v in memory["state"]["counters"]}}


def repeated(values):
    return all(v == values[0] for v in values) if len(values) > 1 else None


def spread(values):
    return max(values) - min(values) if len(values) > 1 else None


def grouped(samples):
    groups = {}
    for key, sample in sorted(samples.items()):
        groups.setdefault(key[:4], []).append(sample)
    return groups


def summarize(candidate, references, output, provenance, planned):
    candidate, references = grouped(candidate), {name: grouped(rows) for name, rows in references.items()}
    instructions, memory, repetition = [], [], []
    for key, new in candidate.items():
        metadata = {field: new[0][field] for field in ("operations", "unit", "messages", "methods")}
        require(all(all(row[f] == value for f, value in metadata.items()) for row in new), "candidate trial workload differs")
        repeat = dict(zip(KEY_FIELDS[:4], key), trials=len(new))
        for metric in ("instructions", "loop_instructions"):
            repeat[f"{metric}_spread"] = spread([r[metric] for r in new])
        for field in ("memory_before", "memory_after", "steps"):
            repeat[f"{field}_repeated"] = repeated([r[field] for r in new])
        repetition.append(repeat)
        for name, reference in references.items():
            require(key in reference, f"reference lacks requested case: {name} {key}")
            old = reference[key]
            require(all(all(row[f] == value for f, value in metadata.items()) for row in old), f"reference case workload differs: {name} {key}")
            row = dict(zip(KEY_FIELDS[:4], key), reference=name, candidate_trials=len(new), reference_trials=len(old), **metadata)
            row.pop("methods")
            for metric in ("instructions", "loop_instructions"):
                a, b = median(r[metric] for r in old), median(r[metric] for r in new)
                row.update({f"old_{metric}": a, f"new_{metric}": b, f"delta_{metric}": b-a,
                    f"percent_{metric}": 100*(b/a-1) if a else None, f"old_{metric}_spread": spread([r[metric] for r in old]),
                    f"new_{metric}_spread": spread([r[metric] for r in new])})
            instructions.append(row)
            if key[3] == "populate":
                a, b = [flatten(r["memory_after"]) for r in old], [flatten(r["memory_after"]) for r in new]
                for metric in sorted(set(a[0]) | set(b[0])):
                    av, bv = [r.get(metric) for r in a], [r.get(metric) for r in b]
                    aa = median(av) if all(v is not None for v in av) else None
                    bb = median(bv) if all(v is not None for v in bv) else None
                    memory.append(dict(zip(KEY_FIELDS[:4], key), reference=name, metric=metric,
                        old=aa, new=bb, delta=bb-aa if aa is not None and bb is not None else None,
                        candidate_trials=len(new), reference_trials=len(old), old_repeated=repeated(av), new_repeated=repeated(bv)))
    summary = {"status": "complete", "scope": planned["scope"], "mode": planned["mode"],
        "label": planned["candidate_label"], "cohorts": planned["cohorts"], "trials": planned["trials"],
        "case_rows": len(candidate), "samples": sum(map(len, candidate.values())), "provenance": provenance,
        "repetition_established": planned["trials"] > 1, "repetition": repetition, "comparisons": {}}
    summary["exact_instruction_repetition"] = all(r["instructions_spread"] == r["loop_instructions_spread"] == 0 for r in repetition) if planned["trials"] > 1 else None
    summary["exact_memory_repetition"] = all(r["memory_before_repeated"] and r["memory_after_repeated"] for r in repetition) if planned["trials"] > 1 else None
    summary["exact_step_repetition"] = all(r["steps_repeated"] for r in repetition) if planned["trials"] > 1 else None
    for name in references:
        rows = [r for r in instructions if r["reference"] == name]
        summary["comparisons"][name] = {"rows": len(rows), "body_improved": sum(r["delta_instructions"] < 0 for r in rows),
            "body_regressed": sum(r["delta_instructions"] > 0 for r in rows), "body_unchanged": sum(r["delta_instructions"] == 0 for r in rows)}
    output.mkdir(parents=True, exist_ok=False)
    for name, rows in (("instructions.csv", instructions), ("population-memory.csv", memory), ("repetition.csv", repetition)):
        with (output / name).open("x", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=list(rows[0])); writer.writeheader(); writer.writerows(rows)
    save(output / "summary.json", summary)
    print(f"COMPARED: {summary['samples']} samples / {summary['case_rows']} cases; {planned['scope']}; {output}")


def cleanup_journals(directory, proof):
    directory = Path(directory).resolve()
    execution, summary = read(directory / "execution.json"), read(directory / "comparison/summary.json")
    require(execution["status"] == summary["status"] == "complete", "failed runs retain recovery journals")
    require(digest(directory / "execution.json") == summary["provenance"]["execution_sha256"]
            == proof["execution_sha256"], "cleanup execution differs from compared evidence")
    require(len(execution["workers"]) == len(summary["cohorts"]), "cleanup worker count differs")
    journals = []
    for worker in execution["workers"]:
        require(worker["status"] == "complete", "incomplete worker retains journal")
        raw = worker_path(directory, worker["output"])
        require(digest(raw) == worker["sha256"], "raw result changed before cleanup")
        journal = raw.with_suffix(".jsonl")
        require(not journal.is_symlink() and journal not in journals, "symlink or duplicate recovery journal")
        journals.append(journal)
    removed, absent = [], []
    for journal in journals:
        if journal.exists():
            removed.append({"path": str(journal.relative_to(directory)), "bytes": journal.stat().st_size})
            journal.unlink()
        else:
            absent.append(str(journal.relative_to(directory)))
    save(directory / "comparison/journal-cleanup.json", {"status": "complete", "execution_sha256": proof["execution_sha256"],
        "removed": removed, "already_absent": absent, "bytes_reclaimed": sum(r["bytes"] for r in removed),
        "preserved": "All raw api.json files, receipts and previous candidate evidence"})


def compare(args):
    directory = args.directory.resolve()
    candidate, raw, catalog, planned, provenance = load_gate(directory)
    baseline, baseline_raw, baseline_proof = load_baseline(args.baseline, catalog)
    compatible(raw, baseline_raw)
    references, proofs = {"baseline": baseline}, {"baseline": baseline_proof}
    if args.previous:
        previous, previous_raw, previous_catalog, previous_plan, previous_proof = load_gate(args.previous)
        require(set(map(tuple, planned["cohorts"])) <= set(map(tuple, previous_plan["cohorts"])), "previous gate lacks requested cohorts")
        require(all(catalog[k] == previous_catalog[k] for k, _, _ in planned["cohorts"]), "previous gate catalog differs")
        compatible(raw, previous_raw)
        references["previous-candidate"], proofs["previous-candidate"] = previous, previous_proof
    provenance.update(references=proofs, generator_sha256=digest(__file__))
    summarize(candidate, references, directory / "comparison", provenance, planned)
    cleanup_journals(directory, provenance)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    p = commands.add_parser("plan"); p.add_argument("directory", type=Path); p.add_argument("--cohorts", type=Path, required=True)
    p.add_argument("--runner", type=Path, required=True); p.add_argument("--label", required=True); p.add_argument("--screen", action="store_true")
    p.add_argument("--candidate", type=Path, help="optional candidate.json identity/base/patch metadata to freeze with the run")
    p = commands.add_parser("run"); p.add_argument("directory", type=Path); p.add_argument("--jobs", type=LAUNCHER.positive_integer, default=8)
    p = commands.add_parser("compare"); p.add_argument("directory", type=Path); p.add_argument("--baseline", type=Path, default=BASELINE)
    p.add_argument("--previous", type=Path, help="completed candidate gate directory covering every requested cohort")
    args = parser.parse_args()
    require(args.directory.resolve().is_relative_to(BENCH / "results"), "candidate outputs must stay under bench/results/")
    return {"plan": plan, "run": run, "compare": compare}[args.command](args) or 0


if __name__ == "__main__":
    raise SystemExit(main())
