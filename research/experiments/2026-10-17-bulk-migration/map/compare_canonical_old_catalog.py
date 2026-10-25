#!/usr/bin/env python3
"""Research comparison of the exact old catalog; never publish a canonical suite.

003642's canonical gate correctly rejected its stale API inventory. This reader
retains that failure, validates the old catalog against the frozen baseline,
requires exactly two additional candidate declarations, and leaves them explicitly
unmeasured. It neither edits inputs nor changes the canonical checker.
"""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from contextlib import contextmanager
import gzip
import hashlib
import json
from pathlib import Path
import statistics
import sys
import tempfile
from types import ModuleType

ADDITIONS = [
    {"method": "HashMap::extend_batch", "source": "ver1/crates/cdk-rsx-collections/src/binding/hash.rs", "declaration": "inherent"},
    {"method": "HashSet::extend_batch", "source": "ver1/crates/cdk-rsx-collections/src/binding/hash_set.rs", "declaration": "inherent"},
]
KEY = ("kind", "placement", "size", "operation")
HERE = Path(__file__).resolve().parent


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def decode_shard(packed, row):
    require(len(packed) == row["compressed_bytes"] and
            hashlib.sha256(packed).hexdigest() == row["compressed_sha256"],
            "compressed worker archive changed")
    try:
        raw = gzip.decompress(packed)
    except (OSError, EOFError) as error:
        raise ValueError("invalid worker gzip archive") from error
    require(len(raw) == row["raw_bytes"] and
            hashlib.sha256(raw).hexdigest() == row["raw_sha256"],
            "decompressed worker identity differs from original")
    return raw


def read_worker(path, worker, archive_root, row, archive_only=False):
    require(row["worker_id"] == worker["id"] and
            row["raw_output"] == worker["output"] and
            row["raw_sha256"] == worker["sha256"],
            "worker/archive execution identity differs")
    if path.exists() and not archive_only:
        raw = path.read_bytes()
        source, expected, mode = path, worker["sha256"], "raw"
    else:
        source = archive_root / row["archive_path"]
        require(not (archive_root / "shards").is_symlink() and not source.is_symlink() and
                source.resolve().is_relative_to((archive_root / "shards").resolve()),
                "worker archive path escapes owned shards")
        raw = decode_shard(source.read_bytes(), row)
        expected, mode = row["compressed_sha256"], "archive"
    require(len(raw) == row["raw_bytes"] and
            hashlib.sha256(raw).hexdigest() == worker["sha256"],
            "worker raw identity changed")
    return json.loads(raw), source, expected, mode


def module(content, path, name):
    result = ModuleType(name)
    result.__file__ = str(path)
    exec(compile(content, str(path), "exec"), result.__dict__)
    return result


@contextmanager
def json_reader(content):
    previous = sys.modules.get("json_io")
    sys.modules["json_io"] = module(content, HERE / "frozen-json-io.py", "json_io")
    try:
        yield
    finally:
        if previous is None:
            sys.modules.pop("json_io", None)
        else:
            sys.modules["json_io"] = previous


def declaration_delta(old, actual):
    expected = sorted(old + ADDITIONS, key=lambda row: row["method"])
    require(actual == expected, "candidate declaration delta is not exactly the two reviewed extend_batch methods")
    require(not ({row["method"] for row in old} & {row["method"] for row in ADDITIONS}), "new method already in old declaration set")


