"""Qualify archived API suites without reading mutable benchmark sources.

The archived checker scans hash-verified binding sources. Its publication receipt
attests exclusion-document existence at publication: those prose documents were
not all archived and are deliberately not requalified against today's files.
"""
from __future__ import annotations

from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import posixpath
import shlex
import sys
import tarfile
import tempfile
from types import ModuleType

ROOT = Path(__file__).resolve().parents[4]
BASELINE_KINDS = frozenset(("map", "set", "deque", "history-ring", "append-log", "node-store", "rtree", "cell", "blob"))
NEW_KINDS = BASELINE_KINDS | {"radix-map", "hash-map", "hash-set", "bloom-filter"}
BASELINE_PIN = ROOT / "research/artifacts/2026-10-17-new-collections/baseline.json"
BASELINE_PIN_SHA256 = "ea8a591e549f72aacad151d37d788df8c9071b5bc9d5e1510aa36a2b8550dbef"
BINDING = "../ver1/crates/cdk-rsx-collections/src/binding"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_json(path):
    return json.loads(Path(path).read_bytes())


def module(path):
    """Execute only the archived source, without creating archive __pycache__."""
    result = ModuleType("archived_" + Path(path).stem.replace("-", "_"))
    result.__file__ = str(path)
    exec(compile(Path(path).read_bytes(), str(path), "exec"), result.__dict__)
    return result


def archive_path(directory, relative):
    path = PurePosixPath(relative)
    require(not path.is_absolute() and ".." not in path.parts, f"invalid archive path: {relative}")
    resolved = (directory / relative).resolve()
    require(resolved.is_relative_to(directory.resolve()), f"archive path escaped: {relative}")
    return resolved


def verify_record(directory, record):
    path = archive_path(directory, record["archive_path"])
    compressed = record.get("archive_encoding") == "gzip"
    require(path.stat().st_size == record["archive_bytes" if compressed else "bytes"], f"archive length changed: {path}")
    require(sha(path) == record["archive_sha256" if compressed else "sha256"], f"archive hash changed: {path}")
    if compressed:
        require(record["source_encoding"] in {"json", "gzip"}, "unknown source encoding")
        if record["source_encoding"] == "gzip":
            require(record["sha256"] == record["archive_sha256"] and record["bytes"] == record["archive_bytes"], "copied gzip identity differs")
        else:
            digest, length = hashlib.sha256(), 0
            with gzip.open(path, "rb") as stream:
                while chunk := stream.read(1024 * 1024):
                    digest.update(chunk)
                    length += len(chunk)
            require(digest.hexdigest() == record["sha256"] and length == record["bytes"], f"restored source identity differs: {path}")
    return path


def source_archive(path, manifest):
    """Read the small source archive only; never extract arbitrary tar members."""
    expected = {"inputs/" + relative.replace("..", "_parent"): relative for relative in manifest}
    require(len(expected) == len(manifest), "ambiguous archived source paths")
    contents = {}
    with tarfile.open(path, "r:gz") as archive:
        members = archive.getmembers()
        require(len(members) == len(expected) and {m.name for m in members} == set(expected), "source archive closure differs from manifest")
        for member in members:
            require(member.isfile(), f"non-file source archive entry: {member.name}")
            content = archive.extractfile(member).read()
            relative = expected[member.name]
            require(hashlib.sha256(content).hexdigest() == manifest[relative], f"archived source changed: {relative}")
            contents[relative] = content
    return contents


