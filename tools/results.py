#!/usr/bin/env python3
"""Shared task results, benchmark comparisons and exact-source artifact history."""
from __future__ import annotations

import argparse
from collections import Counter
from decimal import Decimal
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess

SCHEMA = "newstack-results-v1"
HEX40 = re.compile(r"[0-9a-f]{40}")
HEX64 = re.compile(r"[0-9a-f]{64}")
IDENTIFIER = re.compile(r"[A-Za-z0-9_.:/+-]{1,320}")
NUMBER = re.compile(r"[0-9]{1,30}(?:\.[0-9]{1,12})?")
STATUSES = {"pending", "running", "passed", "failed", "blocked", "timeout", "cancelled", "warning", "new-baseline"}
SUCCESS = {"passed", "warning", "new-baseline"}
METRICS = {"instructions", "heapPageInstructions", "heapCapacityBytes", "stableCapacityBytes",
           "simulatedMillis", "workflowLatencyP95Millis", "physicalCalls", "outputBytes"}
CONTEXT_FIELDS = {"compiler", "target", "features", "profile", "flags", "runtime", "workload"}
UNITS = {name: "bytes" if name.endswith("Bytes") else "milliseconds" if name.endswith("Millis") else
         "calls" if name == "physicalCalls" else "instructions" for name in METRICS}


def read_json(path, limit=10_000_000):
    path = Path(path)
    if path.is_symlink() or path.stat().st_size > limit:
        raise ValueError("Oversized or linked result")
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError("Duplicate JSON field")
            result[key] = value
        return result
    def constant(_):
        raise ValueError("Nonfinite JSON value")
    try:
        return json.loads(path.read_text(), object_pairs_hook=pairs, parse_constant=constant)
    except RecursionError as error:
        raise ValueError("Excessively nested result") from error


def identifier(value):
    if not isinstance(value, str) or not IDENTIFIER.fullmatch(value):
        raise ValueError("Invalid task or case identity")
    return value


def number(value):
    if not isinstance(value, str) or not NUMBER.fullmatch(value):
        raise ValueError("Invalid bounded numeric metric")
    return Decimal(value)


def change(before, after):
    a, b = number(before), number(after)
    return (b - a) * 100 / a if a else (None if b else Decimal(0))


def percentage(value):
    return "new cost" if value is None else f"{value:+.2f}%"


def validate_context(context):
    if not isinstance(context, dict) or not CONTEXT_FIELDS <= context.keys():
        raise ValueError("Missing measurement context")
    if any(context[key] in (None, "", [], {}) for key in ("compiler", "target", "profile", "runtime", "workload")):
        raise ValueError("Empty measurement context")
    if not isinstance(context["features"], list) or not isinstance(context["flags"], list):
        raise ValueError("Features and flags must be explicit lists")
    try:
        size = len(json.dumps(context, allow_nan=False))
    except (TypeError, ValueError, RecursionError) as error:
        raise ValueError("Invalid measurement context") from error
    if size > 100_000:
        raise ValueError("Excessive measurement context")
    return context


