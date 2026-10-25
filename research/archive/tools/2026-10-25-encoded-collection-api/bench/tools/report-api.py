#!/usr/bin/env python3
"""Validate and publish a complete cdk-rsx collection API measurement matrix.

The input comes from the PocketIC API runner. No missing measurement, absent
counter or unmeasured allocation traffic is replaced with zero.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import csv
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import statistics
import sys
from typing import Any

from json_io import load_json

REPO = Path(__file__).resolve().parents[2]
JSON_IO = Path(__file__).with_name("json_io.py")
KEY_FIELDS = ("kind", "placement", "size", "operation")
CAPACITY_KEYS = ("wasm_capacity_bytes", "stable_capacity_bytes", "total_capacity_bytes")
KINDS = frozenset(("map", "set", "deque", "history-ring", "append-log", "node-store", "rtree", "cell", "blob", "radix-map", "hash-map", "hash-set", "bloom-filter"))
PLACEMENTS = frozenset(("retained", "stable"))
SHA256 = re.compile(r"[0-9a-f]{64}")


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def integer(value: Any, label: str, minimum: int = 0) -> int:
    require(type(value) is int and value >= minimum, f"{label}: expected integer >= {minimum}")
    return value


def strings(value: Any, label: str, *, nonempty: bool = True) -> list[str]:
    require(isinstance(value, list), f"{label}: expected list")
    require(all(isinstance(x, str) and x for x in value), f"{label}: expected nonempty strings")
    require(len(value) == len(set(value)), f"{label}: duplicate value")
    require(bool(value) or not nonempty, f"{label}: empty list")
    return value


def key(row: dict[str, Any]) -> tuple[Any, ...]:
    return tuple(row[field] for field in KEY_FIELDS)


def flatten_memory(memory: Any, label: str) -> dict[tuple[str, str], int]:
    require(isinstance(memory, dict), f"{label}: missing memory snapshot")
    result = {("ic_capacity", metric): integer(memory.get(metric), f"{label}.{metric}") for metric in CAPACITY_KEYS}
    require(memory["total_capacity_bytes"] == memory["wasm_capacity_bytes"] + memory["stable_capacity_bytes"], f"{label}: inconsistent IC total capacity")
    state = memory.get("state")
    require(isinstance(state, dict), f"{label}: missing state")
    require("entries" in state, f"{label}: missing state.entries")
    if state["entries"] is not None:
        result["state", "entries"] = integer(state["entries"], f"{label}.state.entries")
    counters = state.get("counters")
    require(isinstance(counters, list), f"{label}: missing named counters")
    seen = set()
    for counter in counters:
        require(isinstance(counter, (list, tuple)) and len(counter) == 2, f"{label}: malformed counter")
        name, value = counter
        require(isinstance(name, str) and name and name not in seen, f"{label}: duplicate/invalid counter name")
        seen.add(name)
        result["store_counter", name] = integer(value, f"{label}.{name}")
    return result


def digest(value: Any, label: str) -> str:
    require(isinstance(value, str) and SHA256.fullmatch(value) is not None, f"{label}: missing/invalid SHA-256")
    return value


def full_default_matrix(data: dict[str, Any]) -> bool:
    return (set(data["kinds"]) == KINDS and set(data["placements"]) == PLACEMENTS
        and set(data["sizes"]) == {100, 10000, 100000} and data["trials"] == 3)


def check_coverage(data: dict[str, Any], input_sha256: str) -> dict[str, Any]:
    """Qualify against the reviewed source/catalog, never the run's own case list."""
    bench = REPO / "bench"
    checker_path = bench / "tools/check-api-coverage.py"
    inventory_path = bench / "api-coverage.json"
    manifest = data["provenance"]["source_manifest"]
    checked_inputs = {}

    def verified_input(path: Path) -> bytes:
        content = path.read_bytes()
        relative = Path(os.path.relpath(path, bench)).as_posix()
        sha256 = hashlib.sha256(content).hexdigest()
        require(manifest.get(relative) == sha256, f"coverage source differs from measured input: {relative}")
        checked_inputs[relative] = sha256
        return content

    checker_bytes = verified_input(checker_path)
    inventory_bytes = verified_input(inventory_path)
    json_io_bytes = verified_input(JSON_IO)
    inventory = json.loads(inventory_bytes)
    # The source scanner validates the live public declarations. Bind every file
    # it scans to this run as well, so later source edits cannot qualify old data.
    binding = REPO / "ver1/crates/cdk-rsx-collections/src/binding"
    for path in [binding.with_suffix(".rs"), *sorted(binding.rglob("*.rs"))]:
        verified_input(path)
    spec = importlib.util.spec_from_file_location("rsx_api_coverage", checker_path)
    require(spec is not None and spec.loader is not None, "cannot load API coverage checker")
    checker = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checker)
    required, known = checker.validate_inventory(inventory)
    summary = checker.validate_results(data, required, known, inventory, allow_subset=not full_default_matrix(data))
    require(summary.get("status") == "pass", "API coverage checker did not pass")
    for relative, expected_hash in checked_inputs.items():
        require(hashlib.sha256((bench / relative).read_bytes()).hexdigest() == expected_hash, f"coverage input changed during validation: {relative}")
    return {"inventory": inventory, "inventory_bytes": inventory_bytes, "checker_bytes": checker_bytes, "json_io_bytes": json_io_bytes,
        "summary": dict(summary, input_sha256=input_sha256, inventory_sha256=hashlib.sha256(inventory_bytes).hexdigest(),
            checker_sha256=hashlib.sha256(checker_bytes).hexdigest(), json_io_sha256=hashlib.sha256(json_io_bytes).hexdigest(), checked_source_inputs=checked_inputs)}


