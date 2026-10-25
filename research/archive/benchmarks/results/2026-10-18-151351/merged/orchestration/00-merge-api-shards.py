#!/usr/bin/env python3
"""Merge disjoint, frozen API benchmark shards without rewriting their evidence.

A stopped baseline is accepted only through --baseline plus its append-only
journal. Only complete reviewed kind/placement/size cohorts (all trials) survive;
ordinary shard inputs must already be complete. The frozen publisher is the final
mandatory validation gate. Sample bodies stream through disk, not duplicate lists.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

from json_io import open_text, write_binary_gzip, write_gzip

REPO = Path(__file__).resolve().parents[2]
BENCH = REPO / "bench"
REPORTER = BENCH / "tools/report-api.py"
INVENTORY = BENCH / "api-coverage.json"
JSON_IO = BENCH / "tools/json_io.py"
COHORT_FIELDS = ("kind", "placement", "size")
CASE_FIELDS = (*COHORT_FIELDS, "operation")
SHARED_FIELDS = ("schema_version", "metric", "memory_metric", "fixture", "workload", "provenance")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha_stream(stream):
    digest = hashlib.sha256()
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(block)
    return digest.hexdigest()


def sha_file(path):
    with Path(path).open("rb") as stream:
        return sha_stream(stream)


def encoded(value):
    return json.dumps(value, separators=(",", ":"), sort_keys=True)


def identity(sample):
    return tuple(sample[field] for field in (*CASE_FIELDS, "trial"))


def cohort(sample):
    return tuple(sample[field] for field in COHORT_FIELDS)


class JsonStream:
    """Incremental JSON values; top-level samples are yielded one at a time."""
    def __init__(self, stream, chunk_size=65536):
        self.stream, self.chunk_size = stream, chunk_size
        self.buffer, self.position, self.eof = "", 0, False
        self.decoder = json.JSONDecoder()

    def more(self):
        self.buffer = self.buffer[self.position:]
        self.position = 0
        chunk = self.stream.read(self.chunk_size)
        self.buffer += chunk
        self.eof = not chunk

    def peek(self):
        while self.position == len(self.buffer) and not self.eof:
            self.more()
        return self.buffer[self.position:self.position + 1]

    def space(self):
        while self.peek() and self.peek().isspace():
            self.position += 1

    def take(self, character):
        self.space()
        require(self.peek() == character, f"malformed JSON: expected {character!r}")
        self.position += 1

    def value(self):
        self.space()
        while True:
            try:
                value, end = self.decoder.raw_decode(self.buffer, self.position)
                if end == len(self.buffer) and not self.eof:
                    self.more()
                    continue
                # A number may end at a chunk boundary inside an exponent.
                if end < len(self.buffer) and self.buffer[end] not in ",]}: \t\r\n":
                    if not self.eof:
                        self.more()
                        continue
                    raise ValueError("invalid JSON value boundary")
                self.position = end
                return value
            except json.JSONDecodeError:
                if self.eof:
                    raise
                self.more()


def document(path, chunk_size=65536):
    with open_text(path) as stream:
        reader = JsonStream(stream, chunk_size)
        reader.take("{")
        fields = set()
        reader.space()
        while reader.peek() != "}":
            name = reader.value()
            require(isinstance(name, str) and name not in fields, "duplicate/non-string top-level JSON field")
            fields.add(name)
            reader.take(":")
            if name == "samples":
                reader.take("[")
                reader.space()
                while reader.peek() != "]":
                    yield "sample", reader.value()
                    reader.space()
                    if reader.peek() == "]":
                        break
                    reader.take(",")
                    reader.space()
                    require(reader.peek() != "]", "trailing comma in samples array")
                reader.take("]")
            else:
                yield name, reader.value()
            reader.space()
            if reader.peek() == "}":
                break
            reader.take(",")
            reader.space()
            require(reader.peek() != "}", "trailing comma in JSON object")
        reader.take("}")
        reader.space()
        require(not reader.peek(), "trailing content after JSON document")
        require("samples" in fields, "missing samples field")


def copy_evidence(source, destination):
    source = Path(source).resolve()
    initial_hash = sha_file(source)
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    require(sha_file(destination) == initial_hash == sha_file(source), f"input changed while archiving: {source}")
    return {"source_path": str(source), "sha256": initial_hash, "bytes": destination.stat().st_size}


def archive_json(source, destination):
    """Archive exact source bytes; distinguish source and stored gzip identities."""
    source = Path(source).resolve()
    initial_hash, initial_size = sha_file(source), source.stat().st_size
    destination.parent.mkdir(parents=True, exist_ok=True)
    compressed = source.suffix == ".gz"
    if compressed:
        shutil.copyfile(source, destination)
    else:
        with source.open("rb") as raw, write_binary_gzip(destination) as archive:
            shutil.copyfileobj(raw, archive, length=1024 * 1024)
        with gzip.open(destination, "rb") as restored:
            require(sha_stream(restored) == initial_hash, f"archive bytes differ from source: {source}")
    archive_hash = sha_file(destination)
    require(not compressed or archive_hash == initial_hash, f"compressed input changed while archiving: {source}")
    require(sha_file(source) == initial_hash and source.stat().st_size == initial_size, f"input changed while archiving: {source}")
    return {"source_path": str(source), "sha256": initial_hash, "bytes": initial_size,
        "source_encoding": "gzip" if compressed else "json", "archive_encoding": "gzip",
        "archive_sha256": archive_hash, "archive_bytes": destination.stat().st_size}


def load_contract():
    return json.loads(INVENTORY.read_text())


def run_publication_gate(path):
    result = subprocess.run([sys.executable, str(REPORTER), str(path), "--check-only"], capture_output=True, text=True)
    require(result.returncode == 0, f"frozen publication gate rejected aggregate:\n{result.stdout}{result.stderr}")
    return result.stdout.strip()


def matrix_configuration(contract, matrix_path, allow_subset):
    canonical = contract["full_suite"]
    require(not allow_subset or matrix_path, "--allow-subset requires an explicit --matrix plan")
    configuration = canonical
    plan_hash = None
    if matrix_path:
        plan_bytes = Path(matrix_path).read_bytes()
        plan_hash = hashlib.sha256(plan_bytes).hexdigest()
        configuration = json.loads(plan_bytes)["configuration"]
    require(isinstance(configuration, dict) and set(configuration) == {"kinds", "placements", "sizes", "trials"}, "matrix configuration must declare kinds, placements, sizes and trials")
    for field in ("kinds", "placements", "sizes"):
        values = configuration[field]
        require(isinstance(values, list) and values and len(values) == len(set(values)), f"matrix {field} must be nonempty and unique")
    require(set(configuration["kinds"]) <= set(canonical["kinds"]), "unknown matrix collection kind")
    require(set(configuration["placements"]) <= set(canonical["placements"]), "unknown matrix placement")
    require(all(type(size) is int and 64 <= size <= 100000 for size in configuration["sizes"]), "matrix sizes must be integers in 64..100000")
    require(type(configuration["trials"]) is int and 1 <= configuration["trials"] <= 10, "matrix trials must be an integer in 1..10")
    is_default = all(set(configuration[field]) == set(canonical[field]) for field in ("kinds", "placements", "sizes")) and configuration["trials"] == canonical["trials"]
    require(is_default or allow_subset, "nondefault matrix requires explicit --allow-subset")
    return configuration, is_default, plan_hash


def merge(baseline, journal, shards, output_dir, orchestration=(), control_attestation=None, matrix=None, allow_subset=False):
    require(bool(baseline) == bool(journal), "baseline and journal must be supplied together")
    baseline = Path(baseline).resolve() if baseline else None
    journal = Path(journal).resolve() if journal else None
    shards = [Path(path).resolve() for path in shards]
    output_dir = Path(output_dir).resolve()
    require(shards and len(shards) == len(set(shards)) and baseline not in shards, "missing/duplicate shard paths")
    require(not output_dir.exists(), f"refusing to overwrite aggregate directory: {output_dir}")
    require(output_dir.parent.is_dir(), "aggregate parent must already exist")
    contract = load_contract()
    full, is_default, matrix_hash = matrix_configuration(contract, matrix, allow_subset)
    require(not baseline or is_default, "interrupted baseline/control continuation requires the full default matrix")
    catalogs = {kind: {case["operation"]: case for case in rows} for kind, rows in contract["case_catalog"].items()}
    require(set(catalogs) == set(contract["full_suite"]["kinds"]), "catalog/full suite kinds disagree")
    for kind, rows in contract["case_catalog"].items():
        require(len(catalogs[kind]) == len(rows), f"duplicate catalog case: {kind}")
    expected_cohorts = {(kind, placement, size) for kind in full["kinds"] for placement in full["placements"] for size in full["sizes"]}
    selected = {}
    baseline_hashes = {}
    all_cases = {}
    artifacts = {}
    inputs = []
    starts, finishes = [], []
    shared = None
    with tempfile.TemporaryDirectory(prefix=f".{output_dir.name}-merging-", dir=output_dir.parent) as temporary:
        stage = Path(temporary)
        spool = stage / "spool"
        spool.mkdir()
        for input_index, source in enumerate(([baseline] if baseline else []) + shards):
            is_baseline = baseline is not None and input_index == 0
            input_name = "baseline" if is_baseline else f"shard-{input_index + (baseline is None):02}"
            archive_path = stage / "inputs" / input_name / "api.json.gz"
            record = dict(archive_json(source, archive_path), role=input_name, archive_path=str(archive_path.relative_to(stage)))
            metadata, prefix = {}, []
            cohorts = {}
            sample_seen = set()
            cohort_order = []
            sample_count = 0

            def accept(sample):
                nonlocal sample_count
                sample_key, cohort_key = identity(sample), cohort(sample)
                require(sample_key not in sample_seen, f"duplicate sample in {input_name}: {sample_key}")
                sample_seen.add(sample_key)
                require(cohort_key in expected_cohorts, f"sample outside requested cohort matrix: {sample_key}")
                require(type(sample["trial"]) is int and 1 <= sample["trial"] <= full["trials"], f"invalid trial: {sample_key}")
                require(sample.get("verified") is True, f"unverified sample: {sample_key}")
                require(sample["operation"] in catalogs[sample["kind"]], f"unreviewed case: {sample_key}")
                require(set(sample["methods"]) == set(catalogs[sample["kind"]][sample["operation"]]["methods"]), f"method mapping differs from reviewed catalog: {sample_key}")
                require(type(sample["operations"]) is int and sample["operations"] > 0 and sample["unit"], f"invalid denominator: {sample_key}")
                if cohort_key not in cohorts:
                    cohorts[cohort_key] = {"samples": set(), "cases": {}, "path": spool / f"{input_index}-{len(cohorts)}.jsonl"}
                    cohort_order.append(cohort_key)
                require(cohort_order[-1] == cohort_key, f"noncontiguous cohort in {input_name}: {cohort_key}")
                group = cohorts[cohort_key]
                group["samples"].add((sample["operation"], sample["trial"]))
                case = {field: sample[field] for field in (*CASE_FIELDS, "methods", "operations", "unit")}
                previous = group["cases"].setdefault(sample["operation"], case)
                require(previous == case, f"case changes across trials: {sample_key}")
                with group["path"].open("a", encoding="utf-8") as handle:
                    handle.write(encoded(sample) + "\n")
                if is_baseline:
                    baseline_hashes[sample_key] = hashlib.sha256(encoded(sample).encode()).hexdigest()
                sample_count += 1

            for name, value in document(archive_path):
                if name == "sample":
                    if is_baseline:
                        prefix.append((identity(value), hashlib.sha256(encoded(value).encode()).hexdigest()))
                    else:
                        accept(value)
                else:
                    metadata[name] = value
            if is_baseline:
                require(metadata.get("status") in {"running", "failed"}, "baseline must retain its original interrupted status")
                journal_archive = archive_path.parent / "api.jsonl"
                journal_record = copy_evidence(journal, journal_archive)
                journal_record["archive_path"] = str(journal_archive.relative_to(stage))
                record["journal"] = journal_record
                with journal_archive.open(encoding="utf-8") as handle:
                    for index, line in enumerate(handle):
                        require(line.endswith("\n"), "baseline journal has an incomplete trailing record")
                        sample = json.loads(line)
                        if index < len(prefix):
                            require(prefix[index] == (identity(sample), hashlib.sha256(encoded(sample).encode()).hexdigest()), f"baseline checkpoint/journal prefix differs at sample {index}")
                        accept(sample)
                require(sample_count >= len(prefix), "baseline journal is shorter than its checkpoint")
                record["checkpoint_samples"] = len(prefix)
                record["journal_samples"] = sample_count
            else:
                require(metadata.get("status") == "complete", f"ordinary shard is not complete: {source}")
            record["original_status"] = metadata["status"]
            current_shared = {field: metadata[field] for field in SHARED_FIELDS}
            if shared is None:
                shared = current_shared
                manifest = shared["provenance"]["source_manifest"]
                for frozen in (REPORTER, INVENTORY, BENCH / "tools/check-api-coverage.py", JSON_IO):
                    relative = Path(os.path.relpath(frozen, BENCH)).as_posix()
                    require(manifest.get(relative) == sha_file(frozen), f"frozen validation input differs: {relative}")
            require(current_shared == shared, f"shard provenance/workload/metrics differ: {source}")
            require(metadata["trials"] == full["trials"], f"shard trial count differs: {source}")
            requested = {(kind, placement, size) for kind in metadata["kinds"] for placement in metadata["placements"] for size in metadata["sizes"]}
            require(set(cohorts) <= requested <= expected_cohorts, f"shard selection/configuration differs: {source}")
            starts.append(metadata["started_unix_ms"])
            if not is_baseline:
                require(metadata["finished_unix_ms"] >= metadata["started_unix_ms"], f"invalid shard timestamp: {source}")
                finishes.append(metadata["finished_unix_ms"])
            original_cases = {}
            for case in metadata["expected_cases"]:
                case_key = tuple(case[field] for field in CASE_FIELDS)
                require(case_key not in original_cases, f"duplicate expected case: {source}/{case_key}")
                original_cases[case_key] = case
            complete, incomplete = [], []
            for cohort_key in cohort_order:
                group = cohorts[cohort_key]
                wanted = {(operation, trial) for operation in catalogs[cohort_key[0]] for trial in range(1, full["trials"] + 1)}
                if group["samples"] != wanted:
                    incomplete.append({"cohort": list(cohort_key), "observed_samples": len(group["samples"]),
                        "missing": [list(key) for key in sorted(wanted - group["samples"])]})
                    continue
                require(cohort_key not in selected, f"overlapping complete cohort: {cohort_key}")
                selected[cohort_key] = group
                complete.append(list(cohort_key))
                for case in group["cases"].values():
                    case_key = tuple(case[field] for field in CASE_FIELDS)
                    if case_key in original_cases:
                        require(original_cases[case_key] == case, f"expected case metadata differs: {source}/{case_key}")
                    else:
                        require(is_baseline, f"shard lacks expected case: {source}/{case_key}")
                    all_cases[case_key] = case
            if is_baseline:
                require(len(incomplete) <= 1 and (not incomplete or tuple(incomplete[0]["cohort"]) == cohort_order[-1]), "only the final incomplete baseline cohort may be discarded")
            else:
                require(not incomplete and set(cohorts) == requested, f"incomplete ordinary shard: {source}")
                require(set(original_cases) == {tuple(case[field] for field in CASE_FIELDS) for group in cohorts.values() for case in group["cases"].values()}, f"shard expected case matrix differs: {source}")
            record.update(selected_cohorts=complete, discarded_incomplete_cohorts=incomplete,
                selected_samples=sum(len(cohorts[tuple(key)]["samples"]) for key in complete))
            inputs.append(record)
            for name, artifact in metadata["artifacts"].items():
                frozen_identity = {field: artifact[field] for field in ("sha256", "bytes", "target", "original_sha256", "observer")}
                require(artifact["target"] in {"wasm32", "wasm64"}, f"invalid Wasm target: {name}")
                artifact_source = Path(artifact["path"])
                if not artifact_source.is_absolute():
                    artifact_source = source.parent / artifact_source
                require(artifact_source.stat().st_size == artifact["bytes"] and sha_file(artifact_source) == artifact["sha256"], f"artifact changed: {artifact_source}")
                if name in artifacts:
                    require({field: artifacts[name][field] for field in frozen_identity} == frozen_identity, f"artifact differs across shards: {name}")
                else:
                    destination = stage / "artifacts" / f"{name}.wasm"
                    evidence = copy_evidence(artifact_source, destination)
                    require(evidence["sha256"] == artifact["sha256"], f"artifact changed while copying: {name}")
                    original_source = Path(artifact["original_path"])
                    if not original_source.is_absolute(): original_source = source.parent / original_source
                    original_destination = stage / "artifacts" / f"{name}.original.wasm"
                    original_evidence = copy_evidence(original_source, original_destination)
                    require(original_evidence["sha256"] == artifact["original_sha256"], f"original artifact changed: {name}")
                    artifacts[name] = dict(frozen_identity, path=str(destination.relative_to(stage)), original_path=str(original_destination.relative_to(stage)))
        require(set(selected) == expected_cohorts, f"aggregate missing cohorts: {sorted(expected_cohorts - set(selected))}")
        required_artifacts = {f"{kind}-{placement}" for kind in full["kinds"] for placement in full["placements"]}
        require(set(artifacts) == required_artifacts, "aggregate artifact matrix differs")
        control_evidence = None
        require(not baseline or control_attestation, "interrupted baseline aggregation requires a control attestation")
        if control_attestation:
            require(baseline is not None, "this baseline comparison attestation requires its baseline evidence")
            attestation_path = Path(control_attestation).resolve()
            control_archive = stage / "control"
            attestation_record = copy_evidence(attestation_path, control_archive / "attestation.json")
            attestation = json.loads((control_archive / "attestation.json").read_text())
            require(attestation.get("status") == "pass", "parallel control comparison did not pass")
            require(attestation.get("baseline_sha256") == inputs[0]["sha256"] and attestation.get("baseline_journal_sha256") == inputs[0]["journal"]["sha256"], "control attestation names different baseline evidence")
            control_path = Path(attestation["control_path"])
            if not control_path.is_absolute():
                control_path = attestation_path.parent / control_path
            control_name = "api.json.gz"
            control_record = archive_json(control_path, control_archive / control_name)
            require(control_record["sha256"] == attestation.get("control_sha256"), "control raw input hash differs")
            control_meta, control_keys = {}, set()
            for name, value in document(control_archive / control_name):
                if name == "sample":
                    sample_key = identity(value)
                    require(sample_key not in control_keys, f"duplicate control sample: {sample_key}")
                    control_keys.add(sample_key)
                    require(cohort(value) in selected, f"control sample outside selected baseline cohort: {sample_key}")
                    require(baseline_hashes.get(sample_key) == hashlib.sha256(encoded(value).encode()).hexdigest(), f"parallel control differs from original baseline sample: {sample_key}")
                else:
                    control_meta[name] = value
            require(control_meta.get("status") == "complete", "control input is not complete")
            require({field: control_meta[field] for field in SHARED_FIELDS} == shared, "control provenance/workload/metrics differ")
            require(control_meta["kinds"] == ["map"] and set(control_meta["placements"]) == set(full["placements"]) and control_meta["sizes"] == [100] and control_meta["trials"] == 1, "control must cover both Map placements at 100 entries, trial 1")
            wanted_control = {("map", placement, 100, operation, 1) for placement in full["placements"] for operation in catalogs["map"]}
            require(control_keys == wanted_control and len(control_keys) == attestation.get("compared_samples"), "control sample matrix/count differs")
            require(set(control_meta["artifacts"]) == {f"map-{placement}" for placement in full["placements"]}, "control artifact matrix differs")
            control_artifacts = {}
            for name, artifact in control_meta["artifacts"].items():
                require(name in artifacts and all(artifact[field] == artifacts[name][field] for field in ("sha256", "bytes", "target")), f"control artifact differs: {name}")
                control_wasm = Path(artifact["path"])
                if not control_wasm.is_absolute():
                    control_wasm = control_path.parent / control_wasm
                require(control_wasm.stat().st_size == artifact["bytes"] and sha_file(control_wasm) == artifact["sha256"], f"control artifact bytes changed: {name}")
                archived_wasm = control_archive / "artifacts" / f"{name}.wasm"
                copied_wasm = copy_evidence(control_wasm, archived_wasm)
                require(copied_wasm["sha256"] == artifact["sha256"], f"control artifact changed while copying: {name}")
                control_artifacts[name] = dict(copied_wasm, archive_path=str(archived_wasm.relative_to(stage)))
            control_evidence = {"status": "pass", "comparison": "every sample field exactly equals original serial baseline; control samples excluded from aggregate",
                "compared_samples": len(control_keys), "attestation": dict(attestation_record, archive_path="control/attestation.json"),
                "raw": dict(control_record, archive_path=f"control/{control_name}"), "artifacts": control_artifacts}
        tools = []
        tool_paths = [Path(__file__).resolve(), JSON_IO, *[Path(path).resolve() for path in orchestration]]
        require(len(tool_paths) == len(set(tool_paths)), "duplicate orchestration source paths (merger is included automatically)")
        matrix_path = Path(matrix).resolve() if matrix else None
        if matrix_path and matrix_path not in tool_paths:
            tool_paths.append(matrix_path)
        matrix_record = None
        for index, path in enumerate(tool_paths):
            destination = stage / "orchestration" / f"{index:02}-{path.name}"
            record = dict(copy_evidence(path, destination), archive_path=str(destination.relative_to(stage)))
            tools.append(record)
            if path == matrix_path:
                require(record["sha256"] == matrix_hash, "requested matrix changed during merge")
                matrix_record = record
        coverage_methods = defaultdict(set)
        for case in all_cases.values():
            for method in case["methods"]:
                coverage_methods[method].add(f'{case["kind"]}/{case["operation"]}')
        observations = sum(len(group["samples"]) for group in selected.values())
        provenance = dict(shared["provenance"])
        metadata = dict(shared, provenance=provenance, status="complete", started_unix_ms=min(starts), finished_unix_ms=max(finishes),
            kinds=full["kinds"], placements=full["placements"], sizes=full["sizes"], trials=full["trials"],
            expected_cases=[all_cases[key] for key in sorted(all_cases)],
            coverage={"methods": {method: sorted(labels) for method, labels in sorted(coverage_methods.items())}, "classifications": {}},
            artifacts=artifacts)
        provenance["orchestration"] = {"method": "disjoint cohort aggregation; no observation recomputed or averaged",
                "input_archive_policy": "Plain JSON source bytes are gzip-compressed without reserialization; existing gzip sources are copied exactly. sha256/bytes identify the original source; archive_sha256/archive_bytes identify stored gzip bytes. To replay shards, restore each original relative artifact path in a disposable directory from the shared verified artifacts before merging.",
                "assembled_unix_ms": int(time.time() * 1000), "source_inputs": inputs, "host_orchestration_inputs": tools,
                "selected_cohorts": len(selected), "selected_samples": observations,
                "requested_matrix": {"configuration": full, "full_default_matrix": is_default, "allow_subset": allow_subset, "plan": matrix_record},
                "parallel_control": control_evidence,
                "interrupted_baseline_policy": "original checkpoint and complete journal preserved; retain only all-trial catalog-complete cohorts; explicitly discard only final incomplete cohort",
                "mandatory_publication_gate": {"path": str(REPORTER.relative_to(REPO)), "sha256": sha_file(REPORTER), "mode": "--check-only"}}
        candidate = stage / "api.json.gz"
        with write_gzip(candidate) as handle:
            handle.write("{")
            for index, (name, value) in enumerate(metadata.items()):
                if index:
                    handle.write(",")
                handle.write(json.dumps(name) + ":" + encoded(value))
            handle.write(',"samples":[')
            first = True
            for cohort_key in sorted(selected):
                with selected[cohort_key]["path"].open(encoding="utf-8") as samples:
                    for line in samples:
                        if not first:
                            handle.write(",")
                        first = False
                        handle.write(line.rstrip("\n"))
            handle.write("]}\n")
        validation = run_publication_gate(candidate)
        (stage / "merge-validation.txt").write_text(validation + "\n")
        (stage / "merge-provenance.json").write_text(json.dumps(dict(provenance["orchestration"], aggregate_sha256=sha_file(candidate)), indent=2) + "\n")
        shutil.rmtree(spool)
        os.rename(stage, output_dir)
    return {"path": str(output_dir / "api.json.gz"), "samples": observations, "cohorts": len(selected), "discarded": [item for source in inputs for item in source["discarded_incomplete_cohorts"]]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("shards", type=Path, nargs="+")
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--journal", type=Path)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--orchestration", type=Path, action="append", default=[])
    parser.add_argument("--control-attestation", type=Path)
    parser.add_argument("--matrix", type=Path, help="explicit planner JSON with configuration {kinds,placements,sizes,trials}")
    parser.add_argument("--allow-subset", action="store_true", help="allow a nondefault explicit matrix; never infer one from shard contents")
    args = parser.parse_args()
    try:
        result = merge(args.baseline, args.journal, args.shards, args.output_dir, args.orchestration, args.control_attestation, args.matrix, args.allow_subset)
    except (ValueError, KeyError, TypeError, OSError, EOFError) as error:
        print(f"API shard merge rejected: {error}", file=sys.stderr)
        return 1
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