def validate_benchmark(report, suite=None, commit=None, server=None, *, allow_dirty=False):
    if not isinstance(report, dict):
        raise ValueError("Invalid benchmark report")
    identifier(report.get("suite"))
    if suite is not None and report["suite"] != suite:
        raise ValueError("Wrong benchmark suite")
    if not isinstance(report.get("sourceCommit"), str) or not HEX40.fullmatch(report["sourceCommit"]):
        raise ValueError("Invalid measured source revision")
    if commit is not None and report["sourceCommit"] != commit:
        raise ValueError("Report revision differs from requested source")
    if report.get("status") != "passed" or report.get("sourceUnchanged") is not True:
        raise ValueError("Benchmark failed, incomplete or source changed")
    clean = report.get("sourceClean") is True and report.get("sourceCommitKind") == "clean-head"
    if not clean:
        if not allow_dirty or report.get("sourceClean") is not False or report.get("sourceCommitKind") != "head-with-local-changes":
            raise ValueError("Dirty results cannot represent an exact committed revision")
        before, after = report.get("sourceBefore"), report.get("sourceAfter")
        if not isinstance(before, dict) or before != after or before.get("commit") != report["sourceCommit"]:
            raise ValueError("Missing unchanged dirty source identity")
        diff, untracked = before.get("trackedDiffSha256"), before.get("untracked")
        if not isinstance(diff, str) or not HEX64.fullmatch(diff) or not isinstance(untracked, dict):
            raise ValueError("Missing dirty source closure")
        if any(not isinstance(name, str) or not isinstance(digest, str) or not HEX64.fullmatch(digest)
               for name, digest in untracked.items()):
            raise ValueError("Invalid dirty source closure")
        if diff == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855" and not untracked:
            raise ValueError("Dirty source identity contains no local changes")
    for key in ("serverSha256", "workloadSha256", "wasmSha256", "sourceClosureSha256"):
        if not isinstance(report.get(key), str) or not HEX64.fullmatch(report[key]):
            raise ValueError("Missing exact benchmark provenance")
    if server is not None and report["serverSha256"] != server:
        raise ValueError("Report server differs from the pinned measurement server")
    if not isinstance(report.get("sdkTree"), str) or not HEX40.fullmatch(report["sdkTree"]):
        raise ValueError("Missing exact SDK source tree")
    validate_context(report.get("context"))
    if not isinstance(report.get("work"), dict) or not report["work"]:
        raise ValueError("Missing logical work")
    rows = report.get("rows")
    if not isinstance(rows, list) or not 1 <= len(rows) <= 1000:
        raise ValueError("Missing or excessive measurements")
    seen = set()
    for row in rows:
        if not isinstance(row, dict):
            raise ValueError("Measurement row must be an object")
        name = identifier(row.get("id"))
        if name in seen:
            raise ValueError("Duplicate benchmark case")
        seen.add(name)
        if not isinstance(row.get("workSha256"), str) or not HEX64.fullmatch(row["workSha256"]):
            raise ValueError("Missing logical result identity")
        metrics = row.get("metrics")
        if not isinstance(metrics, dict) or "instructions" not in metrics or metrics.keys() - METRICS:
            raise ValueError("Unsupported metric keys")
        for value in metrics.values():
            number(value)
    if type(report.get("wasmBytes")) is not int or not 1 <= report["wasmBytes"] <= 1_000_000_000:
        raise ValueError("Invalid Wasm size")
    return report


def compare_benchmarks(before, after, *, allow_new=False, allow_dirty_candidate=False, thresholds=None):
    """Compare unchanged logical work and environment; product source may differ."""
    validate_benchmark(after, allow_dirty=allow_dirty_candidate)
    if before is None:
        if not allow_new:
            raise ValueError("Required baseline unavailable")
        return {"status": "new-baseline", "suite": after["suite"], "rows": [], "warnings": [],
                "reason": "No comparable delta", "wasmBytes": {"head": after["wasmBytes"]}}
    validate_benchmark(before)
    keys = ("suite", "workloadSha256", "serverSha256", "work", "context")
    left = {row["id"]: row for row in before["rows"]}
    right = {row["id"]: row for row in after["rows"]}
    incompatible = any(before[key] != after[key] for key in keys) or left.keys() != right.keys()
    if incompatible:
        if allow_new:
            return {"status": "new-baseline", "suite": after["suite"], "rows": [], "warnings": [],
                    "reason": "Definition changed; no comparable delta", "wasmBytes": {"head": after["wasmBytes"]}}
        raise ValueError("Unmatched workload, context or populations; comparison refused")
    thresholds = thresholds or {"instructions": 3, "capacity": 5, "latency": 5}
    rows, warnings = [], []
    for name in left:
        a, b = left[name], right[name]
        if a["workSha256"] != b["workSha256"] or a["metrics"].keys() != b["metrics"].keys():
            raise ValueError("Logical results or metric coverage differ")
        deltas = {key: change(value, b["metrics"][key]) for key, value in a["metrics"].items()}
        for key, delta in deltas.items():
            threshold = thresholds["instructions"] if key in {"instructions", "heapPageInstructions"} else (
                thresholds["latency"] if key.endswith("Millis") else thresholds["capacity"])
            if delta is None or delta > threshold:
                warnings.append({"row": name, "metric": key, "base": a["metrics"][key], "head": b["metrics"][key],
                                 "percent": None if delta is None else format(delta, "f")})
        rows.append({"id": name, "base": a["metrics"], "head": b["metrics"], "units": {key: UNITS[key] for key in deltas},
                     "deltaPercent": {key: None if value is None else format(value, "f") for key, value in deltas.items()}})
    return {"status": "warning" if warnings else "passed", "suite": before["suite"], "rows": rows,
            "warnings": warnings, "wasmBytes": {"base": before["wasmBytes"], "head": after["wasmBytes"]}}