def validate(data: dict[str, Any]) -> dict[tuple[Any, ...], list[dict[str, Any]]]:
    require(data.get("schema_version") == 1, "unsupported schema_version")
    require(data.get("status") == "complete", "refusing incomplete run")
    trials = integer(data.get("trials"), "trials", 1)
    sizes = data.get("sizes")
    require(isinstance(sizes, list) and bool(sizes), "missing sizes")
    for size in sizes:
        integer(size, "size", 1)
    require(len(set(sizes)) == len(sizes), "duplicate size")
    kinds = strings(data.get("kinds"), "kinds")
    require(set(kinds) <= KINDS, "unknown collection kind")
    placements = strings(data.get("placements"), "placements")
    require(set(placements) <= PLACEMENTS, "unknown placement")
    start = integer(data.get("started_unix_ms"), "started_unix_ms")
    finish = integer(data.get("finished_unix_ms"), "finished_unix_ms")
    require(finish >= start, "finish precedes start")
    expected = data.get("expected_cases")
    require(isinstance(expected, list) and bool(expected), "missing expected_cases")
    cases = {}
    method_labels: dict[str, set[str]] = defaultdict(set)
    for case in expected:
        require(isinstance(case, dict), "malformed expected case")
        case_key = key(case)
        require(case_key not in cases, f"duplicate expected case: {case_key}")
        require(case["kind"] in kinds and case["placement"] in placements and case["size"] in sizes, f"case outside configured matrix: {case_key}")
        require(isinstance(case["operation"], str) and bool(case["operation"]), "invalid operation")
        integer(case.get("operations"), f"{case_key}.operations", 1)
        require(isinstance(case.get("unit"), str) and bool(case["unit"]), f"{case_key}: missing unit")
        methods = strings(case.get("methods"), f"{case_key}.methods", nonempty=False)
        cases[case_key] = case
        labels = {case["operation"], f'{case["kind"]}/{case["operation"]}'}
        if "label" in case:
            require(isinstance(case["label"], str) and bool(case["label"]), f"{case_key}: invalid label")
            labels.add(case["label"])
        for method in methods:
            method_labels[method].update(labels)
    for kind in kinds:
        operation_sets = []
        for placement in placements:
            for size in sizes:
                operations = {c["operation"] for c in cases.values() if c["kind"] == kind and c["placement"] == placement and c["size"] == size}
                require(bool(operations), f"missing configured matrix cell: {kind}/{placement}/{size}")
                operation_sets.append(operations)
        require(all(operations == operation_sets[0] for operations in operation_sets), f"{kind}: operations differ across sizes/placements")
    samples = data.get("samples")
    require(isinstance(samples, list) and bool(samples), "missing samples")
    groups: dict[tuple[Any, ...], list[dict[str, Any]]] = defaultdict(list)
    seen_trials = set()
    for sample in samples:
        require(isinstance(sample, dict), "malformed sample")
        sample_key = key(sample)
        require(sample_key in cases, f"unexpected measured case: {sample_key}")
        expected_case = cases[sample_key]
        trial = integer(sample.get("trial"), f"{sample_key}.trial", 1)
        require(trial <= trials, f"{sample_key}: trial exceeds configured count")
        require((sample_key, trial) not in seen_trials, f"{sample_key}: duplicate trial {trial}")
        seen_trials.add((sample_key, trial))
        require(sample.get("verified") is True, f"{sample_key}: unverified sample")
        for field in ("operations", "unit", "methods"):
            require(sample.get(field) == expected_case[field], f"{sample_key}: expected {field} differs")
        body = integer(sample.get("instructions"), f"{sample_key}.instructions", 1)
        inner = integer(sample.get("loop_instructions"), f"{sample_key}.loop_instructions", 1)
        require(inner <= body, f"{sample_key}: inner instructions exceed body")
        messages = integer(sample.get("messages"), f"{sample_key}.messages", 1)
        whole = sample.get("whole")
        require(isinstance(whole, dict), f"{sample_key}: missing whole-endpoint observation")
        a, b = whole.get("before"), whole.get("after")
        require(isinstance(a, list) and isinstance(b, list) and len(a) == len(b) == 6, f"{sample_key}: observer shape")
        for value in a + b:
            integer(value, "observer counter")
        require(b[1] - a[1] == whole.get("calls") == messages, f"{sample_key}: observer call count")
        require(b[0] - a[0] == whole.get("instructions") and whole["instructions"] >= body, f"{sample_key}: observer instruction sum")
        require(b[4] - a[4] == 1 and b[3] - a[3] == b[5] == whole.get("noop_instructions") > 0, f"{sample_key}: observer noop")
        require(b[2] > 0 and (messages != 1 or b[2] == whole["instructions"]), f"{sample_key}: observer last")
        require(isinstance(sample.get("observed_cycle_debit"), str) and int(sample["observed_cycle_debit"]) > 0, f"{sample_key}: missing cycle debit")
        if sample["size"] == 100 and sample["trial"] == 1:
            require(sample.get("original_observed_identity") is True, f"{sample_key}: missing original endpoint smoke")
        require(type(sample.get("diagnostic_replay")) is bool, f"{sample_key}: missing replay classification")
        flatten_memory(sample.get("memory_before"), f"{sample_key}.memory_before")
        flatten_memory(sample.get("memory_after"), f"{sample_key}.memory_after")
        steps = sample.get("steps")
        require(isinstance(steps, list) and len(steps) == messages, f"{sample_key}: wrong step/message count")
        for index, step in enumerate(steps):
            label = f"{sample_key}.steps[{index}]"
            require(isinstance(step, dict) and step.get("verified") is True, f"{label}: unverified step")
            require("output" in step and step["output"] is not None, f"{label}: missing verified output")
            step_body = integer(step.get("instructions"), f"{label}.instructions", 1)
            step_inner = integer(step.get("loop_instructions"), f"{label}.loop_instructions", 1)
            require(step_inner <= step_body, f"{label}: inner instructions exceed body")
            flatten_memory(step.get("memory_before"), f"{label}.memory_before")
            flatten_memory(step.get("memory_after"), f"{label}.memory_after")
            if index:
                require(steps[index - 1]["memory_after"] == step["memory_before"], f"{label}: memory discontinuity between consecutive steps")
        require(sum(s["instructions"] for s in steps) == body, f"{sample_key}: body does not sum steps")
        require(sum(s["loop_instructions"] for s in steps) == inner, f"{sample_key}: inner does not sum steps")
        require(steps[0]["memory_before"] == sample["memory_before"], f"{sample_key}: first memory boundary differs")
        require(steps[-1]["memory_after"] == sample["memory_after"], f"{sample_key}: final memory boundary differs")
        groups[sample_key].append(sample)
    require(set(groups) == set(cases), f"incomplete case matrix: missing {sorted(set(cases) - set(groups))}")
    for case_key, rows in groups.items():
        require(sorted(row["trial"] for row in rows) == list(range(1, trials + 1)), f"{case_key}: incomplete trial matrix")
    coverage = data.get("coverage")
    require(isinstance(coverage, dict) and isinstance(coverage.get("methods"), dict), "missing coverage.methods")
    require(isinstance(coverage.get("classifications"), dict), "missing coverage.classifications")
    require(set(coverage["methods"]) == set(method_labels), "method coverage differs from measured cases")
    for method, labels in coverage["methods"].items():
        strings(labels, f"coverage.{method}")
        require(set(labels) <= method_labels[method], f"{method}: coverage names an unmeasured case")
    provenance = data.get("provenance")
    require(isinstance(provenance, dict), "missing provenance")
    manifest = provenance.get("source_manifest")
    require(isinstance(manifest, dict) and bool(manifest), "missing source manifest")
    for path, sha in manifest.items():
        require(isinstance(path, str) and bool(path), "invalid source path")
        digest(sha, f"source_manifest.{path}")
    for name in ("runner_sha256", "pocketic_sha256"):
        digest(provenance.get(name), f"provenance.{name}")
    for name in ("toolchain", "pocketic_version"):
        require(isinstance(provenance.get(name), str) and bool(provenance[name]), f"missing provenance.{name}")
    artifacts = data.get("artifacts")
    require(isinstance(artifacts, dict) and bool(artifacts), "missing artifacts")
    required_artifacts = {f"{kind}-{placement}" for kind in kinds for placement in placements}
    require(set(artifacts) == required_artifacts, "artifact matrix differs from configured kinds/placements")
    for name, artifact in artifacts.items():
        require(isinstance(artifact, dict), f"{name}: malformed artifact")
        digest(artifact.get("sha256"), f"artifacts.{name}")
        require(isinstance(artifact.get("path"), str) and bool(artifact["path"]), f"{name}: missing artifact path")
        integer(artifact.get("bytes"), f"{name}.bytes", 1)
        require(artifact.get("target") == "wasm64", f"{name}: invalid Wasm target")
        observer = artifact.get("observer", {})
        require(observer.get("memory64") is True, f"{name}: target/actual memory mismatch")
        require(observer.get("input_sha256") == digest(artifact.get("original_sha256"), f"{name}: original hash"), f"{name}: observer input mismatch")
        require(observer.get("output_sha256") == artifact["sha256"], f"{name}: observer output mismatch")
        require(observer.get("original_function_bodies_unchanged") is True and observer.get("import_data_memory_table_custom_sections_unchanged") is True, f"{name}: observer preservation proof missing")
        population_export = "canister_update fill" if name.startswith("map-") else "canister_update measure"
        require(observer.get("redirected_exports") == ["canister_update api_measure", population_export, "canister_update benchmark_warmup"], f"{name}: wrong observed methods")
    bloom_false_positive_rows(data)
    return groups


