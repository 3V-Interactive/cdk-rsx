"""Qualify canonical selected API suites against an explicit rectangular profile.

This reader performs no build, execution, publication or cleanup. The canonical
bench/run.sh owns those operations. One-trial selections remain exploratory.
"""
from __future__ import annotations

from contextlib import contextmanager
from pathlib import Path, PurePosixPath
import sys
from types import ModuleType

ROOT = Path(__file__).resolve().parents[4]
VALIDATOR = ROOT / "research/experiments/2026-10-17-new-collections/reporting/validate_suite.py"
VALIDATOR_SHA256 = "7d34e301c8cdc0b03f66fd363601abd65a64b1afd27803252bd1b7297e01e43f"


def module(path):
    result = ModuleType("round3_archived_" + Path(path).stem.replace("-", "_"))
    result.__file__ = str(path)
    exec(compile(Path(path).read_bytes(), str(path), "exec"), result.__dict__)
    return result


FROZEN = module(VALIDATOR)
require, sha, read_json = FROZEN.require, FROZEN.sha, FROZEN.read_json
require(sha(VALIDATOR) == VALIDATOR_SHA256, "frozen suite validator changed")
# The reused inventory helper places its disposable source scan beside __file__.
# Keep that temporary tree here, without writing into the historical experiment.
FROZEN.__file__ = __file__


def profile(cohorts, trials):
    """Validate and return the exact rectangular cohort set, never a superset."""
    require(type(trials) is int and trials in (1, 3), "selected trials must be one or three")
    require(isinstance(cohorts, (list, tuple)) and cohorts, "missing explicit cohort profile")
    selected = set()
    for row in cohorts:
        require(isinstance(row, (list, tuple)) and len(row) == 3, "invalid cohort triple")
        kind, placement, size = row
        require(kind in FROZEN.NEW_KINDS and placement in {"retained", "stable"}
                and type(size) is int and size in {100, 10000, 100000}, "unsupported selected cohort")
        require(tuple(row) not in selected, "duplicate selected cohort")
        selected.add(tuple(row))
    kinds, placements, sizes = ({row[index] for row in selected} for index in range(3))
    require(placements == {"retained", "stable"}, "selected profile must cover both placements")
    require(selected == {(k, p, n) for k in kinds for p in placements for n in sizes},
            "selected cohort profile must be rectangular")
    return selected


@contextmanager
def readers(directory):
    previous = sys.modules.get("json_io")
    try:
        helper = module(directory / "json_io.py")
        sys.modules["json_io"] = helper
        yield helper.load_json
    finally:
        if previous is None:
            sys.modules.pop("json_io", None)
        else:
            sys.modules["json_io"] = previous


def worker_cleanup(suite_root, execution, evidence):
    """Check the canonical run's actual worker outputs and recovery cleanup."""
    workers_root = suite_root / "workers"
    require(not workers_root.is_symlink(), "worker directory is a symlink")
    seen = set()
    for worker in execution["workers"]:
        output = PurePosixPath(worker["output"])
        require(not output.is_absolute() and len(output.parts) == 3 and output.parts[0] == "workers"
                and ".." not in output.parts and output.name == "api.json",
                "unexpected worker output path")
        raw = suite_root / output
        require(raw.resolve().is_relative_to(workers_root.resolve())
                and not any(path.is_symlink() for path in (raw, raw.parent, workers_root)),
                "worker output escapes its owned directory")
        require(raw not in seen, "duplicate worker output path")
        seen.add(raw)
        # Canonical byte-preserving gzip archives are authoritative. Completed
        # suites may reclaim the redundant originals after archiving them.
        if raw.exists():
            require(sha(raw) == worker["sha256"], "actual worker raw hash differs")
        journal = raw.with_suffix(".jsonl")
        require(not journal.exists() and not journal.is_symlink(), "canonical worker recovery cleanup incomplete")


