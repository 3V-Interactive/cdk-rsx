#!/usr/bin/env python3
"""Validate the preserved heavy forum runs and regenerate their tables offline."""

import argparse
import gzip
import hashlib
import json
import subprocess
import sys

sys.dont_write_bytecode = True

from report import BENCH, NAMES, ORDER, mib, number, quantile


EVIDENCE = BENCH / "evidence/heavy-2026-10-21"
REPORT = BENCH / "benchmark-heavy-2026-10-21.md"
HASHES = dict(zip(ORDER, (
    "2f7572233bc74915e732486432b78828fcf45efde5eff4ed7db4a52c356c8937",
    "ffd3c142a3724b14d83a19f82c69c444e88198ab46134f55d82fbbffec52bf5c",
    "9f19d5e4d8a9970cf892680bfe7a589f3e7ee941394471203947aa4c7950fa38",
    "74b5022ba83f834b2f7330f8cd2f432be2c778ddcd3b83ea2ddb9b3f5b5cc29c",
)))


def read(path):
    return json.loads(path.read_bytes())


def validate():
    manifest = read(EVIDENCE / "manifest.json")
    expected = [f"{arm}-heavy-{size}-{'02' if arm == 'heap' else '01'}"
                for size in ("small", "large") for arm in ORDER]
    assert manifest["selectedRuns"] == expected
    for name, receipt in manifest["files"].items():
        raw = (EVIDENCE / name).read_bytes()
        assert len(raw) == receipt["bytes"] and hashlib.sha256(raw).hexdigest() == receipt["sha256"], name
    packet = json.loads(gzip.decompress((EVIDENCE / "receipts.json.gz").read_bytes()))
    # Standard Node only: preserved independent oracle, slow BigInt FNV checks,
    # known vectors, exact setup/conformance progression and all measured windows.
    oracle = json.loads(subprocess.check_output(["node", str(EVIDENCE / "replay-oracle.mjs")]))
    assert oracle == read(EVIDENCE / "oracle-replay.json")
    runs, rows_checked = {}, 0
    for name in expected:
        r = read(EVIDENCE / "results" / name / "result.json")
        p = packet["runs"][name]
        replay = oracle[r["fixture"]]
        assert r["status"] == "PASS" and r["mode"] == "heavy" and r["samples"] == 16
        assert r["wasmSha256"] == HASHES[r["arm"]]
        assert p["sourceBefore"] == p["sourceAfter"] and p["session"] == r["session"]
        assert p["shutdown"]["temporaryDirectoryRemoved"]
        for path in (EVIDENCE / "inputs").rglob("*"):
            if path.is_file():
                rel = str(path.relative_to(EVIDENCE / "inputs"))
                assert hashlib.sha256(path.read_bytes()).hexdigest() == p["sourceBefore"][rel], (name, rel)
        assert len(p["traces"]) == 4
        for label, receipt in p["traces"].items():
            s = receipt["summary"]
            assert s["instructionTotalsComplete"] and s["memoryDetailsComplete"]
            assert not any(s[key] for key in (
                "truncated", "droppedInstructionsIncomplete", "runtimeCostsTruncated",
                "subnetRuntimeCostsTruncated", "runtimeCostTotalsIncomplete", "subnetRuntimeCostTotalsIncomplete"))
            assert int(s["droppedExecutions"]) == int(s["droppedInstructions"]) == 0
            assert len(s["rows"]) == s["observedExecutions"]
            assert s["serverBinaryHash"] == r["session"]["binarySha256"] and receipt["callError"] is None
            if label != "same-code-upgrade":
                assert s["expectedCalls"] == s["observedExecutions"] == 16
                assert s["missingExecutionRows"] == 0 and not s["cacheOrNoWasmExecution"]
            for row in s["rows"]:
                assert row["instructionsAvailable"] and row["memoryAvailable"]
                assert not row["detailTruncated"] and not row["attempt"]["slice_details_truncated"]
                assert row["attempt"]["status"] == "completed" and row["moduleHash"] == r["wasmSha256"]
                assert int(row["pageAccessInstructions"]) <= int(row["instructions"])
            for category, group in s["groups"].items():
                rows = [row for row in s["rows"] if row["category"] == category]
                assert len(rows) == group["executions"]
                for key in ("instructions", "pageAccessInstructions", "accessedPages", "dirtyPages"):
                    assert sum(int(row[key]) for row in rows) == int(group[key]), (name, label, key)
                assert sum(int(row["attempt"]["total_round_instructions"]) for row in rows) == int(group["roundInstructions"])
                assert group["aborted"] == group["unavailableInstructionCounters"] == group["unavailableMemoryDetails"] == 0
            assert int(receipt["beforeCycles"]) - int(receipt["afterCycles"]) == int(receipt["cycleDebit"])
            rows_checked += len(s["rows"])
        assert r["conformance"] == replay["conformance"]
        for phase, model in zip(r["benchmark"]["phases"], replay["phases"], strict=True):
            assert phase["name"] == model["name"] and phase["responseDigest"] == model["responseDigest"]
            assert phase["work"] == model["work"]
            summary = p["traces"][phase["name"]]["summary"]
            group = summary["groups"][phase["kind"]]
            assert group["executions"] == phase["samples"] == len(phase["wallMillis"]) == 16
            for key in ("instructions", "pageAccessInstructions"):
                assert phase[key] == group[key]
            assert group["accessedPages"] == phase["accessedHeapPages"] and group["dirtyPages"] == phase["dirtyHeapPages"]
            assert int(phase["instructions"]) / 16 == phase["meanInstructions"]
            assert int(phase["pageAccessInstructions"]) / 16 == phase["meanHeapPageInstructions"]
            assert phase["cycleDebit"] == p["traces"][phase["name"]]["cycleDebit"]
            for total, mean in (("posts", "meanPosts"), ("bytes", "meanBodyBytes"), ("summaryRows", "meanSummaryRows")):
                assert sum(int(work[total]) for work in phase["work"]) / 16 == phase[mean]
            if phase["kind"] == "query":
                assert len(set(phase["windows"])) == 16
        assert r["benchmark"]["summaryRows"] == replay["summaryRows"]
        assert r["benchmark"]["finalStats"]["sequence"] == replay["finalSequence"]
        upgrade = r["upgrade"]
        persistent = r["arm"] != "heap"
        assert upgrade["expectedPersistence"] == upgrade["statePreserved"] == upgrade["summaryStateVerified"] == persistent
        assert upgrade["before"] == r["benchmark"]["finalStats"]
        if persistent:
            assert upgrade["after"] == upgrade["before"]
            assert replay["afterUpgradeExpected"]["topics"]["previous_rows"] == "3"
            assert replay["afterUpgradeExpected"]["authors"]["previous_rows"] == "3"
        assert upgrade["instructions"] == p["traces"]["same-code-upgrade"]["summary"]["groups"]["replicated"]["instructions"]
        runs[name] = r
    for fixture in ("small", "large"):
        group = [r for r in runs.values() if r["fixture"] == fixture]
        for key in ("config", "populationVerification", "conformance"):
            assert all(r[key] == group[0][key] for r in group)
        for i, phase in enumerate(group[0]["benchmark"]["phases"]):
            for key in ("name", "method", "kind", "samples", "limit", "windows"):
                assert all(r["benchmark"]["phases"][i][key] == phase[key] for r in group)
        assert all(r["benchmark"]["finalStats"] == group[0]["benchmark"]["finalStats"] for r in group)
    failure = packet["calibration"]["heap-heavy-small-01"]
    assert failure["result"]["status"] == "FAIL"
    s = failure["traces"]["content-audit"]["summary"]
    assert s["expectedCalls"] == 16 and s["observedExecutions"] == 1 and s["missingExecutionRows"] == 15
    assert s["cacheOrNoWasmExecution"] and not s["truncated"]
    assert packet["calibration"]["heap-heavy-large-01"]["result"]["status"] == "PASS"
    build = packet["provenance"]["rsx/artifacts/harbor-forum-rsx.manifest.json"]
    assert build["commit"] == manifest["rsxSdkCommit"] and build["wasmSha256"] == HASHES["rsx"]
    print(f"Validated 8 heavy results, 32 trace summaries, {rows_checked} execution rows and both offline oracle replays")
    return runs