def bloom_false_positive_rows(data: dict[str, Any]) -> list[dict[str, Any]]:
    """Count observed positives in the reviewed absent-key membership workload."""
    rows = []
    for sample in data["samples"]:
        if sample["kind"] != "bloom-filter" or sample["operation"] != "contains_miss_batch4096":
            continue
        values = []
        for step in sample["steps"]:
            output = step["output"]
            observed = output.get("values")
            require(isinstance(observed, list) and all(type(value) is int and value in (0, 1) for value in observed), "Bloom absent-key outputs must be 0/1 observations")
            if "request" in step:
                keys = step["request"].get("keys")
                require(isinstance(keys, list) and len(keys) == len(observed), "Bloom absent-key request/observation count mismatch")
            values.extend(observed)
        require(len(values) == 4096 and sample["operations"] == len(values), "Bloom absent-key workload requires 4096 observations")
        rows.append({"placement": sample["placement"], "capacity": sample["size"], "trial": sample["trial"],
            "probes": len(values), "false_positives": sum(values), "rate": sum(values) / len(values)})
    return sorted(rows, key=lambda row: (row["placement"], row["capacity"], row["trial"]))


def memory_rows(sample: dict[str, Any]) -> list[dict[str, Any]]:
    before = flatten_memory(sample["memory_before"], "memory_before")
    after = flatten_memory(sample["memory_after"], "memory_after")
    snapshots = [before, after]
    for step in sample["steps"]:
        snapshots.extend(flatten_memory(step[field], field) for field in ("memory_before", "memory_after"))
    metrics = set().union(*(snapshot.keys() for snapshot in snapshots))
    base = {field: sample[field] for field in (*KEY_FIELDS, "trial")}
    rows = []
    for category, metric in sorted(metrics):
        metric_key = category, metric
        first, last = before.get(metric_key), after.get(metric_key)
        observed = [snapshot[metric_key] for snapshot in snapshots if metric_key in snapshot]
        rows.append(dict(base, category=category, metric=metric, before=first, after=last,
            net=None if first is None or last is None else last - first,
            max_observed_committed_snapshot=max(observed)))
    return rows