def inventory_classes(checker, inventory, sources):
    """Recheck declarations/classifications; preserve the original prose receipt."""
    require(inventory.get("schema_version") == 1, "unsupported inventory schema")
    binding_sources = {path: content for path, content in sources.items()
                       if path == BINDING + ".rs" or path.startswith(BINDING + "/") and path.endswith(".rs")}
    with tempfile.TemporaryDirectory(prefix="archived-bindings-", dir=Path(__file__).parent) as temporary:
        checker.ROOT = Path(temporary)
        checker.BINDING = checker.ROOT / BINDING.removeprefix("../")
        for relative, content in binding_sources.items():
            path = archive_path(checker.ROOT, relative.removeprefix("../"))
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        declarations = checker.source_inventory()
    require(declarations == inventory["source_declarations"], "archived scoped source declarations differ from reviewed catalog")
    required, known = {kind: set() for kind in checker.KINDS}, set()
    declared = {row["method"] for row in declarations}
    for entry in inventory["methods"]:
        method, category, kinds = entry["method"], entry["category"], entry["kinds"]
        require(method not in known, f"duplicate inventory method: {method}")
        known.add(method)
        require(category in {"timed_scoped", "timed_constructor", "composition", "capability_projection"}, f"unknown classification: {method}")
        require(isinstance(entry.get("reason"), str) and entry["reason"], f"missing classification rationale: {method}")
        require(kinds and set(kinds) <= checker.KINDS and len(kinds) == len(set(kinds)), f"invalid method kinds: {method}")
        if category == "capability_projection":
            require(method == "Collection::bind", "unexpected excluded projection")
        else:
            for kind in kinds:
                required[kind].add(method)
        require(method in declared or category in {"timed_constructor", "composition"}, f"inventory method absent from source: {method}")
    require(declared <= known, "unclassified archived source declarations")
    exclusions = inventory["outside_scoped_timing"]
    require(exclusions and all(item.get("category") and item.get("reason") and item.get("evidence") for item in exclusions), "missing exclusion evidence declarations")
    return required, known, binding_sources


def check_entries(data):
    for sample in data["samples"]:
        for boundary in [sample, *sample["steps"]]:
            for field in ("memory_before", "memory_after"):
                value = boundary[field]["state"]["entries"]
                if sample["kind"] == "bloom-filter":
                    require(value is None, "Bloom entries must be null: cardinality is unavailable")
                else:
                    require(type(value) is int and value >= 0, f"{sample['kind']}: exact entries must be a nonnegative integer")


