#!/usr/bin/env python3
"""Compare bounded benchmark JSON as data and render a compact PR summary."""
import argparse
from decimal import Decimal, InvalidOperation
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
CONFIG = json.loads((HERE / "config.json").read_text())
METRICS = {"instructions", "heapPageInstructions", "heapCapacityBytes", "stableCapacityBytes",
           "simulatedMillis", "workflowLatencyP95Millis", "physicalCalls", "outputBytes"}
HEX40, HEX64 = re.compile(r"[0-9a-f]{40}"), re.compile(r"[0-9a-f]{64}")
NUMBER = re.compile(r"[0-9]{1,30}(?:\.[0-9]{1,12})?")


def number(value):
    if not isinstance(value, str) or not NUMBER.fullmatch(value):
        raise ValueError("Invalid bounded numeric metric")
    return Decimal(value)


def load(path, suite, commit):
    if path.stat().st_size > 2_000_000 or path.is_symlink():
        raise ValueError("Oversized or linked benchmark report")
    report = json.loads(path.read_text())
    if report.get("schema") != "newstack-pr-bench-v1" or report.get("suite") != suite:
        raise ValueError("Wrong benchmark report identity")
    if report.get("sourceCommit") != commit or not HEX40.fullmatch(commit):
        raise ValueError("Report revision differs from requested source")
    if report.get("serverSha256") != CONFIG["pocketIcSha256"]:
        raise ValueError("Report server differs from the pinned measurement server")
    for key in ("planSha256", "runnerSha256", "workloadSha256", "sdkTree"):
        if not isinstance(report.get(key), str) or not (HEX40 if key == "sdkTree" else HEX64).fullmatch(report[key]):
            raise ValueError("Invalid source/plan identity")
    if report.get("status") != "passed":
        raise ValueError("Benchmark failed or did not complete")
    if report.get("sourceUnchanged") is not True:
        raise ValueError("Sources changed during the measurement")
    if report.get("sourceClean") is not True or report.get("sourceCommitKind") != "clean-head":
        raise ValueError("A dirty local build cannot represent an exact committed revision")
    if not isinstance(report.get("wasmSha256"), str) or not HEX64.fullmatch(report["wasmSha256"]):
        raise ValueError("Missing exact installed Wasm identity")
    if not isinstance(report.get("sourceClosureSha256"), str) or not HEX64.fullmatch(report["sourceClosureSha256"]):
        raise ValueError("Missing exact canonical build source closure")
    rows = report.get("rows")
    if not isinstance(rows, list) or not 1 <= len(rows) <= 1000:
        raise ValueError("Missing or excessive measurements")
    seen = set()
    for row in rows:
        identifier = row.get("id")
        if not isinstance(identifier, str) or not re.fullmatch(r"[A-Za-z0-9_.:/+-]{1,180}", identifier) or identifier in seen:
            raise ValueError("Unsafe or duplicate row identity")
        seen.add(identifier)
        if not isinstance(row.get("workSha256"), str) or not HEX64.fullmatch(row["workSha256"]):
            raise ValueError("Missing work identity")
        metrics = row.get("metrics")
        if not isinstance(metrics, dict) or "instructions" not in metrics or metrics.keys() - METRICS:
            raise ValueError("Unsupported metric keys")
        for value in metrics.values():
            number(value)
    if not isinstance(report.get("wasmBytes"), int) or not 1 <= report["wasmBytes"] <= 1_000_000_000:
        raise ValueError("Invalid Wasm size")
    return report


def change(before, after):
    a, b = number(before), number(after)
    if not a:
        return None if b else Decimal(0)
    return (b - a) * 100 / a


def percentage(value):
    return "new cost" if value is None else f"{value:+.2f}%"


def compare(before, after):
    for key in ("suite", "planSha256", "runnerSha256", "workloadSha256", "serverSha256", "work"):
        if before.get(key) != after.get(key):
            raise ValueError(f"Unmatched {key}; performance comparison refused")
    left = {row["id"]: row for row in before["rows"]}
    right = {row["id"]: row for row in after["rows"]}
    if left.keys() != right.keys():
        raise ValueError("Measured populations differ")
    rows, warnings = [], []
    for identifier in left:
        a, b = left[identifier], right[identifier]
        if a["workSha256"] != b["workSha256"] or a["metrics"].keys() != b["metrics"].keys():
            raise ValueError(f"Logical results or metric coverage differ: {identifier}")
        deltas = {key: change(value, b["metrics"][key]) for key, value in a["metrics"].items()}
        for key, delta in deltas.items():
            threshold = CONFIG["instructionWarningPercent"] if key in {"instructions", "heapPageInstructions"} else (
                CONFIG["latencyWarningPercent"] if "Millis" in key else CONFIG["capacityWarningPercent"])
            if delta is None or delta > threshold:
                warnings.append({"row": identifier, "metric": key, "base": a["metrics"][key],
                                 "head": b["metrics"][key], "percent": None if delta is None else str(delta)})
        rows.append({"id": identifier, "base": a["metrics"], "head": b["metrics"],
                     "deltaPercent": {k: None if v is None else str(v) for k, v in deltas.items()}})
    return {"status": "warning" if warnings else "passed", "suite": before["suite"], "rows": rows,
            "warnings": warnings, "wasmBytes": {"base": before["wasmBytes"], "head": after["wasmBytes"]}}