def validate_comparison(value):
    if not isinstance(value, dict) or value.get("status") not in SUCCESS | {"failed", "blocked", "unavailable"}:
        raise ValueError("Invalid benchmark comparison")
    rows = value.get("rows", [])
    if not isinstance(rows, list) or len(rows) > 1000:
        raise ValueError("Excessive comparison rows")
    if value["status"] in {"passed", "warning"} and not rows:
        raise ValueError("Missing comparison measurements")
    seen = set()
    for row in rows:
        if not isinstance(row, dict):
            raise ValueError("Measurement row must be an object")
        name = identifier(row.get("id"))
        if name in seen:
            raise ValueError("Duplicate comparison row")
        seen.add(name)
        a, b, deltas = (row.get(key) for key in ("base", "head", "deltaPercent"))
        if not all(isinstance(part, dict) for part in (a, b, deltas)) or a.keys() != b.keys() or a.keys() != deltas.keys() or a.keys() - METRICS:
            raise ValueError("Invalid comparison metric coverage")
        for key in a:
            expected = change(a[key], b[key])
            actual = deltas[key]
            if expected is None:
                if actual is not None:
                    raise ValueError("Invented zero-baseline delta")
            elif not isinstance(actual, str) or not re.fullmatch(r"[+-]?[0-9]{1,30}(?:\.[0-9]{1,80})?", actual) or Decimal(actual) != expected:
                raise ValueError("Invalid or inconsistent cost delta")
    sizes = value.get("wasmBytes", {})
    if not isinstance(sizes, dict) or sizes.keys() - {"base", "head"} or any(type(n) is not int or not 1 <= n <= 1_000_000_000 for n in sizes.values()):
        raise ValueError("Invalid compared Wasm sizes")
    return value


def _reference(value, output):
    if not value:
        return None
    path = Path(value)
    if path.is_absolute():
        try:
            return path.resolve().relative_to(Path(output).resolve()).as_posix()
        except ValueError:
            return None
    parts = PurePosixPath(str(value)).parts
    return str(value) if parts and ".." not in parts and not str(value).startswith("/") else None


def _clean(source):
    if not isinstance(source, dict):
        return False
    if "clean" in source:
        return source["clean"] is True
    return not source.get("status") and not source.get("untracked") and source.get("trackedDiffSha256") == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"


def _status(tasks, unchanged=None):
    if unchanged is False or any(task["status"] not in SUCCESS | {"pending", "running"} or ("comparison" in task and task["comparison"].get("status") not in SUCCESS) for task in tasks):
        return "failed"
    if any(task["status"] in {"pending", "running"} for task in tasks):
        return "running"
    return "passed"


