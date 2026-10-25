#!/usr/bin/env python3
"""Validate preserved forum evidence and render tables; no builds or canister calls."""

import argparse
import gzip
import hashlib
import json
import math
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path


ROOT = Path(__file__).resolve().parents[3]
BENCH = ROOT / "research/benchmarks/forum"
EVIDENCE = BENCH / "evidence/2026-10-21"
REPORT = BENCH / "benchmark-2026-10-21.md"
ORDER = ("heap", "stable", "rsx", "motoko")
NAMES = dict(zip(ORDER, ("Upstream heap", "Upstream stable", "RSX Nyxus", "Motoko")))
HASHES = dict(zip(ORDER, (
    "b18b50d95a98ae4acb154b7c2d7b279be853c13479818b96b102f0b20974bf02",
    "ba0dafe2ff78e88e3a27a0c0237f5839e58e18ff5c519e3d8b8829f26782380e",
    "7e88568776490cbce1d26cfd9e54586b55ee90a78608c685bab4c7455f92e02f",
    "2bbe2c874f34e2162f203ef1b61b18ac9de7bd24595a5e4a21226db92fa8868b",
)))


def read(path):
    return json.loads(path.read_bytes())


def validate():
    manifest = read(EVIDENCE / "manifest.json")
    expected = [f"{arm}-benchmark-{size}-{'02' if arm == 'motoko' else '01'}"
                for size in ("small", "large") for arm in ORDER]
    assert manifest["selectedRuns"] == expected
    for name, receipt in manifest["files"].items():
        raw = (EVIDENCE / name).read_bytes()
        assert len(raw) == receipt["bytes"], name
        assert hashlib.sha256(raw).hexdigest() == receipt["sha256"], name
    packet = json.loads(gzip.decompress((EVIDENCE / "receipts.json.gz").read_bytes()))
    runs = {}
    rows_checked = 0
    for name in expected:
        r = read(EVIDENCE / "results" / name / "result.json")
        p = packet["runs"][name]
        assert r["status"] == "PASS" and r["mode"] == "benchmark"
        assert r["wasmSha256"] == HASHES[r["arm"]]
        assert p["sourceBefore"] == p["sourceAfter"], name
        assert r["session"] == p["session"]
        assert p["shutdown"]["temporaryDirectoryRemoved"]
        for label, receipt in p["traces"].items():
            s = receipt["summary"]
            assert s["instructionTotalsComplete"] and s["memoryDetailsComplete"]
            assert not any(s[key] for key in (
                "truncated", "droppedInstructionsIncomplete", "runtimeCostsTruncated",
                "subnetRuntimeCostsTruncated", "runtimeCostTotalsIncomplete",
                "subnetRuntimeCostTotalsIncomplete")), (name, label)
            assert int(s["droppedExecutions"]) == int(s["droppedInstructions"]) == 0
            assert len(s["rows"]) == s["observedExecutions"]
            assert s["serverBinaryHash"] == r["session"]["binarySha256"]
            assert receipt["callError"] is None
            if s["expectedCalls"] is not None:
                assert s["expectedCalls"] == s["observedExecutions"]
                assert s["missingExecutionRows"] == 0 and not s["cacheOrNoWasmExecution"]
            for row in s["rows"]:
                assert row["instructionsAvailable"] and row["memoryAvailable"]
                assert not row["detailTruncated"]
                assert row["attempt"]["status"] == "completed"
                assert not row["attempt"]["slice_details_truncated"]
                assert row["moduleHash"] == r["wasmSha256"]
                assert int(row["pageAccessInstructions"]) <= int(row["instructions"])
            for category, group in s["groups"].items():
                rows = [row for row in s["rows"] if row["category"] == category]
                assert len(rows) == group["executions"]
                for key in ("instructions", "pageAccessInstructions", "accessedPages", "dirtyPages"):
                    assert sum(int(row[key]) for row in rows) == int(group[key]), (name, label, key)
                assert sum(int(row["attempt"]["total_round_instructions"]) for row in rows) == int(group["roundInstructions"])
                assert group["aborted"] == group["unavailableInstructionCounters"] == group["unavailableMemoryDetails"] == 0
            if receipt["beforeCycles"] is not None and receipt["afterCycles"] is not None:
                assert int(receipt["beforeCycles"]) - int(receipt["afterCycles"]) == int(receipt["cycleDebit"])
            rows_checked += len(s["rows"])
        for phase in r["benchmark"]["phases"]:
            s = p["traces"][phase["name"]]["summary"]
            group = s["groups"][phase["kind"]]
            assert group["executions"] == phase["samples"] == len(phase["wallMillis"])
            assert group["instructions"] == phase["instructions"]
            assert group["pageAccessInstructions"] == phase["pageAccessInstructions"]
            assert group["accessedPages"] == phase["accessedHeapPages"]
            assert group["dirtyPages"] == phase["dirtyHeapPages"]
            assert int(phase["instructions"]) / phase["samples"] == phase["meanInstructions"]
            assert int(phase["pageAccessInstructions"]) / phase["samples"] == phase["meanHeapPageInstructions"]
        mixed = r["benchmark"]["mixed"]
        summary = p["traces"]["mixed-discussion"]["summary"]
        assert mixed["groups"] == summary["groups"]
        assert mixed["samples"] * 5 == mixed["publicCalls"] == summary["observedExecutions"]
        assert mixed["groups"]["replicated"]["executions"] == mixed["samples"] * 3
        assert mixed["groups"]["query"]["executions"] == mixed["samples"] * 2
        assert sum(int(g["instructions"]) for g in mixed["groups"].values()) == int(mixed["instructions"])
        assert int(mixed["instructions"]) / mixed["samples"] == mixed["meanInstructions"]
        assert len(mixed["wallMillis"]) == mixed["samples"]
        assert r["upgrade"]["expectedPersistence"] == r["upgrade"]["statePreserved"] == (r["arm"] != "heap")
        assert r["upgrade"]["instructions"] == p["traces"]["same-code-upgrade"]["summary"]["groups"]["replicated"]["instructions"]
        runs[name] = r
    for fixture in ("small", "large"):
        group = [r for r in runs.values() if r["fixture"] == fixture]
        for key in ("config", "populationVerification"):
            assert all(r[key] == group[0][key] for r in group)
        for i, phase in enumerate(group[0]["benchmark"]["phases"]):
            assert len({r["benchmark"]["phases"][i]["responseDigest"] for r in group}) == 1
            assert all((r["benchmark"]["phases"][i]["name"], r["benchmark"]["phases"][i]["kind"], r["benchmark"]["phases"][i]["samples"]) == (phase["name"], phase["kind"], phase["samples"]) for r in group)
        assert len({r["benchmark"]["mixed"]["responseDigest"] for r in group}) == 1
        assert all(r["benchmark"]["finalStats"] == group[0]["benchmark"]["finalStats"] for r in group)
    conformance = [p["result"] for p in packet["conformance"].values()]
    assert len(conformance) == 4
    assert len({r["behavior"]["stateDigest"] for r in conformance}) == 1
    assert all(r["status"] == "PASS" and r["wasmSha256"] == HASHES[r["arm"]] for r in conformance)
    print(f"Validated 8 results, 216 trace summaries, {rows_checked:,} execution rows and 4 matching-artifact conformance receipts")
    return runs