def render(runs):
    lines = [
        "# Harbor Forum heavy operations — 21 October 2026", "",
        "Eight selected runs measure three real public operations on the four forum implementations. "
        "Upstream heap uses fewer complete instructions for content audit at both sizes and for both Small maintenance "
        "operations. RSX uses fewer for the two Large maintenance operations. Every result and work count matches "
        "the independent host oracle and the other arms. The volatile heap baseline deliberately loses state on upgrade.", "",
        "This extends the [ordinary-operation record](benchmark-2026-10-21.md), using new app artifacts. "
        "RSX remains native Wire; the other apps use Candid. Upstream Rust remains wasm32/Rust 1.99.0/ic-cdk 0.20.3, "
        "with ic-stable-structures 0.7.2 in the stable arm. RSX uses wasm64 and the pinned nightly compiler against SDK "
        "`e3a3429137673a984748128f2b0c79087bb7465c`; Motoko uses moc 1.16.1/core 2.6.2 and EOP. "
        "Round 1 RSX used SDK `f15b2b604ecec358ad81398b72293e09cfe9dde2`. Different functions, application source "
        "and artifacts prevent assigning a cross-round delta solely to that SDK change.", "",
        "Each operation runs 16 actual complete calls under normal query/update budgets. Instructions include "
        "wrappers, text/hash/join work, allocation, codec work, cleanup and page charges. The separately shown heap-page "
        "charges are included already; stable-source page charges are not separately exported. The remainder is not "
        "pure CPU, and these traces do not isolate storage, allocation, compiler or business-computation causes.", "",
        "RPC p50/p95 values are local sequential PocketIC wall milliseconds with memory tracing enabled; they include "
        "host/client work and are neither mainnet latency nor production throughput. With 16 samples, p95 is the maximum "
        "under the recorded nearest-rank definition. Samples belong to one run per artifact/fixture.", "",
        "Population and real ordinary mutations occur before measurement: UTF-8 body edits, hidden posts, likes, topic "
        "locks, four watches/read positions for each of 32 users, and eight actual replies. Audit reads complete hidden "
        "and visible bodies, joins actual Topic/User rows and aggregates categories/authors. Reconciliation scans all "
        "posts of selected topics and rewrites durable summaries/counters; rollup scans all authored posts and real "
        "watch/read edges, then writes durable summaries. Matching summaries are recomputed and rewritten. "
        "See the exact [heavy contract](evidence/heavy-2026-10-21/inputs/spec/HEAVY.md).", "",
    ]

    def row(*cells):
        lines.append("| " + " | ".join(map(str, cells)) + " |")

    for fixture in ("small", "large"):
        group = {r["arm"]: r for r in runs.values() if r["fixture"] == fixture}
        first = group["heap"]
        phases = {a: {p["name"]: p for p in r["benchmark"]["phases"]} for a, r in group.items()}
        lines.extend([f"## {fixture.title()}", "",
            f"Seed: {number(first['config']['users'])} users, {number(first['config']['categories'])} categories, "
            f"{number(first['config']['topics'])} topics, {number(first['config']['posts'])} posts and "
            f"{number(first['config']['likes'])} likes. Measured state includes eight additional posts and 16 added likes.", ""])
        for phase in first["benchmark"]["phases"]:
            label = {"content-audit": "Content audit (query)", "topic-reconciliation": "Topic reconciliation (update)", "author-rollup": "Author rollup (update)"}[phase["name"]]
            posts = f"{phase['meanPosts']:,.4f}".rstrip("0").rstrip(".")
            body_bytes = f"{phase['meanBodyBytes']:,.4f}".rstrip("0").rstrip(".")
            lines.append(f"- {label}: mean {posts} real posts and {body_bytes} stored body bytes per call; "
                         f"{phase['limit']:,} selected {'posts' if phase['kind'] == 'query' else 'topics' if phase['name'] == 'topic-reconciliation' else 'users'}"
                         + (f", {number(phase['meanSummaryRows'])} summary writes." if phase["kind"] != "query" else "."))
        lines.append("")
        row("Operation", "Metric per call", *(NAMES[a] for a in ORDER))
        row("---", "---", *("---:" for _ in ORDER))
        for phase in first["benchmark"]["phases"]:
            key = phase["name"]
            row(key, "Complete instructions", *(number(phases[a][key]["meanInstructions"]) for a in ORDER))
            row("", "Included heap-page charge", *(number(phases[a][key]["meanHeapPageInstructions"]) for a in ORDER))
            row("", "Local RPC p50 / p95 ms", *(f"{quantile(phases[a][key]['wallMillis'], .5):.2f} / {quantile(phases[a][key]['wallMillis'], .95):.2f}" for a in ORDER))
        lines.extend(["", f"Unique persisted summary rows after the measured sequences: {number(first['benchmark']['summaryRows']['topics'])} topics and "
                      f"{number(first['benchmark']['summaryRows']['authors'])} authors. Repeated/overlapping windows still perform all reported writes.", ""])
    lines.extend(["## Memory capacity and persistence", "",
        "Values below are grown heap / stable capacity in MiB, not live objects or host RSS. Ready is after setup and "
        "heavy conformance; end is immediately after measured operations, before upgrade. IC accounting is a separate "
        "total, not an extra memory component. Motoko capacity growth is an observation, not a measured live-heap "
        "or GC-cause attribution.", ""])
    row("Snapshot", *(NAMES[a] for a in ORDER))
    row("---", *("---:" for _ in ORDER))
    for fixture in ("small", "large"):
        group = {r["arm"]: r for r in runs.values() if r["fixture"] == fixture}
        for key, label in (("populated", "Populated"), ("ready", "Ready"), ("beforeUpgrade", "End")):
            def pair(r):
                metrics = r[key]["status"]["memory_metrics"]
                return f"{mib(metrics['wasm_memory_size'])} / {mib(metrics['stable_memory_size'])}"
            row(f"{fixture.title()} {label.lower()} heap / stable", *(pair(group[a]) for a in ORDER))
        row(f"{fixture.title()} end total IC accounting", *(mib(group[a]["beforeUpgrade"]["status"]["memory_size"]) for a in ORDER))
    lines.extend(["", "Stable, RSX and Motoko all preserve base state and derived summaries on same-code upgrade. "
        "The runner rechecks existing-summary counts and exact previous-summary checksums after replacement, then repeats "
        "audit verification. RSX/Motoko use normal keep-Wasm-memory upgrade with hooks enabled; stable reopens its maps. "
        "Heap intentionally resets. The [offline oracle replay](evidence/heavy-2026-10-21/oracle-replay.json) retains expected "
        "post-upgrade folds; actual success is asserted by the frozen runner and recorded in each result's "
        "`summaryStateVerified` flag, rather than a retained dump of every actor reply.", "",
        "## Artifact and audit record", ""])
    row("Arm", "Raw / common-host gzip bytes", "Wasm SHA-256")
    row("---", "---:", "---")
    for arm in ORDER:
        r = next(r for r in runs.values() if r["arm"] == arm)
        row(NAMES[arm], f"{number(r['wasmBytes'])} / {number(r['gzipBytes'])}", f"`{r['wasmSha256']}`")
    lines.extend(["", "Both fixture sizes select the same Wasm per arm. Exact fixture counts and sampled payload/index "
        "verification precede setup. Expected responses are computed by an independent full host model outside capture; "
        "the runner checks every actual response. Its FNV implementation passes known vectors and a slow BigInt arithmetic crosscheck. Retained offline "
        "replay reproduces every window's work and response digest, final sequence and persisted-summary counts. "
        "All per-execution sums agree with the phase totals and means, without dropped/truncated/missing execution rows. "
        "No-op warmup, management observers, expected-answer construction and validation queries are outside measurement.", ""])
    for name, r in runs.items():
        lines.append(f"- {NAMES[r['arm']]}, {r['fixture']}: [result](evidence/heavy-2026-10-21/results/{name}/result.json).")
    lines.extend(["", "The initial Small heap calibration was rejected: 16 identical requests yielded one actual Wasm "
        "execution and 15 query-cache responses. Final audit windows are distinct: 1,004 posts at Small and 4,096 at Large. "
        "The earlier Large heap run passed but is excluded so the selected heap `-02` runs share the final harness with "
        "all other arms. Both earlier receipts remain in the compact packet; no cached latency or inferred instruction "
        "samples enter these tables.", "",
        "The [manifest](evidence/heavy-2026-10-21/manifest.json) indexes exact results, compressed per-execution/source/build "
        "receipts, frozen contracts and small host oracle/harness sources. All 32 selected compressed and uncompressed raw "
        "trace hashes were checked at capture. App source, Wasm, raw traces, targets and worktrees remain ignored. Original "
        "absolute paths are provenance. Offline arithmetic/oracle checks survive playground removal; rebuilding or full "
        "raw-trace replay requires ignored artifacts. No new benchmark or build was run to publish this report.", "",
        "Validate/regenerate from repository root with "
        "`python3 research/experiments/2026-10-21-forum-comparison/report-heavy.py` "
        "(append `--check` to check without writing). See [experiment notes](../../experiments/2026-10-21-forum-comparison/README.md) "
        "and [measurement guidance](../../../docs/benchmarks.md).", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    content = render(validate())
    if args.check:
        assert REPORT.read_text() == content, "Generated heavy report is stale"
        print("Heavy forum tables current")
    else:
        REPORT.write_text(content)
        print(REPORT)


if __name__ == "__main__":
    main()