def document(report, *, output=None, plan=None, base=None, pr_head=None, tested=None):
    """Wrap the executor's live records, without altering specialist receipts."""
    source = report.get("source") or {}
    plan = plan or report.get("plan") or {}
    identity = plan.get("identity", {})
    tested = tested or identity.get("tested") or os.environ.get("NEWSTACK_TESTED_REVISION") or source.get("commit")
    identity = {"base": base or identity.get("base") or os.environ.get("NEWSTACK_BASE_REVISION") or None,
                "prHead": pr_head or identity.get("prHead") or os.environ.get("NEWSTACK_PR_HEAD") or None, "tested": tested}
    reasons = plan.get("reasons", {})
    tasks = []
    owned = None if "ownedTasks" not in report else set(report["ownedTasks"])
    for raw in report.get("tasks", []):
        if owned is not None and raw.get("id") not in owned:
            continue
        name = identifier(raw.get("id"))
        status = raw.get("status")
        if status not in STATUSES:
            raise ValueError("Unsupported task status")
        task = {key: raw[key] for key in ("id", "suite", "owner", "status", "reason", "durationSeconds", "hostSeconds",
                "started", "finished", "exitCode", "commands", "plannedCommands", "dependencies", "benchmark", "comparison", "failureTail") if key in raw}
        task["reasons"] = raw.get("reasons", reasons.get(name, ["Explicit selection"]))
        if output:
            for key in ("log", "details"):
                value = _reference(raw.get(key), output)
                if value:
                    task[key] = value
        tasks.append(task)
    if len({task["id"] for task in tasks}) != len(tasks):
        raise ValueError("Duplicate result task")
    unchanged = report.get("sourceUnchanged")
    result = {"schema": SCHEMA, "identity": identity,
              "source": {"commit": source.get("commit"), "clean": _clean(source), "unchanged": unchanged},
              "qualifiesSource": _clean(source) and unchanged is True and isinstance(tested, str) and bool(HEX40.fullmatch(tested)) and source.get("commit") == tested,
              "status": _status(tasks, unchanged), "started": report.get("started"), "finished": report.get("finished"),
              "counts": dict(sorted(Counter(task["status"] for task in tasks).items())), "tasks": tasks}
    if owned is not None:
        if {task["id"] for task in tasks} != owned:
            raise ValueError("Owned task missing from executor records")
        result["detailReport"] = "report.json"
    if plan.get("notes"):
        result["notes"] = plan["notes"]
    return result


def validate_document(value):
    if not isinstance(value, dict) or value.get("schema") != SCHEMA:
        raise ValueError("Wrong results schema")
    identity = value.get("identity")
    if not isinstance(identity, dict) or set(identity) != {"base", "prHead", "tested"}:
        raise ValueError("Missing result revision identity")
    for revision in identity.values():
        if revision is not None and (not isinstance(revision, str) or not HEX40.fullmatch(revision)):
            raise ValueError("Invalid result revision")
    source = value.get("source")
    if not isinstance(source, dict) or source.get("commit") != identity["tested"]:
        raise ValueError("Measured source differs from tested revision")
    if type(source.get("clean")) is not bool or (source.get("unchanged") is not None and type(source["unchanged"]) is not bool):
        raise ValueError("Invalid source qualification")
    expected_qualification = source["clean"] and source["unchanged"] is True and isinstance(identity["tested"], str) and bool(HEX40.fullmatch(identity["tested"])) and source.get("commit") == identity["tested"]
    if value.get("qualifiesSource") is not expected_qualification:
        raise ValueError("Inconsistent source qualification")
    tasks, seen = value.get("tasks"), set()
    if not isinstance(tasks, list) or len(tasks) > 10_000:
        raise ValueError("Invalid task population")
    for task in tasks:
        if not isinstance(task, dict):
            raise ValueError("Invalid task record")
        name = identifier(task.get("id"))
        if name in seen or task.get("status") not in STATUSES:
            raise ValueError("Duplicate or invalid task result")
        seen.add(name)
        if "benchmark" in task:
            benchmark = task["benchmark"]
            if not isinstance(benchmark, dict) or (task["status"] in SUCCESS and benchmark.get("status") != "passed"):
                raise ValueError("Successful benchmark task needs a complete measurement")
            if benchmark.get("status") == "passed":
                # Local comparisons can carry a dirty candidate, never a clean-source
                # qualification or a reusable CI/history result.
                validate_benchmark(benchmark, commit=source["commit"],
                    allow_dirty=source["clean"] is False and value["qualifiesSource"] is False)
        if "comparison" in task:
            validate_comparison(task["comparison"])
        for key in ("log", "details"):
            if key in task and _reference(task[key], ".") != task[key]:
                raise ValueError("Result reference must be relative")
    if value.get("status") != _status(tasks, source["unchanged"]):
        raise ValueError("Inconsistent aggregate status")
    return value