def check_execution(data, records, paths, manifest, evidence, load_json):
    execution, plan = read_json(paths["execution.json"]), read_json(paths["parallel-plan.json"])
    require(execution["status"] == "complete" and execution["errors"] == [], "execution did not complete cleanly")
    require(plan["schema_version"] == 1, "unsupported execution plan")
    expected_artifacts = {f"artifacts/api/{name}.wasm": value["sha256"] for name, value in data["artifacts"].items()}
    require(plan["artifacts"] == expected_artifacts, "plan artifact matrix differs")
    require(plan["runner_sha256"] == data["provenance"]["runner_sha256"], "plan runner differs")
    expected_guard = dict(status="verified", plan_sha256=sha(paths["parallel-plan.json"]), launcher_sha256=sha(paths["launcher.py"]),
                          runner_sha256=plan["runner_sha256"], source_manifest_sha256=sha(paths["source-before-build.json"]),
                          artifacts=expected_artifacts, source_files=len(manifest))
    require(plan["source_manifest_sha256"] == expected_guard["source_manifest_sha256"], "plan source manifest differs")
    for side in ("before", "after"):
        guard = execution[side]
        require({key: value for key, value in guard.items() if key != "checked_unix_ms"} == expected_guard, f"{side} execution guard differs")
    require(execution["plan_sha256"] == expected_guard["plan_sha256"] and execution["launcher_sha256"] == expected_guard["launcher_sha256"], "execution identity differs")
    require(execution["started_unix_ms"] <= execution["before"]["checked_unix_ms"] <= data["started_unix_ms"] <= data["finished_unix_ms"] <= execution["after"]["checked_unix_ms"] <= execution["finished_unix_ms"], "execution guard timing does not enclose measurements")
    require(sha(paths["launcher.py"]) == manifest["tools/run-api-shards.py"], "launcher differs from frozen source")
    require(sha(paths["merge-api-shards.py"]) == manifest["tools/merge-api-shards.py"], "merger differs from frozen source")
    for field in ("kinds", "placements", "sizes", "trials"):
        require(plan["configuration"][field] == data[field], f"planned {field} differs")
    workers = {worker["id"]: worker for worker in execution["workers"]}
    require(len(workers) == len(execution["workers"]) == len(plan["workers"]) and set(workers) == {worker["id"] for worker in plan["workers"]}, "execution worker matrix differs")
    require(type(execution["jobs"]) is int and execution["jobs"] > 0 and execution["effective_jobs"] == min(execution["jobs"], len(workers)), "invalid execution concurrency")
    source_records = {record["source_path"]: record for record in records}
    require(len(source_records) == len(records) == len(workers), "source shard/worker matrix differs")
    execution_record = next(record for record in data["provenance"]["orchestration"]["host_orchestration_inputs"] if PurePosixPath(record["source_path"]).name == "execution.json")
    origin = PurePosixPath(execution_record["source_path"]).parent
    cohort_counts = Counter()
    sample_key = lambda sample: tuple(sample[field] for field in ("kind", "placement", "size", "operation", "trial"))
    merged_samples = {sample_key(sample): sample for sample in data["samples"]}
    case_key = lambda case: tuple(case[field] for field in ("kind", "placement", "size", "operation"))
    merged_cases = {case_key(case): case for case in data["expected_cases"]}
    seen_samples = set()
    for planned in plan["workers"]:
        worker = workers[planned["id"]]
        require(worker["status"] == "complete" and worker["exit_code"] == 0, f"worker failed: {worker['id']}")
        require(worker["role"] == planned["role"] == "measurement", "unexpected worker role")
        require(worker["selection"] == {field: planned[field] for field in ("kinds", "placements", "sizes", "trials")}, "worker selection differs")
        cleanup = worker["driver_cleanup"]
        require(cleanup.get("reaped") is True and cleanup.get("exit_code") == 0 and cleanup.get("pid") == worker["pid"] and not cleanup.get("error"), "worker driver cleanup failed")
        require(worker.get("temporary_removed") is True and not worker.get("error") and not worker.get("cleanup_error"), "worker cleanup failed")
        require(all(server.get("stopped") is True and server.get("final_state") in {"gone", "zombie", "identity_changed"} and not server.get("error") for server in worker["server_cleanup"]), "PocketIC process cleanup failed")
        record = source_records.get(str(origin / worker["output"]))
        require(record is not None and record["sha256"] == worker["sha256"] and record["selected_samples"] == worker["samples"], "worker source receipt differs")
        require(record["original_status"] == "complete" and record["discarded_incomplete_cohorts"] == [], "incomplete shard in full suite")
        shard = load_json(archive_path(paths["directory"], record["archive_path"]))
        require(shard["status"] == "complete" and len(shard["samples"]) == worker["samples"], "shard sample count differs")
        require({field: shard[field] for field in worker["selection"]} == worker["selection"], "shard selection differs")
        require(shard["provenance"] == {key: value for key, value in data["provenance"].items() if key != "orchestration"}, "shard provenance differs")
        require(all(shard[field] == data[field] for field in ("schema_version", "metric", "memory_metric", "fixture", "workload")), "shard workload differs")
        require(execution["before"]["checked_unix_ms"] <= worker["started_unix_ms"] <= shard["started_unix_ms"] <= shard["finished_unix_ms"] <= worker["finished_unix_ms"] <= execution["after"]["checked_unix_ms"], "shard execution times differ")
        require(set(shard["artifacts"]) == {f"{kind}-{placement}" for kind in shard["kinds"] for placement in shard["placements"]}, "shard artifact matrix differs")
        for name, artifact in shard["artifacts"].items():
            require(all(artifact[field] == data["artifacts"][name][field] for field in ("sha256", "bytes", "target")), "shard Wasm identity differs")
        shard_cohorts = set()
        for sample in shard["samples"]:
            key = sample_key(sample)
            require(key not in seen_samples and merged_samples.get(key) == sample, f"merged sample differs from archived shard: {key}")
            seen_samples.add(key)
            shard_cohorts.add(key[:3])
        require(shard_cohorts == {tuple(cohort) for cohort in record["selected_cohorts"]}, "selected shard cohorts differ")
        require(shard_cohorts == {(kind, placement, size) for kind in shard["kinds"] for placement in shard["placements"] for size in shard["sizes"]}, "shard samples differ from requested cohorts")
        shard_cases = {case_key(case): case for case in shard["expected_cases"]}
        require(len(shard_cases) == len(shard["expected_cases"]) and shard_cases == {key: case for key, case in merged_cases.items() if key[:3] in shard_cohorts}, "shard expected cases differ from aggregate")
        cohort_counts.update(tuple(cohort) for cohort in record["selected_cohorts"])
    require(seen_samples == merged_samples.keys(), "merged samples are not the complete archived shard union")
    expected_cohorts = {(kind, placement, size) for kind in data["kinds"] for placement in data["placements"] for size in data["sizes"]}
    require(cohort_counts == Counter({cohort: 1 for cohort in expected_cohorts}), "shard cohort ownership differs")
    audit = read_json(paths["compiler-input-audit.json"])
    require(audit["missing"] == [] and set(audit["dependencies"]) == set(data["artifacts"]), "compiler closure matrix differs")
    bench = PurePosixPath(plan["bench_root"])
    for name, dependency in audit["dependencies"].items():
        dep_path = paths["suite_root"] / "dep-info" / f"{name}.d"
        require(sha(dep_path) == dependency["dep_info_sha256"], f"compiler dep-info changed: {name}")
        evidence.append(dep_path)
        logical = dep_path.read_text().replace("\\\n", "")
        inputs = set()
        for word in shlex.split(logical.splitlines()[0].split(": ", 1)[1]):
            source = PurePosixPath(posixpath.normpath(word if word.startswith("/") else str(bench / word)))
            if not source.is_relative_to(bench.parent) or "target" in source.relative_to(bench.parent).parts:
                continue
            inputs.add(posixpath.relpath(source, bench))
        require(inputs and sorted(inputs) == dependency["inputs"] and inputs <= manifest.keys(), f"compiler input closure differs: {name}")


