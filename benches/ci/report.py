#!/usr/bin/env python3
"""Render common results or compare bounded benchmark detail reports."""
import argparse
from decimal import Decimal, InvalidOperation
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import results

HERE = Path(__file__).resolve().parent
CONFIG = json.loads((HERE / "config.json").read_text())
HEX40, HEX64 = results.HEX40, results.HEX64
number, change, percentage = results.number, results.change, results.percentage


def load(path, suite, commit):
    """Canonical envelope or the live runner's specialist detail payload."""
    value = results.read_json(path, 2_000_000)
    if value.get("schema") == results.SCHEMA:
        candidates = [task for task in value["tasks"] if task.get("benchmark", {}).get("suite") == suite]
        if len(candidates) != 1:
            raise ValueError("Benchmark task unavailable")
        value = results.benchmark_from_document(value, candidates[0]["id"], commit=commit)["benchmark"]
    return results.validate_benchmark(value, suite, commit, CONFIG["pocketIcSha256"])


def compare(before, after, *, allow_new=False):
    return results.compare_benchmarks(before, after, allow_new=allow_new, thresholds={
        "instructions": CONFIG["instructionWarningPercent"], "capacity": CONFIG["capacityWarningPercent"],
        "latency": CONFIG["latencyWarningPercent"]})


def summarize(artifacts, base, tested, run_url, *, pr_head=None, suites=None, allow_new=False):
    """Regenerate Markdown from bounded JSON; never publish artifact Markdown."""
    run_prefix = f"https://github.com/{CONFIG['repository']}/actions/runs/"
    if not re.fullmatch(re.escape(run_prefix) + r"[0-9]+", run_url):
        raise ValueError("Unsafe workflow run link")
    artifacts = Path(artifacts)
    common = list(artifacts.rglob("results.json")) if artifacts.exists() else []
    common = [path for path in common if path.parent.name == "results" or path.parent == artifacts]
    if common:
        if len(common) != 1:
            raise ValueError("Multiple aggregate result artifacts")
        value = results.validate_document(results.read_json(common[0]))
        if value["identity"] != {"base": base, "prHead": pr_head, "tested": tested}:
            raise ValueError("Result source tuple differs from the current PR")
        if not value["qualifiesSource"]:
            raise ValueError("Unqualified source results")
        return value, results.summary(value, run_url)
    tasks = []
    for suite in suites if suites is not None else CONFIG["suites"]:
        results.identifier(suite)
        try:
            before = load(artifacts / f"bench-base-{suite}" / "report.json", suite, base)
            after = load(artifacts / f"bench-head-{suite}" / "report.json", suite, tested)
            comparison = compare(before, after, allow_new=allow_new)
            tasks.append({"id": "bench:" + suite, "suite": "benchmark", "status": "passed", "benchmark": after,
                          "comparison": comparison})
        except (OSError, ValueError, KeyError, TypeError, InvalidOperation):
            # Error text may contain arbitrary untrusted JSON: use a fixed explanation.
            tasks.append({"id": "bench:" + suite, "suite": "benchmark", "status": "blocked",
                          "reason": "Benchmark incomplete or unmatched; see logs"})
    value = results.document({"source": {"commit": tested, "clean": True}, "sourceUnchanged": True, "tasks": tasks},
                             base=base, pr_head=pr_head, tested=tested)
    return value, results.summary(value, run_url)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", required=True, type=Path)
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True, help="Exact tested commit")
    parser.add_argument("--pr-head")
    parser.add_argument("--run-url", required=True)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--suites", help="Comma-separated selected benchmark suites")
    parser.add_argument("--allow-new", action="store_true", help="Definition-only change may establish a new baseline")
    args = parser.parse_args()
    if not HEX40.fullmatch(args.base) or not HEX40.fullmatch(args.head):
        parser.error("Full source revisions are required")
    value, markdown = summarize(args.artifacts, args.base, args.head, args.run_url,
                                pr_head=args.pr_head, suites=None if args.suites is None else args.suites.split(","),
                                allow_new=args.allow_new)
    results.write_document(value, args.output, run_url=args.run_url)
    print(markdown)
    return int(value["status"] != "passed")


if __name__ == "__main__":
    raise SystemExit(main())