def _text(value, limit=240):
    return re.sub(r"[^A-Za-z0-9 _.:/()+,=-]", "?", str(value))[:limit]


def summary(result, run_url=None):
    """Only bounded identifiers/numbers and sanitized text reach Markdown."""
    validate_document(result)
    lines = ["<!-- newstack-benchmark-summary -->", "## SDK checks", "", f"Status: **{result['status']}**", ""]
    identity = result["identity"]
    if identity["tested"]:
        unknown = result["source"]["unchanged"] is None
        lines.append(("Requested" if unknown else "Tested") + f" `{identity['tested'][:12]}`"
                     + (" with local changes" if not unknown and result["source"]["clean"] is False else "")
                     + (f" against `{identity['base'][:12]}`" if identity["base"] else "") + ".")
    if run_url:
        if not re.fullmatch(r"https://github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+/actions/runs/[0-9]+", run_url):
            raise ValueError("Unsafe workflow run link")
        lines += [f"[Run and logs]({run_url})", ""]
    lines += ["| Result | Tasks |", "| --- | ---: |"]
    lines += [f"| {status} | {count} |" for status, count in sorted(Counter(task["status"] for task in result["tasks"]).items())]
    if not result["tasks"]:
        lines += ["", "No execution tasks selected."]
    if not result.get("qualifiesSource"):
        lines += ["", "This run does not qualify a clean, unchanged source revision."]
    benches = [task for task in result["tasks"] if "comparison" in task or "benchmark" in task]
    if benches:
        lines += ["", "| Benchmark | Comparison | Worst instructions | Capacity / simulated latency | Wasm bytes |", "| --- | --- | ---: | --- | ---: |"]
        for task in benches:
            comparison = task.get("comparison", {})
            values = [row.get("deltaPercent", {}).get("instructions") for row in comparison.get("rows", [])]
            worst = None if any(value is None for value in values) else max((Decimal(value) for value in values), default=Decimal(0))
            state = comparison.get("status", "unavailable")
            if state not in SUCCESS | {"failed", "blocked", "unavailable"}:
                state = "unavailable"
            display = "no comparable delta" if not values else percentage(worst)
            extra = []
            for key, label in (("heapCapacityBytes", "heap"), ("stableCapacityBytes", "stable"),
                               ("workflowLatencyP95Millis", "p95"), ("simulatedMillis", "simulated time")):
                costs = [row["deltaPercent"][key] for row in comparison.get("rows", []) if key in row["deltaPercent"]]
                if costs:
                    extra.append(f"{label} {percentage(None if any(v is None for v in costs) else max(map(Decimal, costs)))}")
            sizes = comparison.get("wasmBytes", {})
            size = (f"{sizes['base']:,} → {sizes['head']:,}" if "base" in sizes and "head" in sizes else
                    f"{sizes['head']:,}" if "head" in sizes else "—")
            lines.append(f"| `{task['id']}` | {state} | {display} | {'; '.join(extra) or '—'} | {size} |")
    failures = [task for task in result["tasks"] if task["status"] not in SUCCESS]
    if failures:
        lines += ["", "### Incomplete or failed checks", ""]
        lines += [f"- `{task['id']}`: {task['status']}. {_text(task.get('reason', 'See task log'))}" for task in failures[:20]]
    lines += ["", "Machine-readable results: `results.json`. Proof scope and benchmark work remain in task details."]
    return "\n".join(lines) + "\n"