def median_available(values: list[int | float | None]) -> int | float | None:
    return statistics.median(values) if all(value is not None for value in values) else None


def summaries(groups: dict[tuple[Any, ...], list[dict[str, Any]]]) -> tuple[list[dict[str, Any]], list[dict[str, Any]], list[dict[str, Any]]]:
    instructions = []
    memory_samples = []
    memory_summary = []
    for case_key, samples in sorted(groups.items()):
        sample = samples[0]
        base = dict(zip(KEY_FIELDS, case_key))
        body = statistics.median(s["instructions"] for s in samples)
        inner = statistics.median(s["loop_instructions"] for s in samples)
        whole = statistics.mean(s["whole"]["instructions"] for s in samples)
        cycles = statistics.mean(int(s["observed_cycle_debit"]) for s in samples)
        instructions.append(dict(base, methods=";".join(sample["methods"]), operations=sample["operations"], unit=sample["unit"], trials=len(samples),
            whole_instructions=whole, whole_instructions_per_message=whole / sample["messages"], whole_instructions_per_unit=whole / sample["operations"], observed_cycle_debit=cycles,
            body_instructions=body, loop_instructions=inner, body_instructions_per_unit=body / sample["operations"],
            loop_instructions_per_unit=inner / sample["operations"], messages=statistics.median(s["messages"] for s in samples),
            body_min=min(s["instructions"] for s in samples), body_max=max(s["instructions"] for s in samples),
            loop_min=min(s["loop_instructions"] for s in samples), loop_max=max(s["loop_instructions"] for s in samples)))
        by_metric = defaultdict(dict)
        for item in samples:
            for row in memory_rows(item):
                memory_samples.append(row)
                by_metric[row["category"], row["metric"]][item["trial"]] = row
        for (category, metric), values in sorted(by_metric.items()):
            summary = dict(base, category=category, metric=metric, trials=len(samples))
            for field in ("before", "after", "net", "max_observed_committed_snapshot"):
                summary[field] = median_available([values.get(s["trial"], {}).get(field) for s in samples])
            summary["available_trials"] = len(values)
            memory_summary.append(summary)
    return instructions, memory_samples, memory_summary