def load_suite(raw_path, expected_kinds):
    """Return (raw data, validated sample groups, frozen inventory, evidence Paths)."""
    raw_path = Path(raw_path).resolve()
    directory, kinds = raw_path.parent, frozenset(expected_kinds)
    require(kinds in (BASELINE_KINDS, NEW_KINDS), "expected kinds must identify the accepted or expanded full suite")
    require(raw_path.name == ("api.json" if kinds == BASELINE_KINDS else "api.json.gz"), "unexpected canonical raw filename")
    evidence = [raw_path, directory / "provenance.json", directory / "coverage.json", directory / "api-coverage.json", directory / "report-api.py", directory / "check-api-coverage.py", directory / "merge-provenance.json"]
    published, coverage, inventory = (read_json(directory / name) for name in ("provenance.json", "coverage.json", "api-coverage.json"))
    raw_hash = sha(raw_path)
    require(published["input_sha256"] == coverage["input_sha256"] == raw_hash, "publication raw identity differs")
    helper = directory / "json_io.py"
    previous = sys.modules.get("json_io")
    try:
        if kinds == NEW_KINDS:
            require(not (directory / "api.json").exists(), "expanded suite retains a redundant plain aggregate")
            require(sha(helper) == published["json_io_sha256"] == coverage["json_io_sha256"], "archived JSON reader hash differs")
            sys.modules["json_io"] = module(helper)
            evidence.append(helper)
            load_json = sys.modules["json_io"].load_json
            data = load_json(raw_path)
            require(published["input_file"] == raw_path.name and published["input_encoding"] == "gzip", "publication gzip identity differs")
        else:
            load_json = read_json
            data = read_json(raw_path)
        manifest = data["provenance"]["source_manifest"]
        for filename, receipt in (("report-api.py", "generator_sha256"), ("check-api-coverage.py", "checker_sha256"), ("api-coverage.json", "inventory_sha256")):
            relative = filename if filename.endswith(".json") else "tools/" + filename
            digest = sha(directory / filename)
            require(digest == manifest[relative], f"archived tool/catalog differs from source manifest: {filename}")
            require(digest == (published if receipt == "generator_sha256" else coverage)[receipt], f"publication tool/catalog receipt differs: {filename}")
        if kinds == NEW_KINDS:
            require(sha(helper) == manifest["tools/json_io.py"], "JSON reader differs from measured input")
        reporter = module(directory / "report-api.py")
        groups = reporter.validate(data)
    finally:
        if previous is None:
            sys.modules.pop("json_io", None)
        else:
            sys.modules["json_io"] = previous
    require(sha(raw_path) == raw_hash, "raw input changed during decoding")
    require(set(data["kinds"]) == kinds and set(data["placements"]) == {"retained", "stable"} and set(data["sizes"]) == {100, 10000, 100000} and data["trials"] == 3, "incomplete full suite configuration")
    require(published["provenance"] == data["provenance"] and published["coverage"] == coverage and published["full_default_matrix"] is True, "publication provenance differs")
    orchestration = data["provenance"]["orchestration"]
    require(read_json(directory / "merge-provenance.json") == dict(orchestration, aggregate_sha256=raw_hash), "merge receipt differs")
    require(orchestration["mandatory_publication_gate"] == dict(path="bench/tools/report-api.py", sha256=published["generator_sha256"], mode="--check-only"), "publication gate differs")
    paths = {"suite_root": directory.parent, "directory": directory}
    for record in orchestration["host_orchestration_inputs"]:
        name = PurePosixPath(record["source_path"]).name
        require(name not in paths, f"ambiguous orchestration input: {name}")
        paths[name] = verify_record(directory, record)
        evidence.append(paths[name])
    for record in orchestration["source_inputs"]:
        evidence.append(verify_record(directory, record))
    require(read_json(paths["source-before-build.json"]) == manifest, "build source manifest differs")
    saved_manifest = directory.parent / "source-manifest.json"
    require(saved_manifest.read_bytes() == paths["source-before-build.json"].read_bytes(), "source archive manifest differs from build input")
    evidence.append(saved_manifest)
    sources = source_archive(paths["source-inputs.tar.gz"], manifest)
    checker = module(directory / "check-api-coverage.py")
    require(set(checker.KINDS) == kinds and set(inventory["case_catalog"]) == kinds, "archived checker/catalog family set differs")
    required, known, binding_sources = inventory_classes(checker, inventory, sources)
    summary = checker.validate_results(data, required, known, inventory)
    require(all(coverage.get(key) == value for key, value in summary.items()), "publication coverage result differs")
    checked = {"tools/check-api-coverage.py": manifest["tools/check-api-coverage.py"], "api-coverage.json": manifest["api-coverage.json"], **{path: manifest[path] for path in binding_sources}}
    if kinds == NEW_KINDS:
        checked["tools/json_io.py"] = manifest["tools/json_io.py"]
    require(coverage["checked_source_inputs"] == checked, "publication checked-source receipt differs")
    case_count = sum(len(cases) for cases in inventory["case_catalog"].values()) * 2 * 3
    require(len(groups) == case_count and len(data["samples"]) == case_count * 3, "catalog-derived sample count differs")
    require(orchestration["selected_samples"] == len(data["samples"]) and orchestration["selected_cohorts"] == len(kinds) * 6, "merge selected totals differ")
    matrix = orchestration["requested_matrix"]
    require(matrix["configuration"] == {field: data[field] for field in ("kinds", "placements", "sizes", "trials")} and matrix["full_default_matrix"] is True and matrix["allow_subset"] is False, "merge requested matrix differs")
    require(verify_record(directory, matrix["plan"]) == paths["parallel-plan.json"], "merge plan receipt differs")
    require(set(published["artifacts"]) == set(data["artifacts"]), "publication artifact matrix differs")
    for name, artifact in data["artifacts"].items():
        path = archive_path(directory, artifact["path"])
        require(path.stat().st_size == artifact["bytes"] and sha(path) == artifact["sha256"], f"Wasm bytes differ: {name}")
        require(all(published["artifacts"][name][field] == artifact[field] for field in ("sha256", "bytes", "target")), f"published Wasm differs: {name}")
        evidence.append(path)
    check_entries(data)
    check_execution(data, orchestration["source_inputs"], paths, manifest, evidence, load_json)
    if kinds == BASELINE_KINDS:
        require(sha(BASELINE_PIN) == BASELINE_PIN_SHA256, "accepted baseline pin changed")
        pin = read_json(BASELINE_PIN)
        require(raw_hash == pin["inputs"][pin["baseline_api"]] and len(groups) == 2004, "suite is not the accepted pinned baseline")
        require(sha(paths["source-before-build.json"]) == pin["inputs"][pin["source_manifest"]], "baseline source pin differs")
        audit_key = str(PurePosixPath(pin["baseline_api"]).parents[1] / "compiler-input-audit.json")
        require(sha(paths["compiler-input-audit.json"]) == pin["inputs"][audit_key], "baseline compiler closure pin differs")
        require({"bench/" + path: digest for path, digest in read_json(paths["parallel-plan.json"])["artifacts"].items()} == pin["baseline_wasms"], "baseline Wasm pin differs")
        evidence.append(BASELINE_PIN)
    return data, groups, inventory, sorted(set(evidence))