def write_document(result, output, *, run_url=None):
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    validate_document(result)
    temporary = output / "results.json.tmp"
    temporary.write_text(json.dumps(result, indent=2, sort_keys=True, allow_nan=False) + "\n")
    temporary.replace(output / "results.json")
    (output / "summary.md").write_text(summary(result, run_url))
    return result


def write_results(report, output, **kwargs):
    run_url = kwargs.pop("run_url", None)
    return write_document(document(report, output=output, **kwargs), output, run_url=run_url)


def merge(documents, *, expected_tasks=None, identity=None, require_clean=False):
    documents = [validate_document(value) for value in documents]
    if require_clean and any(value.get("qualifiesSource") is not True for value in documents):
        raise ValueError("CI artifacts must qualify clean unchanged source")
    if identity is None:
        if not documents:
            raise ValueError("No result documents")
        identity = documents[0]["identity"]
    tasks, seen = [], set()
    for result in documents:
        if result["identity"] != identity:
            raise ValueError("Result revisions differ between shards")
        for task in result["tasks"]:
            if task["id"] in seen:
                raise ValueError("Duplicate task across result shards")
            seen.add(task["id"])
            tasks.append(task)
    expected = None if expected_tasks is None else {item["id"] if isinstance(item, dict) else item for item in expected_tasks}
    if expected is not None:
        if seen - expected:
            raise ValueError("Unexpected task in result shards")
        tasks.extend({"id": identifier(name), "suite": "unavailable", "status": "blocked", "reason": "Missing execution result"}
                     for name in sorted(expected - seen))
    source = {"commit": identity["tested"], "clean": bool(documents) and all(result["source"]["clean"] for result in documents),
              "unchanged": (all(result["source"]["unchanged"] is True for result in documents) if documents else None)}
    result = {"schema": SCHEMA, "identity": identity, "source": source,
              "qualifiesSource": bool(documents) and all(result.get("qualifiesSource") is True for result in documents),
              "status": _status(tasks, source["unchanged"]),
              "counts": dict(sorted(Counter(task["status"] for task in tasks).items())), "tasks": sorted(tasks, key=lambda t: t["id"])}
    # An empty plan is a successful no-work result, even when no worker is needed.
    if not documents and expected == set():
        result["source"] = {"commit": identity["tested"], "clean": True, "unchanged": True}
        result["qualifiesSource"] = isinstance(identity["tested"], str) and bool(HEX40.fullmatch(identity["tested"]))
        result["status"] = "passed"
    return validate_document(result)


def benchmark_from_document(value, task_id, *, commit=None, context=None):
    value = validate_document(value)
    if value.get("status") != "passed" or not value.get("qualifiesSource"):
        raise ValueError("Unqualified or failed aggregate source result")
    task = next((task for task in value["tasks"] if task["id"] == task_id), None)
    if task is None or task["status"] not in SUCCESS or "benchmark" not in task:
        raise ValueError("Benchmark result unavailable")
    benchmark = validate_benchmark(task["benchmark"], commit=commit)
    if context is not None and benchmark["context"] != context:
        raise ValueError("Baseline measurement context differs")
    return task