def write_csv(path: Path, rows: list[dict[str, Any]]) -> None:
    require(bool(rows), f"no rows for {path.name}")
    with path.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows({key: "unavailable" if value is None else value for key, value in row.items()} for row in rows)


def fmt(value: int | float | None) -> str:
    if value is None:
        return "unavailable"
    return f"{value:,.0f}" if int(value) == value else f"{value:,.2f}"


def escape(value: Any) -> str:
    return str(value).replace("|", "\\|").replace("\n", " ")


def relative_link(path: Path, report: Path) -> str:
    return Path(os.path.relpath(path, report.parent)).as_posix()


def render(data: dict[str, Any], instructions: list[dict[str, Any]], memory_summary: list[dict[str, Any]], directory: Path, report: Path, source_hash: str, generator_hash: str, coverage: dict[str, Any], raw_name: str) -> str:
    stamp = datetime.fromtimestamp(data["finished_unix_ms"] / 1000, timezone.utc).strftime("%Y-%m-%d %H:%M:%S")
    link = lambda name: f"[{name}]({relative_link(directory / name, report)})"
    scope = "Full default matrix" if full_default_matrix(data) else "Focused configuration (complete for the selected cases)"
    lines = [f"# cdk-rsx collection API benchmark — {stamp} UTC", "",
        f"{scope}: {len(instructions):,} cases, {len(data['samples']):,} verified samples, "
        f"{sum(s['messages'] for s in data['samples']):,} measured canister messages; {data['trials']} trial(s) per case. "
        f"Sizes: {', '.join(fmt(n) for n in data['sizes'])}. Placements: {', '.join(data['placements'])}.",
        f"Actual artifact targets: {', '.join(sorted({a['target'] for a in data['artifacts'].values()}))}.", "",
        f"Raw verified outputs and per-message snapshots: {link(raw_name)}. "
        f"All instruction summaries: {link('summary.csv')}; per-trial totals: {link('samples.csv')}; "
        f"per-message component counters: {link('steps.csv')}; all memory summaries: {link('memory-summary.csv')}; "
        f"all per-trial memory measurements: {link('memory.csv')}.", "",
        "## Measurement boundaries", "",
        str(data.get("metric", "Instructions are performance_counter(0) deltas. Body includes scoped access and finalization; inner isolates the collection operation. Both exclude request decode/reply and are not total billed IC work or latency.")), "",
        "Whole-endpoint and cycle columns report arithmetic means of case totals across trials; body/inner profiles retain their medians. "
        "Per-unit normalization uses the declared number of operations, not the message count. "
        "Operations that stream or clear in several bounded messages sum those measured messages. "
        "Setup, verification and the separately reported no-op are outside the timed sequence. Multi-message API cases run without diagnostic calls; their per-step memory comes from a separate replay with matching outputs and final memory. "
        "Replay body/inner differences remain in raw steps and are not silently substituted into measured totals. Multi-message population uses the same separate replay; all measured population chunks are uninterrupted. `populate` measures construction of the initial population; "
        "it does not imply separate timing of every constructor. The raw run records its setup and output checks. "
        "Cell and Blob sizes denote bytes; Bloom filter sizes denote configured capacity; other collection sizes denote entries unless the case unit says otherwise. Bloom filters have no exact cardinality: `state.entries` is null, never a capacity or insertion count disguised as cardinality.", "",
        "Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add "
        "allocated, reserved and pooled bytes. Net means after minus before, including negative changes. "
        "The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. "
        "Allocation traffic, temporary peak heap and dirty pages are **unavailable** unless explicitly "
        "recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; "
        "repeated deterministic trials do not cover other payload types or key distributions.", "",
        "This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; "
        "such comparisons require matched workloads and recorded reference runs.", ""]
    if data.get("fixture"):
        lines += [str(data["fixture"]), ""]
    workload = data.get("workload", {})
    for label, field in (("New collection trace", "new_collection_trace"),
                         ("Radix auxiliary corpus", "radix_auxiliary_trace"),
                         ("Hash partition probe", "hash_split_probe")):
        if field in workload:
            lines += [f"**{label}:** {workload[field]}", ""]
    lines += ["## Instructions", "",
        "Whole columns include the generated wrapper, response and cleanup plus the small observer overhead; scheduler-only round accounting is excluded. Cycles are separate observed interval debits, never converted to instructions or reduced by a no-op subtraction. "
        "Body/inner columns are profiling totals; `/unit` uses the declared normalization. "
        "Min/max over trials are retained in CSV.", "",
        "| Collection | Placement | Size | Case | Count / unit | Messages | Whole mean | Whole/unit | Cycle debit mean | Body median | Inner median | Body/unit | Inner/unit |",
        "|---|---|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|"]
    for row in instructions:
        values = (row["kind"], row["placement"], fmt(row["size"]), row["operation"], f"{fmt(row['operations'])} / {row['unit']}",
            fmt(row["messages"]), fmt(row["whole_instructions"]), fmt(row["whole_instructions_per_unit"]), fmt(row["observed_cycle_debit"]), fmt(row["body_instructions"]), fmt(row["loop_instructions"]), fmt(row["body_instructions_per_unit"]), fmt(row["loop_instructions_per_unit"]))
        lines.append("| " + " | ".join(escape(v) for v in values) + " |")
    bloom_rows = bloom_false_positive_rows(data)
    if bloom_rows:
        lines += ["", "## Bloom filter observations", "",
            "The fixture uses 12 bits per configured item and seed 0. Each row queries 4,096 deterministic keys absent from the inserted set. "
            "An independent hash/bit model verifies the membership outputs and reported filter information. "
            f"Raw 0/1 observations remain in `steps.csv` and `{raw_name}`. This is an observed rate for this fixture, not a false-positive guarantee "
            "for other distributions or an exact set size. Repeated deterministic trials are not independent random samples.", "",
            "| Placement | Configured capacity | Trial | Absent probes | False positives | Observed rate |",
            "|---|---:|---:|---:|---:|---:|"]
        for row in bloom_rows:
            lines.append(f"| {escape(row['placement'])} | {fmt(row['capacity'])} | {row['trial']} | {fmt(row['probes'])} | {fmt(row['false_positives'])} | {100 * row['rate']:.4f}% |")
    lines += ["", "## Committed memory", "",
        "Median before → after (net change) for each case. Full counters, all IC capacities and the median of each "
        "trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.", "",
        "| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |",
        "|---|---|---:|---|---:|---:|---:|"]
    memory_lookup = {(*key(row), row["category"], row["metric"]): row for row in memory_summary}
    for row in instructions:
        cells = []
        for category, metric in (("ic_capacity", "wasm_capacity_bytes"), ("ic_capacity", "stable_capacity_bytes"), ("store_counter", "allocated_block_bytes")):
            measured = memory_lookup.get((*key(row), category, metric))
            if measured is None:
                cells.append("unavailable")
            else:
                cells.append(f"{fmt(measured['before'])} → {fmt(measured['after'])} ({fmt(measured['net'])})")
        lines.append("| " + " | ".join(escape(v) for v in (row["kind"], row["placement"], fmt(row["size"]), row["operation"], *cells)) + " |")
    lines += ["", "## API coverage", "", "Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; "
        "it is not an isolated timing for each method in that row. "
        f"The mandatory source/catalog check passed with scope **{escape(coverage['summary']['scope'])}**: {link('coverage.json')}. "
        f"The exact authoritative method classifications, case catalog and exclusions are archived in {link('api-coverage.json')}; "
        f"the checker is {link('check-api-coverage.py')}. These inputs are hash-bound to the raw run's source manifest.",
        "", "| Method | Timed case(s) |", "|---|---|"]
    for method, labels in sorted(data["coverage"]["methods"].items()):
        lines.append(f"| `{escape(method)}` | {escape(', '.join(labels))} |")
    inventory = coverage["inventory"]
    lines += ["", "Authoritative exclusions from this scoped timing matrix follow. These are not claimed as separately timed functions.",
        "", "| Excluded surface | Classification | Explanation |", "|---|---|---|"]
    for exclusion in inventory["outside_scoped_timing"]:
        lines.append("| " + " | ".join(escape(value) for value in (", ".join(exclusion["methods"]), exclusion["category"], exclusion["reason"])) + " |")
    for method in inventory["methods"]:
        if method["category"] == "capability_projection":
            lines.append(f"| {escape(method['method'])} | capability_projection | {escape(method['reason'])} |")
    provenance = data["provenance"]
    lines += ["", "## Provenance and reproduction", "",
        f"- Recorded command: `{data.get('command', 'bash bench/run.sh')}`. Its original benchmark implementation was retired; this renderer does not qualify current source.",
        f"- Runner: `{provenance['runner_sha256']}`.",
        f"- PocketIC: `{escape(provenance['pocketic_version'])}`; SHA-256 `{provenance['pocketic_sha256']}`.",
        f"- Toolchain: `{escape(provenance['toolchain'].strip())}`.",
        f"- Archived raw-file SHA-256: `{source_hash}` (the stored {'gzip' if raw_name.endswith('.gz') else 'JSON'} bytes); generator SHA-256: `{generator_hash}`.",
        f"- Exact source/tool manifest, build provenance and artifacts: {link('provenance.json')}; generator: {link('report-api.py')}; JSON/gzip reader: {link('json_io.py')}. "
        "The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.", "",
        "| Wasm artifact | Target | Bytes | SHA-256 |", "|---|---|---:|---|"]
    for name, artifact in sorted(data["artifacts"].items()):
        artifact_path = Path(artifact["path"])
        target = artifact_path if artifact_path.is_absolute() else directory / artifact_path
        lines.append(f"| [{escape(name)}]({relative_link(target, report)}) | {artifact['target']} | {fmt(artifact['bytes'])} | `{artifact['sha256']}` |")
    return "\n".join(lines) + "\n"