def load_selected(raw_path, cohorts, trials):
    """Return (raw, four-field sample groups, complete inventory, evidence Paths)."""
    selected = profile(cohorts, trials)
    raw_path = Path(raw_path).resolve()
    directory, suite_root = raw_path.parent, raw_path.parent.parent
    require(raw_path.name == "api.json.gz" and directory.name == "merged", "expected canonical merged/api.json.gz")
    require(not (directory / "api.json").exists(), "selected suite retains a redundant plain aggregate")
    evidence = [VALIDATOR, Path(__file__).resolve(), raw_path]
    files = ("provenance.json", "coverage.json", "api-coverage.json", "report-api.py", "json_io.py",
             "check-api-coverage.py", "merge-provenance.json")
    evidence.extend(directory / name for name in files)
    published, coverage, inventory = (read_json(directory / name) for name in files[:3])
    raw_hash = sha(raw_path)
    require(published["input_sha256"] == coverage["input_sha256"] == raw_hash, "publication raw identity differs")
    require(published["input_file"] == "api.json.gz" and published["input_encoding"] == "gzip", "publication gzip identity differs")
    helper_hash = sha(directory / "json_io.py")
    require(helper_hash == published["json_io_sha256"] == coverage["json_io_sha256"], "archived JSON reader hash differs")
    with readers(directory) as load_json:
        data = load_json(raw_path)
        manifest = data["provenance"]["source_manifest"]
        for filename, receipt in (("report-api.py", "generator_sha256"), ("check-api-coverage.py", "checker_sha256"),
                                  ("api-coverage.json", "inventory_sha256")):
            relative = filename if filename.endswith(".json") else "tools/" + filename
            digest = sha(directory / filename)
            require(digest == manifest[relative], f"archived tool/catalog differs from source manifest: {filename}")
            require(digest == (published if receipt == "generator_sha256" else coverage)[receipt],
                    f"publication tool/catalog receipt differs: {filename}")
        require(helper_hash == manifest["tools/json_io.py"], "JSON reader differs from measured input")
        reporter, checker = module(directory / "report-api.py"), module(directory / "check-api-coverage.py")
        groups = reporter.validate(data)
        actual = {(k, p, n) for k in data["kinds"] for p in data["placements"] for n in data["sizes"]}
        require(actual == selected and data["trials"] == trials, "suite differs from explicit selected profile")
        full = reporter.full_default_matrix(data)
        require(published["provenance"] == data["provenance"] and published["coverage"] == coverage
                and published["full_default_matrix"] is full, "publication provenance/scope differs")
        orchestration = data["provenance"]["orchestration"]
        require(read_json(directory / "merge-provenance.json") == dict(orchestration, aggregate_sha256=raw_hash), "merge receipt differs")
        require(orchestration["mandatory_publication_gate"] == dict(path="bench/tools/report-api.py",
                sha256=published["generator_sha256"], mode="--check-only"), "publication gate differs")
        paths = {"suite_root": suite_root, "directory": directory}
        for record in orchestration["host_orchestration_inputs"]:
            name = PurePosixPath(record["source_path"]).name
            require(name not in paths, f"ambiguous orchestration input: {name}")
            paths[name] = FROZEN.verify_record(directory, record)
            evidence.append(paths[name])
        for record in orchestration["source_inputs"]:
            evidence.append(FROZEN.verify_record(directory, record))
        require(read_json(paths["source-before-build.json"]) == manifest, "build source manifest differs")
        saved_manifest = suite_root / "source-manifest.json"
        require(saved_manifest.read_bytes() == paths["source-before-build.json"].read_bytes(), "source archive manifest differs from build input")
        evidence.append(saved_manifest)
        sources = FROZEN.source_archive(paths["source-inputs.tar.gz"], manifest)
        require(set(checker.KINDS) == set(inventory["case_catalog"]) == FROZEN.NEW_KINDS,
                "archived checker/catalog family set differs")
        required, known, binding_sources = FROZEN.inventory_classes(checker, inventory, sources)
        summary = checker.validate_results(data, required, known, inventory, allow_subset=not full)
        require(all(coverage.get(key) == value for key, value in summary.items()), "publication coverage result differs")
        checked = {"tools/check-api-coverage.py": manifest["tools/check-api-coverage.py"], "api-coverage.json": manifest["api-coverage.json"],
                   "tools/json_io.py": helper_hash, **{path: manifest[path] for path in binding_sources}}
        require(coverage["checked_source_inputs"] == checked, "publication checked-source receipt differs")
        case_count = sum(len(inventory["case_catalog"][kind]) for kind, _, _ in selected)
        require(len(groups) == case_count and len(data["samples"]) == case_count * trials, "catalog-derived sample count differs")
        require(orchestration["selected_samples"] == len(data["samples"]) and orchestration["selected_cohorts"] == len(selected), "merge selected totals differ")
        matrix = orchestration["requested_matrix"]
        require(matrix["configuration"] == {field: data[field] for field in ("kinds", "placements", "sizes", "trials")}
                and matrix["full_default_matrix"] is full and matrix["allow_subset"] is (not full), "merge requested matrix/scope differs")
        require(FROZEN.verify_record(directory, matrix["plan"]) == paths["parallel-plan.json"], "merge plan receipt differs")
        require(set(published["artifacts"]) == set(data["artifacts"]), "publication artifact matrix differs")
        for name, artifact in data["artifacts"].items():
            path = FROZEN.archive_path(directory, artifact["path"])
            require(path.stat().st_size == artifact["bytes"] and sha(path) == artifact["sha256"], f"Wasm bytes differ: {name}")
            require(all(published["artifacts"][name][field] == artifact[field] for field in ("sha256", "bytes", "target")), f"published Wasm differs: {name}")
            evidence.append(path)
        FROZEN.check_entries(data)

        def validated_shard(path):
            shard = load_json(path)
            reporter.validate(shard)
            FROZEN.check_entries(shard)
            return shard

        FROZEN.check_execution(data, orchestration["source_inputs"], paths, manifest, evidence, validated_shard)
        worker_cleanup(suite_root, read_json(paths["execution.json"]), evidence)
    require(sha(raw_path) == raw_hash, "raw input changed during decoding")
    return data, groups, inventory, sorted(set(evidence))