def lookup_baseline(repository, commit, task_id, context, destination, *, workflow=".github/workflows/tests.yml", run_cli=None):
    """Read only a successful exact-commit main push artifact; no latest fallback."""
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository) or not HEX40.fullmatch(commit):
        raise ValueError("Invalid baseline repository or revision")
    identifier(task_id)
    validate_context(context)
    def execute(arguments):
        if run_cli:
            return run_cli(arguments)
        return subprocess.check_output(arguments, text=True, timeout=30)
    try:
        runs = json.loads(execute(["gh", "api", f"repos/{repository}/actions/runs?event=push&branch=main&head_sha={commit}&status=success&per_page=100"]))
    except (OSError, ValueError, subprocess.SubprocessError):
        return None
    for run in runs.get("workflow_runs", []):
        if not (run.get("event") == "push" and run.get("head_branch") == "main" and run.get("head_sha") == commit
                and run.get("status") == "completed" and run.get("conclusion") == "success"
                and run.get("path", "").split("@", 1)[0] == workflow
                and run.get("repository", {}).get("full_name") == repository):
            continue
        run_id = run.get("id")
        if type(run_id) is not int or run_id <= 0:
            continue
        try:
            artifacts = json.loads(execute(["gh", "api", f"repos/{repository}/actions/runs/{run_id}/artifacts?per_page=100"]))
        except (OSError, ValueError, subprocess.SubprocessError):
            continue
        if not any(artifact.get("name") == "results" and artifact.get("expired") is False for artifact in artifacts.get("artifacts", [])):
            continue
        output = Path(destination) / f"run-{run_id}"
        if output.exists():
            raise ValueError("Baseline output must be fresh")
        output.mkdir(parents=True)
        try:
            execute(["gh", "run", "download", str(run_id), "--repo", repository, "--name", "results", "--dir", str(output)])
            value = read_json(output / "results.json")
            if value.get("identity", {}).get("tested") != commit:
                continue
            task = benchmark_from_document(value, task_id, commit=commit, context=context)
            return {"runId": run_id, "commit": commit, "task": task, "path": str(output / "results.json")}
        except (OSError, ValueError, subprocess.SubprocessError):
            continue
    return None


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="action", required=True)
    command = sub.add_parser("merge", help="Merge the planned execution artifacts")
    command.add_argument("--plan", required=True, type=Path)
    command.add_argument("--artifacts", required=True, type=Path)
    command.add_argument("--output", required=True, type=Path)
    args = parser.parse_args(argv)
    try:
        plan = read_json(args.plan)
        files = sorted(args.artifacts.rglob("results.json")) if args.artifacts.exists() else []
        documents, detail_reports = [], []
        for path in files:
            value = read_json(path)
            validate_document(value)
            namespace = identifier(path.parent.name)
            if "/" in namespace:
                raise ValueError("Invalid artifact namespace")
            prefix = PurePosixPath("details") / namespace
            for task in value["tasks"]:
                if "log" in task:
                    task["logArtifact"] = {"name": namespace.replace("run-results-", "run-logs-"),
                                           "path": task.pop("log"), "retentionDays": 7}
                reference = task.get("details")
                if reference:
                    source = path.parent / reference
                    if source.is_file() and not source.is_symlink() and source.resolve().is_relative_to(path.parent.resolve()):
                        read_json(source)  # size, symlink and JSON admission; copied data is never executed
                        destination = args.output / prefix / reference
                        destination.parent.mkdir(parents=True, exist_ok=True)
                        shutil.copyfile(source, destination)
                        task["details"] = str(prefix / reference)
                    else:
                        task["detailsUnavailable"] = task.pop("details")
            reference = value.get("detailReport")
            if reference and _reference(reference, ".") == reference:
                source = path.parent / reference
                if source.is_file() and not source.is_symlink() and source.resolve().is_relative_to(path.parent.resolve()):
                    read_json(source)
                    destination = args.output / prefix / reference
                    destination.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(source, destination)
                    detail_reports.append(str(prefix / reference))
            documents.append(value)
        result = merge(documents, expected_tasks=plan["tasks"], identity=plan["identity"], require_clean=True)
        result["detailReports"] = detail_reports
        write_document(result, args.output)
        print(json.dumps({"status": result["status"], "tasks": len(result["tasks"])}))
        return int(result["status"] != "passed")
    except (ValueError, OSError, KeyError) as error:
        parser.exit(2, f"Results: {error}\n")


if __name__ == "__main__":
    raise SystemExit(main())