def publish(source: Path, output_dir: Path | None = None, report: Path | None = None, *, check_only: bool = False) -> list[Path]:
    source = source.resolve()
    raw = source.read_bytes()
    data = load_json(source)
    require(source.read_bytes() == raw, "input changed while decoding")
    raw_name = "api.json.gz" if source.suffix == ".gz" else "api.json"
    groups = validate(data)
    source_hash = hashlib.sha256(raw).hexdigest()
    coverage = check_coverage(data, source_hash)
    stamp = datetime.fromtimestamp(data["finished_unix_ms"] / 1000, timezone.utc).strftime("%Y-%m-%d-%H%M%S")
    directory = (output_dir or REPO / "research/archive/benchmarks/results" / stamp).resolve()
    report = (report or REPO / "research/archive/benchmarks/reports" / f"bench-{stamp}.md").resolve()
    # Artifact paths are input-directory-relative. Check exactly the deployed bytes
    # before publishing; do not infer correctness from a plausible source tree.
    artifacts = {}
    for name, artifact in data["artifacts"].items():
        path = Path(artifact["path"])
        path = path if path.is_absolute() else source.parent / path
        content = path.read_bytes()
        require(len(content) == artifact["bytes"], f"{name}: artifact byte length changed")
        require(hashlib.sha256(content).hexdigest() == artifact["sha256"], f"{name}: artifact hash changed")
        original_path = Path(artifact["original_path"])
        original_path = original_path if original_path.is_absolute() else source.parent / original_path
        require(hashlib.sha256(original_path.read_bytes()).hexdigest() == artifact["original_sha256"], f"{name}: original artifact hash changed")
        artifacts[name] = path.resolve()
    if check_only:
        return []
    require(not report.exists(), f"refusing to overwrite report: {report}")
    generated_names = ("api.json", "api.json.gz", "json_io.py", "summary.csv", "samples.csv", "steps.csv", "memory.csv", "memory-summary.csv", "provenance.json", "report-api.py", "api-coverage.json", "check-api-coverage.py", "coverage.json", "REPORT.md")
    for name in generated_names:
        destination = directory / name
        require(not destination.exists() or (name == raw_name and destination == source), f"refusing to overwrite evidence: {destination}")
    directory.mkdir(parents=True, exist_ok=True)
    report.parent.mkdir(parents=True, exist_ok=True)
    if directory / raw_name != source:
        (directory / raw_name).write_bytes(raw)
    # Preserve source-relative artifact references when the caller chooses a
    # separate archive directory. The report links to the actual verified files.
    rendered_data = dict(data, artifacts={name: dict(data["artifacts"][name], path=str(path)) for name, path in artifacts.items()})
    instructions, memory_samples, memory_summary = summaries(groups)
    write_csv(directory / "summary.csv", instructions)
    write_csv(directory / "memory.csv", memory_samples)
    write_csv(directory / "memory-summary.csv", memory_summary)
    sample_rows, step_rows = [], []
    for sample in sorted(data["samples"], key=lambda row: (*key(row), row["trial"])):
        base = {field: sample[field] for field in (*KEY_FIELDS, "trial")}
        sample_rows.append(dict(base, methods=";".join(sample["methods"]), operations=sample["operations"], unit=sample["unit"],
            whole_instructions=sample["whole"]["instructions"],
            whole_instructions_per_message=sample["whole"]["instructions"] / sample["messages"],
            whole_instructions_per_unit=sample["whole"]["instructions"] / sample["operations"],
            noop_instructions=sample["whole"]["noop_instructions"], observed_cycle_debit=sample["observed_cycle_debit"],
            diagnostic_replay=sample["diagnostic_replay"], original_observed_identity=sample["original_observed_identity"],
            body_instructions=sample["instructions"], loop_instructions=sample["loop_instructions"], messages=sample["messages"], verified=True))
        for index, step in enumerate(sample["steps"], 1):
            step_rows.append(dict(base, message=index, instructions=step["instructions"], loop_instructions=step["loop_instructions"], verified=True,
                output=json.dumps(step["output"], sort_keys=True, separators=(",", ":"))))
    write_csv(directory / "samples.csv", sample_rows)
    write_csv(directory / "steps.csv", step_rows)
    generator = Path(__file__).read_bytes()
    generator_hash = hashlib.sha256(generator).hexdigest()
    (directory / "report-api.py").write_bytes(generator)
    (directory / "api-coverage.json").write_bytes(coverage["inventory_bytes"])
    (directory / "check-api-coverage.py").write_bytes(coverage["checker_bytes"])
    (directory / "json_io.py").write_bytes(coverage["json_io_bytes"])
    (directory / "coverage.json").write_text(json.dumps(coverage["summary"], indent=2) + "\n")
    (directory / "provenance.json").write_text(json.dumps({"input_sha256": source_hash, "input_file": raw_name,
        "input_encoding": "gzip" if raw_name.endswith(".gz") else "json",
        "generator_sha256": generator_hash, "json_io_sha256": hashlib.sha256(coverage["json_io_bytes"]).hexdigest(),
        "full_default_matrix": full_default_matrix(data),
        "coverage": coverage["summary"], "provenance": data["provenance"], "artifacts": rendered_data["artifacts"]}, indent=2) + "\n")
    for target in (directory / "REPORT.md", report):
        target.write_text(render(rendered_data, instructions, memory_summary, directory, target, source_hash, generator_hash, coverage, raw_name))
    return [report, directory / "REPORT.md", directory / "summary.csv", directory / "memory-summary.csv"]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--check-only", action="store_true")
    args = parser.parse_args()
    try:
        paths = publish(args.input, args.output_dir, args.report, check_only=args.check_only)
    except (ValueError, KeyError, TypeError, OSError, EOFError, json.JSONDecodeError) as error:
        print(f"API report rejected: {error}", file=sys.stderr)
        return 1
    if args.check_only:
        print("API benchmark matrix and artifact hashes verified; no output written.")
    else:
        print("Wrote " + ", ".join(str(path) for path in paths))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