def summarize(artifacts, base, head, run_url):
    if not re.fullmatch(r"https://github\.com/Neutrinomic/cdk-rsx-harness/actions/runs/[0-9]+", run_url):
        raise ValueError("Unsafe workflow run link")
    lines = ["<!-- newstack-benchmark-summary -->", "## SDK benchmark comparison", "",
             f"Base `{base[:12]}` → head `{head[:12]}` · [run and logs]({run_url})", "",
             "| Benchmark | Measurements | Instructions | Capacity / latency | Wasm bytes |", "| --- | ---: | --- | --- | ---: |"]
    comparison, failed = [], False
    for suite in CONFIG["suites"]:
        try:
            before = load(artifacts / f"bench-base-{suite}" / "report.json", suite, base)
            after = load(artifacts / f"bench-head-{suite}" / "report.json", suite, head)
            result = compare(before, after)
            comparison.append(result)
            instruction = [Decimal(row["deltaPercent"]["instructions"]) for row in result["rows"] if row["deltaPercent"]["instructions"] is not None]
            worst = max(instruction) if len(instruction) == len(result["rows"]) else None
            extra = []
            for key, label in (("heapCapacityBytes", "heap"), ("stableCapacityBytes", "stable"),
                               ("workflowLatencyP95Millis", "p95"), ("simulatedMillis", "simulated time")):
                values = [row["deltaPercent"][key] for row in result["rows"] if key in row["deltaPercent"]]
                if values:
                    extra.append(f"{label} {percentage(None if any(v is None for v in values) else max(map(Decimal, values)))}")
            label = "⚠️ " if result["warnings"] else "✅ "
            lines.append(f"| {label}{suite} | {len(result['rows'])} | worst row {percentage(worst)} | {'; '.join(extra) or 'see details'} | {before['wasmBytes']:,} → {after['wasmBytes']:,} |")
        except (OSError, ValueError, KeyError, TypeError, InvalidOperation) as error:
            # Never echo attacker-controlled JSON/error text into a trusted PR comment.
            reason = str(error)
            if not isinstance(error, ValueError) or not re.fullmatch(r"[A-Za-z0-9 _;:.,/+-]{1,240}", reason):
                reason = type(error).__name__
            comparison.append({"suite": suite, "status": "unavailable", "reason": reason})
            lines.append(f"| ❌ {suite} | — | incomplete or unmatched; see logs | — | — |")
            failed = True
    warnings = [dict(suite=item["suite"], **warning) for item in comparison for warning in item.get("warnings", [])]
    lines += ["", f"Warnings: **{len(warnings)}**. Instructions >{CONFIG['instructionWarningPercent']}%, capacity >{CONFIG['capacityWarningPercent']}%, or simulated latency >{CONFIG['latencyWarningPercent']}% are flagged; correctness/incomplete/mismatched results fail the check.",
              "", "Heavy16 retains all 16 canisters, 18,000 root workflows, 594,000 steps and the complete maintenance tail. Other rows are short, fixed IC screens. Capacity is grown memory, not live bytes; microbenchmark host time is not an IC latency measurement."]
    if warnings:
        lines += ["", "<details><summary>Largest cost increases</summary>", "", "| Suite / row | Metric | Base | Head | Change |", "| --- | --- | ---: | ---: | ---: |"]
        ranked = sorted(warnings, key=lambda w: Decimal(w["percent"]) if w["percent"] is not None else Decimal("Infinity"), reverse=True)
        for row in ranked[:20]:
            delta = None if row["percent"] is None else Decimal(row["percent"])
            lines.append(f"| {row['suite']} / `{row['row']}` | {row['metric']} | {row['base']} | {row['head']} | {percentage(delta)} |")
        lines += ["", "</details>"]
    lines += ["", "Benchmark artifacts contain machine-readable reports; full traces remain run output. Formal proof campaigns, full algorithm matrices and complete collection lifecycle qualification are separate checks."]
    return {"schema": "newstack-pr-bench-comparison-v1", "base": base, "head": head,
            "status": "failed" if failed else "warning" if warnings else "passed", "suites": comparison}, "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", required=True, type=Path)
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    parser.add_argument("--run-url", required=True)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if not HEX40.fullmatch(args.base) or not HEX40.fullmatch(args.head):
        parser.error("Full source revisions are required")
    result, markdown = summarize(args.artifacts, args.base, args.head, args.run_url)
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "comparison.json").write_text(json.dumps(result, indent=2) + "\n")
    (args.output / "summary.md").write_text(markdown)
    print(markdown)
    return int(result["status"] == "failed")


if __name__ == "__main__":
    raise SystemExit(main())