def rejected(label, action):
    try:
        action()
    except (ValueError, KeyError, AssertionError):
        return label
    raise ValueError("negative control was incorrectly accepted: " + label)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path("/srv/shared/code/icrustmem"))
    parser.add_argument("--output", type=Path, default=HERE / "evidence/canonical-003642/comparison")
    parser.add_argument("--archived-shards-only", action="store_true",
                        help="verify replay from tracked gzip shards without touching existing raw files")
    args = parser.parse_args()
    root, output = args.root.resolve(), args.output.resolve()
    require(output.is_relative_to(HERE) and not output.exists(), "output must be a new owned research directory")
    reporting = root / "research/experiments/2026-10-17-round8/reporting"
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(reporting))
    import suite_adapter as adapter
    from matched import csv_bytes, fixture_sources, memory_comparison, record
    # The existing reader's disposable binding scan stays in this owned lane.
    adapter.FROZEN.__file__ = __file__
    frozen = adapter.FROZEN
    run = root / "bench/results/2026-10-18-003642"
    baseline = root / "bench/results/2026-10-17-225442/merged/api.json.gz"
    kinds = ("map", "set", "deque", "history-ring", "append-log", "node-store", "rtree", "cell", "blob", "radix-map", "hash-map", "hash-set", "bloom-filter")
    profile = [(k, p, n) for k in kinds for p in ("retained", "stable") for n in (100, 10000, 100000)]
    old_raw, old, inventory, old_evidence = adapter.load_selected(baseline, profile, 3)
    read = lambda p: json.loads(Path(p).read_bytes())
    manifest = read(run / "source-manifest.json")
    require(read(run / "source-before-build.json") == manifest, "source manifests changed")
    sources = frozen.source_archive(run / "source-inputs.tar.gz", manifest)
    old_sources = frozen.source_archive(baseline.parent.parent / "source-inputs.tar.gz", old_raw["provenance"]["source_manifest"])
    require(fixture_sources(manifest) == fixture_sources(old_raw["provenance"]["source_manifest"]), "old benchmark fixture/runner/catalog/tooling changed")
    require(json.loads(sources["api-coverage.json"]) == inventory, "candidate old catalog differs from baseline")
    require(sources["../ver1/.cargo/config.toml"] == old_sources["../ver1/.cargo/config.toml"], "canonical Wasm flags changed")
    with json_reader(sources["tools/json_io.py"]):
        checker = module(sources["tools/check-api-coverage.py"], HERE / "frozen-checker.py", "old_catalog_checker")
        reporter = module(sources["tools/report-api.py"], HERE / "frozen-reporter.py", "old_catalog_reporter")
    # Validate the old classifications using the real archived old declarations.
    required, known, _ = frozen.inventory_classes(checker, inventory, old_sources)
    binding = "../ver1/crates/cdk-rsx-collections/src/binding"
    with tempfile.TemporaryDirectory(prefix="candidate-declarations-", dir=HERE) as temporary:
        checker.ROOT = Path(temporary)
        checker.BINDING = checker.ROOT / binding.removeprefix("../")
        for name, content in sources.items():
            if name == binding + ".rs" or name.startswith(binding + "/") and name.endswith(".rs"):
                path = checker.ROOT / name.removeprefix("../")
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(content)
        actual = checker.source_inventory()
    declaration_delta(inventory["source_declarations"], actual)
    negatives = [
        rejected("unrelated added method", lambda: declaration_delta(inventory["source_declarations"], actual + [dict(ADDITIONS[0], method="HashMap::unreviewed")])),
        rejected("removed old declaration", lambda: declaration_delta(inventory["source_declarations"], actual[1:])),
        rejected("missing reviewed addition", lambda: declaration_delta(inventory["source_declarations"], [r for r in actual if r != ADDITIONS[0]])),
        rejected("changed declaration owner/source", lambda: declaration_delta(inventory["source_declarations"], sorted([dict(r, source="wrong.rs") if r == ADDITIONS[0] else r for r in actual], key=lambda r: r["method"]))),
    ]
    plan, execution = read(run / "parallel-plan.json"), read(run / "execution.json")
    archive_root = HERE / "evidence/canonical-003642"
    shard_archive_path = archive_root / "shard-archive.json"
    shard_archive = read(shard_archive_path)
    require(shard_archive["schema_version"] == 1 and shard_archive["worker_count"] == 78 and
            shard_archive["run"] == "bench/results/2026-10-18-003642" and
            shard_archive["execution_sha256"] == sha(run / "execution.json") and
            shard_archive["plan_sha256"] == sha(run / "parallel-plan.json") and
            shard_archive["source_manifest_sha256"] == sha(run / "source-manifest.json"),
            "worker archive source receipt differs")
    shard_rows = {row["worker_id"]: row for row in shard_archive["files"]}
    require(len(shard_rows) == len(shard_archive["files"]) == 78 and
            set(shard_rows) == {w["id"] for w in execution["workers"]},
            "worker archive matrix differs")
    require(sum(r["raw_bytes"] for r in shard_rows.values()) == shard_archive["raw_bytes"] and
            sum(r["compressed_bytes"] for r in shard_rows.values()) == shard_archive["compressed_bytes"],
            "worker archive byte totals differ")
    historical_reader = shard_archive["historical_reader_source"]
    historical_reader_path = archive_root / historical_reader["archive_path"]
    require(historical_reader_path.stat().st_size == historical_reader["bytes"] and
            sha(historical_reader_path) == historical_reader["sha256"] == historical_reader["original_record"]["sha256"],
            "historical comparison reader source changed")
    archive = read(archive_root / "artifact-archive.json")
    for row in archive["files"]:
        path = archive_root / row["archive_path"]
        require(path.stat().st_size == row["bytes"] and sha(path) == row["sha256"], "archived artifact changed: " + row["archive_path"])
    wasm_records = {Path(r["source_path"]).stem: r for r in archive["files"] if Path(r["source_path"]).suffix == ".wasm"}
    cache, artifacts, cases, samples, records, coverage = {}, {}, {}, [], [], defaultdict(set)
    originals = {}
    input_modes = Counter()
    first = None
    for worker in execution["workers"]:
        path = run / worker["output"]
        require(path.resolve().is_relative_to((run / "workers").resolve()) and not path.is_symlink(), "worker path escapes run")
        raw, input_path, input_hash, mode = read_worker(path, worker, archive_root,
                                                      shard_rows[worker["id"]], args.archived_shards_only)
        input_modes[mode] += 1
        reporter.validate(raw)
        frozen.check_entries(raw)
        checker.validate_results(raw, required, known, inventory, allow_subset=True)
        cache[path] = raw
        originals[input_path] = input_hash
        if first is None:
            first = raw
        for name, value in raw["artifacts"].items():
            saved = wasm_records[name]
            require(value["sha256"] == saved["sha256"] and value["bytes"] == saved["bytes"] and value["target"] == "wasm64", "worker artifact differs from secured bytes")
            if name in artifacts:
                require(all(value[f] == artifacts[name][f] for f in ("sha256", "bytes", "target")), "artifact changes between cohorts")
            else:
                artifacts[name] = dict(value)
        cohort_set = set()
        for sample in raw["samples"]:
            samples.append(sample)
            cohort_set.add(tuple(sample[f] for f in KEY[:3]))
        for case in raw["expected_cases"]:
            key = tuple(case[f] for f in KEY)
            require(key not in cases, "overlapping expected case between workers")
            cases[key] = case
            for method in case["methods"]:
                coverage[method].add(f'{case["kind"]}/{case["operation"]}')
        records.append(dict(source_path=str(path), sha256=worker["sha256"], selected_samples=len(raw["samples"]),
                            original_status=raw["status"], discarded_incomplete_cohorts=[], archive_path=worker["output"],
                            selected_cohorts=[list(k) for k in sorted(cohort_set)]))
    require(first is not None, "no measured workers")
    probe = execution["workers"][0]
    probe_row = shard_rows[probe["id"]]
    packed = (archive_root / probe_row["archive_path"]).read_bytes()
    negatives += [
        rejected("compressed shard corruption", lambda: decode_shard(packed + b"x", probe_row)),
        rejected("decompressed SHA mismatch", lambda: decode_shard(packed, dict(probe_row, raw_sha256="0" * 64))),
        rejected("decompressed length mismatch", lambda: decode_shard(packed, dict(probe_row, raw_bytes=probe_row["raw_bytes"] + 1))),
        rejected("archive/worker identity mismatch", lambda: read_worker(run / probe["output"], probe, archive_root,
                                                                         dict(probe_row, worker_id="unreviewed"), True)),
    ]
    with tempfile.TemporaryDirectory(prefix="absent-original-shard-", dir=HERE) as temporary:
        _, _, _, mode = read_worker(Path(temporary) / "api.json", probe, archive_root, probe_row)
        require(mode == "archive", "missing raw did not select verified archive")
    data = {k: first[k] for k in ("schema_version", "metric", "memory_metric", "fixture", "workload")}
    data.update(plan["configuration"], status="complete", samples=samples,
                expected_cases=[cases[k] for k in sorted(cases)], artifacts=artifacts,
                started_unix_ms=min(x["started_unix_ms"] for x in cache.values()),
                finished_unix_ms=max(x["finished_unix_ms"] for x in cache.values()),
                coverage={"methods": {k: sorted(v) for k, v in coverage.items()}, "classifications": {}},
                provenance=dict(first["provenance"]))
    require(data["provenance"]["source_manifest"] == manifest, "worker source manifest differs")
    require(len(samples) == 8820 and len(cases) == 2940 and len(cache) == 78, "incomplete old matrix")
    new = reporter.validate(data)
    scope = checker.validate_results(data, required, known, inventory, allow_subset=False)
    require(new.keys() == old.keys(), "case catalog differs")
    require(data["expected_cases"] == sorted(old_raw["expected_cases"], key=lambda c: tuple(c[f] for f in KEY)), "reviewed old case definitions differ")
    for field in ("metric", "memory_metric", "fixture", "workload"):
        require(data[field] == old_raw[field], "measurement contract changed: " + field)
    for field in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain"):
        require(data["provenance"][field] == old_raw["provenance"][field], "runtime/compiler control changed: " + field)
    negatives += [
        rejected("missing trial", lambda: reporter.validate(dict(data, samples=samples[:-1]))),
        rejected("unknown catalog label", lambda: checker.validate_results(dict(data, expected_cases=[dict(data["expected_cases"][0], methods=["HashMap::unreviewed"]), *data["expected_cases"][1:]]), required, known, inventory)),
    ]
    # Reuse the frozen execution/dep-info verifier without asserting publication.
    data["provenance"]["orchestration"] = {"host_orchestration_inputs": [{"source_path": str(run / "execution.json")} ]}
    evidence = list(old_evidence) + list(originals) + [shard_archive_path, historical_reader_path] + [run / n for n in ("execution.json", "parallel-plan.json", "source-before-build.json", "source-manifest.json", "source-inputs.tar.gz", "launcher.py", "compiler-input-audit.json")]
    with tempfile.TemporaryDirectory(prefix="frozen-merger-", dir=HERE) as temporary:
        merger = Path(temporary) / "merge-api-shards.py"
        merger.write_bytes(sources["tools/merge-api-shards.py"])
        paths = {"suite_root": run, "directory": run, "merge-api-shards.py": merger,
                 **{n: run / n for n in ("execution.json", "parallel-plan.json", "source-before-build.json", "launcher.py", "compiler-input-audit.json")}}
        frozen.check_execution(data, records, paths, manifest, evidence, lambda p: cache[Path(p)])
    counts, step_counts, memory, step_memory = Counter(), Counter(), Counter(), Counter()
    rows, increases, step_increases, memory_changes = [], [], [], []
    for key, after in sorted(new.items()):
        before = old[key]
        row = dict(zip(KEY, key))
        require(all(len(s["steps"]) == len(after[0]["steps"]) for s in before + after), "message count changed")
        for side in (before, after):
            for field in ("instructions", "loop_instructions", "memory_before", "memory_after", "steps"):
                require(all(s[field] == side[0][field] for s in side), "restored samples do not repeat exactly")
        for metric in ("instructions", "loop_instructions"):
            a, b = (statistics.median(s[metric] for s in group) for group in (before, after))
            change = "higher" if b > a else "lower" if b < a else "equal"
            counts[metric + ":" + change] += 1
            row.update({"old_" + metric: a, "new_" + metric: b, "delta_" + metric: b-a,
                        "percent_" + metric: 100*(b-a)/a})
        rows.append(row)
        if row["delta_instructions"] > 0 or row["delta_loop_instructions"] > 0:
            increases.append(row)
        for when in ("before", "after"):
            for item in memory_comparison(key, before, after, when):
                memory[item["change"]] += 1
                if item["change"] not in ("unchanged", "unavailable"):
                    memory_changes.append(item)
        for index in range(len(after[0]["steps"])):
            step = dict(zip(KEY, key), step=index)
            for metric in ("instructions", "loop_instructions"):
                a, b = before[0]["steps"][index][metric], after[0]["steps"][index][metric]
                change = "higher" if b > a else "lower" if b < a else "equal"
                step_counts[metric + ":" + change] += 1
                step.update({"old_"+metric: a, "new_"+metric: b, "delta_"+metric: b-a,
                             "percent_"+metric: 100*(b-a)/a})
            if step["delta_instructions"] > 0 or step["delta_loop_instructions"] > 0:
                step_increases.append(step)
            for when in ("before", "after"):
                for item in memory_comparison(key, [s["steps"][index] for s in before], [s["steps"][index] for s in after], when):
                    step_memory[item["change"]] += 1
                    if item["change"] not in ("unchanged", "unavailable"):
                        memory_changes.append(dict(item, step=index))
    for path, want in originals.items():
        require(sha(path) == want, "worker changed during review")
    output.mkdir(parents=True)
    tables = {}
    for name, values in (("instructions.csv", rows), ("increases.csv", increases), ("step-increases.csv", step_increases), ("memory-changes.csv", memory_changes)):
        encoded = csv_bytes(values, list(values[0])) if values else b"no_changed_rows\n"
        (output / name).write_bytes(encoded)
        tables[name] = {"rows": len(values), "sha256": hashlib.sha256(encoded).hexdigest()}
    summary = dict(status="complete research-only old-catalog comparison", canonical_publication=False,
                   canonical_failure="scoped API source changed: api-coverage.json omits the two new declarations",
                   scope="All old2940cases/8820samples/78cohorts; not complete current API coverage",
                   baseline_commit="1eadee26811bbee62521ae24abee52154adda695", candidate_scope="provisional003642 SDK, not final lean Hash source",
                   unmeasured_new_methods=ADDITIONS, old_catalog_validation=scope,
                   cases=len(new), samples=len(samples), counts=dict(counts), step_counts=dict(step_counts),
                   memory=dict(memory), step_memory=dict(step_memory), all_three_restores_exact=True,
                   negative_controls_rejected=negatives, runtime_controls={k: first["provenance"][k] for k in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain")},
                   tables=tables, baseline=record(baseline), source_manifest=record(run / "source-manifest.json"),
                   artifact_archive=record(archive_root / "artifact-archive.json"), script=record(Path(__file__)),
                   worker_shard_archive=record(shard_archive_path), worker_input_modes=dict(input_modes),
                   worker_archive_scope="Exact decompressed SHA/length equals original execution receipt; no journal rewrite or canonical republication",
                   frozen_readers=[record(reporting / "suite_adapter.py"), record(reporting / "matched.py"), record(adapter.VALIDATOR)],
                   checked_inputs=[record(p) for p in sorted(set(evidence))],
                   memory_scope="Committed before/after messages only; no allocation traffic, intra-call peak, or dirty-region metric")
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({k: summary[k] for k in ("status", "cases", "samples", "counts", "step_counts", "memory", "step_memory")}))


if __name__ == "__main__":
    main()