def number(value):
    return f"{Decimal(str(value)).quantize(Decimal('1'), rounding=ROUND_HALF_UP):,}"


def mib(value):
    return f"{int(value) / 1048576:.2f}"


def quantile(values, percentile):
    return sorted(values)[math.ceil(len(values) * percentile) - 1]


def render(runs):
    lines = [
        "# Harbor Forum ordinary operations — 21 October 2026", "",
        "First-round record: the original 25 ordinary operation sequences and five-call discussion interaction. "
        "The later heavy analytics/maintenance extension is outside these artifacts and measurements.", "",
        "Four independently authored applications implement the same frozen logical forum API and business rules. "
        "RSX uses bounded Wire; the other arms use Candid. Upstream Rust uses Rust 1.99.0/ic-cdk 0.20.3 on wasm32 "
        "(stable arm: ic-stable-structures 0.7.2). RSX uses its pinned nightly compiler on wasm64 and Nyxus retained owners. "
        "Motoko uses moc 1.16.1/core 2.6.2 with enhanced orthogonal persistence. Source, compiler, representation and transport "
        "all differ: this whole-application comparison cannot assign a sole memory cause.", "",
        "Population finishes in earlier committed calls. Instructions are complete public-call execution charges from the "
        "pinned PocketIC trace, including wrappers, codec work, cleanup and page fees. Queries and replicated updates are "
        "identified separately; scheduler-only accounting is not added. No-op is reported without subtraction. "
        "The five-call interaction contains two queries and three updates.", "",
        "Wall times are local sequential PocketIC RPC times with memory tracing enabled, including host/client overhead; "
        "they are neither production throughput nor mainnet latency. Heap/stable bytes measure grown capacity and IC "
        "accounting, not live allocations or host RSS. Query dirty-range reporting differs from updates.", "",
        "Generated from eight explicitly selected [result records and receipts](evidence/2026-10-21/manifest.json). "
        "[Interpretation and failed attempts](../../experiments/2026-10-21-forum-comparison/README.md) describe the experiment; "
        "[measurement guidance](../../../docs/benchmarks.md) defines current practice.",
    ]

    def row(*cells):
        lines.append("| " + " | ".join(map(str, cells)) + " |")

    def table(title):
        lines.extend(["", f"### {title}", ""])
        row("Operation", *(NAMES[a] for a in ORDER))
        row("---", *("---:" for _ in ORDER))

    for fixture in ("small", "large"):
        group = {r["arm"]: r for r in runs.values() if r["fixture"] == fixture}
        first = group["heap"]
        lines.extend(["", f"## {fixture.title()} populated forum", ""])
        row("Initial records", "Users", "Categories", "Topics", "Posts", "Likes")
        row("---", *("---:" for _ in range(5)))
        row("Exact fixture counts", *(first["config"][k] for k in ("users", "categories", "topics", "posts", "likes")))
        lines.append("")
        row("Deployment", *(NAMES[a] for a in ORDER))
        row("---", *("---:" for _ in ORDER))
        def metric(label, get):
            row(label, *(get(group[a]) for a in ORDER))
        metric("Raw Wasm bytes", lambda r: number(r["wasmBytes"]))
        metric("Gzip Wasm bytes", lambda r: number(r["gzipBytes"]))
        for kind in ("wasm", "stable"):
            key = f"{kind}_memory_size"
            label = "heap" if kind == "wasm" else kind
            metric(f"Installed {label} capacity, MiB", lambda r: mib(r["installed"]["status"]["memory_metrics"][key]))
            metric(f"Populated {label} capacity, MiB", lambda r: mib(r["populated"]["status"]["memory_metrics"][key]))
            metric(f"Population {label} growth, MiB", lambda r: mib(int(r["populated"]["status"]["memory_metrics"][key]) - int(r["installed"]["status"]["memory_metrics"][key])))
        metric("Populated total IC accounting, MiB", lambda r: mib(r["populated"]["status"]["memory_size"]))
        metric("Same-code upgrade retains state", lambda r: "Yes" if r["upgrade"]["statePreserved"] else "No (expected)")
        phases = {a: {p["name"]: p for p in r["benchmark"]["phases"]} for a, r in group.items()}
        table("Mean complete instructions per public call")
        for p in first["benchmark"]["phases"]:
            kind = "query" if p["kind"] == "query" else "update"
            row(f"{p['name']} ({kind}, n={p['samples']})", *(number(phases[a][p["name"]]["meanInstructions"]) for a in ORDER))
        row("Five-call discussion interaction (n=32)", *(number(group[a]["benchmark"]["mixed"]["meanInstructions"]) for a in ORDER))
        table("Local RPC wall latency, p50 / p95 ms")
        for name in ("noop", "reply", "topic-read", "category-feed", "dashboard", "mixed"):
            arrays = [group[a]["benchmark"]["mixed"]["wallMillis"] if name == "mixed" else phases[a][name]["wallMillis"] for a in ORDER]
            row("Five-call discussion interaction" if name == "mixed" else name, *(f"{quantile(v, .5):.2f} / {quantile(v, .95):.2f}" for v in arrays))
        table("Mean exported heap-page charge per public call")
        for name in ("noop", "reply", "post-edit-grow", "post-get", "topic-read", "author-posts", "dashboard"):
            row(name, *(number(phases[a][name]["meanHeapPageInstructions"]) for a in ORDER))
        lines.extend(["", "These exported heap-page charges are already included in complete instructions. Stable-source page "
                      "charges remain included in complete instructions but are absent from this export, so subtraction does not isolate CPU work."])
    lines.extend(["", "## Verification and provenance", "",
        "Each selected run passes exact fixture-count checks, sampled payload/index verification (32 users, 32 topics, "
        "320 posts), unchanged source/Wasm checks and its same-code upgrade expectation. Separate conformance receipts "
        "cover every Small user/topic/post and business rejection/mutation checks on each exact selected artifact. "
        "Operation response digests, mixed response digests and final state counts match across arms at each size. "
        "This does not constitute exhaustive verification of every Large row/edge.", "",
        "All calls use distinct ordinary arguments/callers as prescribed by the harness. One untimed no-op precedes each "
        "sequence. Missing execution rows/query-cache hits reject a measured sequence. The mixed interaction reads a topic, "
        "likes a post, replies, marks read and reads the new reply. Samples describe one controlled local run per artifact/fixture; "
        "they are not independent deployment repetitions.", ""])
    for name, r in runs.items():
        lines.append(f"- {NAMES[r['arm']]}, {r['fixture']}: [result](evidence/2026-10-21/results/{name}/result.json), Wasm SHA-256 `{r['wasmSha256']}`.")
    lines.extend(["", "The [compact packet](evidence/2026-10-21/receipts.json.gz) retains per-execution counters, trace hashes, "
        "source inventories, build/toolchain identities, matching-artifact conformance and failed-attempt receipts. "
        "At publication, all 216 selected raw trace exports matched their compressed/uncompressed receipt hashes. "
        "Raw traces, Wasm, app sources, targets and temporary worktrees stay ignored. Original absolute paths inside receipts "
        "are provenance; future arithmetic/table checks require only this retained packet, while rebuilding or full raw-trace "
        "replay requires the playground. The pinned binary hash identifies the measured server; a reviewed IC checkout is not "
        "claimed to be its exact build source.", "",
        "Regenerate/validate from the repository root: "
        "`python3 research/experiments/2026-10-21-forum-comparison/report.py` "
        "(append `--check` to validate without writing).", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    rendered = render(validate())
    if args.check:
        assert REPORT.read_text() == rendered, "Generated forum report is stale"
        print("Forum comparison tables current")
    else:
        REPORT.write_text(rendered)
        print(REPORT.relative_to(ROOT))


if __name__ == "__main__":
    main()
