#!/usr/bin/env python3
"""Validate retained 10x forum evidence and render its report; no canister calls."""

import argparse
import base64
import gzip
import hashlib
import json
import subprocess
import sys

sys.dont_write_bytecode = True
from report import BENCH, NAMES, ORDER, mib, number, quantile


EVIDENCE = BENCH / "evidence/scale10-2026-10-21"
REPORT = BENCH / "benchmark-scale10-2026-10-21.md"
HASHES = dict(zip(ORDER, (
    "2f7572233bc74915e732486432b78828fcf45efde5eff4ed7db4a52c356c8937",
    "ffd3c142a3724b14d83a19f82c69c444e88198ab46134f55d82fbbffec52bf5c",
    "9f19d5e4d8a9970cf892680bfe7a589f3e7ee941394471203947aa4c7950fa38",
    "74b5022ba83f834b2f7330f8cd2f432be2c778ddcd3b83ea2ddb9b3f5b5cc29c",
)))
CONFIG = dict(zip(("users", "categories", "topics", "posts", "likes"),
                  ("100000", "640", "100000", "1000000", "3000000")))
SERVER_SHA = "2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f"


def read(path):
    return json.loads(path.read_bytes())


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()).hexdigest()


def sources(value, prefix):
    return {path.removeprefix(prefix): sha for path, sha in value.items()}


def seed_stats(config):
    return {**config, "watches": "0", "read_positions": "0", "sequence": "0",
            **{f"next_{singular}": str(int(config[plural]) + 1) for singular, plural in (
                ("user", "users"), ("category", "categories"), ("topic", "topics"), ("post", "posts"))}}


def check_trace(receipt, wasm, server):
    s = receipt["summary"]
    assert receipt["callError"] is None and s["serverBinaryHash"] == server
    assert s["instructionTotalsComplete"] and s["memoryDetailsComplete"]
    assert not any(s[key] for key in ("truncated", "droppedInstructionsIncomplete", "runtimeCostsTruncated",
        "subnetRuntimeCostsTruncated", "runtimeCostTotalsIncomplete", "subnetRuntimeCostTotalsIncomplete"))
    assert int(s["droppedExecutions"]) == int(s["droppedInstructions"]) == 0
    assert len(s["rows"]) == s["observedExecutions"]
    if s["expectedCalls"] is not None:
        assert s["expectedCalls"] == s["observedExecutions"]
        assert not s["cacheOrNoWasmExecution"] and s["missingExecutionRows"] == 0
    for row in s["rows"]:
        assert row["moduleHash"] == wasm and row["instructionsAvailable"] and row["memoryAvailable"]
        assert not row["detailTruncated"] and not row["attempt"]["slice_details_truncated"]
        assert row["attempt"]["status"] == "completed"
        assert int(row["pageAccessInstructions"]) <= int(row["instructions"])
    for category, group in s["groups"].items():
        rows = [row for row in s["rows"] if row["category"] == category]
        assert len(rows) == group["executions"]
        for key in ("instructions", "pageAccessInstructions", "accessedPages", "dirtyPages"):
            assert sum(int(row[key]) for row in rows) == int(group[key])
        assert sum(int(row["attempt"]["total_round_instructions"]) for row in rows) == int(group["roundInstructions"])
        assert group["aborted"] == group["unavailableInstructionCounters"] == group["unavailableMemoryDetails"] == 0
    assert int(receipt["beforeCycles"]) - int(receipt["afterCycles"]) == int(receipt["cycleDebit"])
    return len(s["rows"])


def check_suite(suite, receipts, wasm, server, heavy=False):
    assert suite["status"] == "PASS" and suite["wasmSha256"] == wasm
    phases = suite["benchmark"]["phases"]
    assert len(phases) == (3 if heavy else 25)
    checked = 0
    for p in phases:
        receipt = receipts[p["name"]]
        checked += check_trace(receipt, wasm, server)
        group = receipt["summary"]["groups"][p["kind"]]
        assert group["executions"] == p["samples"] == len(p["wallMillis"])
        assert p["samples"] == (16 if heavy else 32 if p["name"] == "dashboard" else 64)
        for key in ("instructions", "pageAccessInstructions"):
            assert group[key] == p[key]
        assert group["accessedPages"] == p["accessedHeapPages"] and group["dirtyPages"] == p["dirtyHeapPages"]
        assert int(p["instructions"]) / p["samples"] == p["meanInstructions"]
        assert int(p["pageAccessInstructions"]) / p["samples"] == p["meanHeapPageInstructions"]
        assert p["cycleDebit"] == receipt["cycleDebit"]
        if heavy:
            for key, mean in (("posts", "meanPosts"), ("bytes", "meanBodyBytes"), ("summaryRows", "meanSummaryRows")):
                assert sum(int(work[key]) for work in p["work"]) / p["samples"] == p[mean]
            if p["kind"] == "query":
                assert len(set(p["windows"])) == p["samples"]
    if not heavy:
        mixed = suite["benchmark"]["mixed"]
        receipt = receipts["mixed-discussion"]
        checked += check_trace(receipt, wasm, server)
        assert mixed["groups"] == receipt["summary"]["groups"]
        assert mixed["samples"] == len(mixed["wallMillis"]) == 32 and mixed["publicCalls"] == 160
        assert mixed["groups"]["replicated"]["executions"] == 96 and mixed["groups"]["query"]["executions"] == 64
        assert sum(int(g["instructions"]) for g in mixed["groups"].values()) == int(mixed["instructions"])
        assert int(mixed["instructions"]) / 32 == mixed["meanInstructions"]
    checked += check_trace(receipts["same-code-upgrade"], wasm, server)
    assert suite["upgrade"]["instructions"] == receipts["same-code-upgrade"]["summary"]["groups"]["replicated"]["instructions"]
    return checked


def validate():
    manifest = read(EVIDENCE / "manifest.json")
    assert manifest["publicationStatus"] == "finished", "Only terminal, selected attempts can be published"
    for name, info in manifest["files"].items():
        raw = (EVIDENCE / name).read_bytes()
        assert len(raw) == info["bytes"] and hashlib.sha256(raw).hexdigest() == info["sha256"], name
    packet = json.loads(gzip.decompress((EVIDENCE / "receipts.json.gz").read_bytes()))
    records = {name: read(EVIDENCE / info["path"]) for name, info in manifest["records"].items()}
    assert {r["session"]["binarySha256"] for r in records.values()} == {SERVER_SHA}
    scale = {records[name]["arm"]: records[name] for name in manifest["selectedScaleRuns"]}
    baseline = {records[name]["arm"]: records[name] for name in manifest["ordinaryBaselineRuns"]}
    scale_cases = [r for name, r in records.items() if r["mode"] == "scale" and manifest["records"][name]["role"] != "alternative-baseline"]
    assert set(scale) == set(baseline) == set(ORDER)
    prefix = manifest["originalAbsoluteRoot"].rstrip("/") + "/"
    checked, captures = 0, 0
    for name, r in records.items():
        p = packet["runs"][name]
        assert r["status"] in ("PASS", "FAIL") and r["wasmSha256"] == HASHES[r["arm"]]
        assert p["sourceBefore"] == p["sourceAfter"] and "sourceGuardError" not in r
        before = sources(p["sourceBefore"], prefix)
        for path in (EVIDENCE / "inputs").rglob("*"):
            if path.is_file():
                rel = str(path.relative_to(EVIDENCE / "inputs"))
                if rel in before:
                    assert hashlib.sha256(path.read_bytes()).hexdigest() == before[rel], (name, rel)
        assert p["session"] == r["session"] and p["shutdown"]["temporaryDirectoryRemoved"]
        assert not r["session"]["settings"]["application"][0]["enableBenchmarkingInstructionLimits"]
        if r["mode"] == "benchmark":
            assert r["status"] == "PASS" and r["fixture"] == "large"
            assert r["config"] == {key: str(int(value) // 10) for key, value in CONFIG.items()}
            assert r["population"]["stats"] == seed_stats(r["config"])
            checked += check_suite(r, p["traces"], r["wasmSha256"], r["session"]["binarySha256"])
            captures += 27
            continue
        assert r["mode"] == "scale"
        is_control = manifest["records"][name]["role"] == "alternative-baseline"
        assert r["config"] == ({key: str(int(value) // 10) for key, value in CONFIG.items()} if is_control else CONFIG)
        flags = r["sourceFlags"]
        assert flags["singlePopulation"] and flags["ordinaryAndHeavyStartFromSameSeed"]
        assert flags["seedBatchMaximum"] == 500 and not flags["populationTraced"]
        assert flags["normalApplicationInstructionLimits"] and not flags["instructionProfiling"]
        assert flags["snapshotCallsOutsideCaptures"]
        assert int(r["installed"]["status"]["settings"]["wasm_memory_limit"]) == int(flags["wasmMemoryLimit"])
        if r["status"] == "FAIL":
            assert r["failedStage"] and r["error"]
        else:
            assert r["population"]["status"] == "PASS" and r["population"]["batches"] == (841 if is_control else 8402)
            assert r["population"]["lastSuccessfulStats"] == seed_stats(r["config"])
            snapshots = r["snapshots"]
            assert snapshots["restoreVerified"] and snapshots["deleted"]
            assert snapshots["restoredPopulationVerification"] == r["populationVerification"]
            assert int(snapshots["afterDelete"]["status"]["memory_metrics"]["snapshots_size"]) == 0
            assert [call["method"] for call in snapshots["calls"]] == [
                "stop_canister", "take_canister_snapshot", "list_canister_snapshots", "start_canister",
                "stop_canister", "load_canister_snapshot", "start_canister", "delete_canister_snapshot", "list_canister_snapshots"]
            for call in snapshots["calls"]:
                assert call["status"] == "PASS"
                assert hashlib.sha256(base64.b64decode(call["responseBase64"])).hexdigest() == call["responseSha256"]
            assert r["ordinary"]["baselineStatsDigest"] == r["heavy"]["baselineStatsDigest"] == snapshots["baseline"]["statsDigest"]
            assert snapshots["baseline"]["statsDigest"] == digest(seed_stats(r["config"]))
        for suite_name in ("ordinary", "heavy"):
            suite = r.get(suite_name, {})
            if suite.get("status") != "PASS":
                continue
            receipts = {label.split("/", 1)[1]: value for label, value in p["traces"].items() if label.startswith(suite_name + "/")}
            checked += check_suite(suite, receipts, r["wasmSha256"], r["session"]["binarySha256"], suite_name == "heavy")
            captures += 4 if suite_name == "heavy" else 27
            persistent = r["arm"] != "heap"
            assert suite["upgrade"]["expectedPersistence"] == suite["upgrade"]["statePreserved"] == persistent
            if persistent:
                assert suite["upgrade"]["before"] == suite["upgrade"]["after"]
            if suite_name == "heavy":
                assert suite["upgrade"]["summaryStateVerified"] == persistent
                assert int(suite["ready"]["status"]["memory_metrics"]["snapshots_size"]) == 0
    alternative_controls = [records[name] for name in manifest.get("alternativeBaselineRuns", {}).values()]
    for kind, suites in (("ordinary baseline", list(baseline.values()) + [r["ordinary"] for r in alternative_controls]),
                         *((kind, [r[kind] for r in scale_cases if r.get(kind, {}).get("status") == "PASS"])
                           for kind in ("ordinary", "heavy"))):
        if not suites:
            continue
        first = suites[0]
        assert all(s["benchmark"]["finalStats"] == first["benchmark"]["finalStats"] for s in suites), kind
        for i, phase in enumerate(first["benchmark"]["phases"]):
            keys = ("name", "method", "kind", "samples", "responseDigest") + (("limit", "windows", "work") if kind == "heavy" else ())
            assert all(all(s["benchmark"]["phases"][i][key] == phase[key] for key in keys) for s in suites), (kind, phase["name"])
        if kind != "heavy":
            assert all(s["benchmark"]["mixed"]["responseDigest"] == first["benchmark"]["mixed"]["responseDigest"] for s in suites)
    heavy_ref = manifest["reusedHeavyEvidence"]
    ref = (EVIDENCE / heavy_ref["directory"]).resolve()
    assert hashlib.sha256((ref / "manifest.json").read_bytes()).hexdigest() == heavy_ref["manifestSha256"]
    ref_manifest = read(ref / "manifest.json")
    for name in heavy_ref["runs"]:
        path = f"results/{name}/result.json"
        raw = (ref / path).read_bytes()
        assert len(raw) == ref_manifest["files"][path]["bytes"]
        assert hashlib.sha256(raw).hexdigest() == ref_manifest["files"][path]["sha256"]
    heavy_base = {read(ref / "results" / name / "result.json")["arm"]: read(ref / "results" / name / "result.json") for name in heavy_ref["runs"]}
    assert set(heavy_base) == set(ORDER)
    for arm, r in heavy_base.items():
        assert r["status"] == "PASS" and r["fixture"] == "large" and r["wasmSha256"] == scale[arm]["wasmSha256"]
        assert r["session"]["binarySha256"] == SERVER_SHA
        assert r["installed"]["status"]["settings"]["wasm_memory_limit"] == scale[arm]["sourceFlags"]["wasmMemoryLimit"]
        assert baseline[arm]["installed"]["status"]["settings"]["wasm_memory_limit"] == scale[arm]["sourceFlags"]["wasmMemoryLimit"]
    for target, control in manifest.get("alternativeBaselineRuns", {}).items():
        r, b = records[target], records[control]
        assert r["wasmSha256"] == b["wasmSha256"] and r["sourceFlags"]["wasmMemoryLimit"] == b["sourceFlags"]["wasmMemoryLimit"]
        assert b["status"] == "PASS" and b["ordinary"]["status"] == b["heavy"]["status"] == "PASS"
        for phase, old in zip(b["heavy"]["benchmark"]["phases"], heavy_base[b["arm"]]["benchmark"]["phases"], strict=True):
            for key in ("name", "method", "kind", "samples", "limit", "windows", "work", "responseDigest"):
                assert phase[key] == old[key], (control, key)
    if any(r.get("heavy", {}).get("status") == "PASS" for r in scale_cases):
        oracle = json.loads(subprocess.check_output(["node", str(EVIDENCE / "replay-oracle.mjs")]))
        assert oracle == read(EVIDENCE / "oracle-replay.json")
        model = oracle["scale10"]
        assert next(p for p in model["phases"] if p["name"] == "content-audit")["meanCategoryRows"] == 410.375
        for r in scale_cases:
            suite = r.get("heavy", {})
            if suite.get("status") == "PASS":
                assert suite["conformance"] == model["conformance"]
                assert suite["benchmark"]["summaryRows"] == model["summaryRows"]
                assert suite["benchmark"]["finalStats"]["sequence"] == model["finalSequence"]
                for phase, expected in zip(suite["benchmark"]["phases"], model["phases"], strict=True):
                    assert phase["name"] == expected["name"] and phase["responseDigest"] == expected["responseDigest"] and phase["work"] == expected["work"]
    print(f"Validated {len(scale_cases)} terminal scale attempts, matched default/alternative controls, {captures} complete captures and {checked:,} execution rows")
    return manifest, records, scale, baseline, heavy_base


def exact(value):
    return f"{value:,.6f}".rstrip("0").rstrip(".")


def render(manifest, records, scale, baseline, heavy_base):
    default_passes = sum(r["status"] == "PASS" for r in scale.values())
    outcome = ("All four implementations complete the full dataset, both measured suites and separate same-code upgrade checks "
               "with the default configured 3 GiB Wasm limit." if default_passes == 4 else
               f"{default_passes} of four default-limit attempts complete; terminal failures are preserved below.")
    scale, baseline, heavy_base = dict(scale), dict(baseline), dict(heavy_base)
    for name in manifest.get("additionalAttempts", []):
        r = records[name]
        if r["mode"] == "scale":
            scale[name] = r
            control = records[manifest["alternativeBaselineRuns"][name]]
            baseline[name] = control["ordinary"]
            heavy_base[name] = control["heavy"]
    order = tuple(scale)
    labels = {arm: NAMES[scale[arm]["arm"]] + f" ({int(scale[arm]['sourceFlags']['wasmMemoryLimit']) / 1073741824:g} GiB)" for arm in order}
    lines = ["# Harbor Forum at one million posts — 21 October 2026", "", outcome, "",
        "The seed is 100,000 users, 640 categories, 100,000 topics, 1,000,000 posts and 3,000,000 likes: "
        "ten times each Large-fixture count. The dataset is not reduced after a failure. All 25 ordinary sequences, "
        "the five-call interaction and three heavy operations use the frozen 23-method artifacts from the "
        "[heavy round](benchmark-heavy-2026-10-21.md). Ordinary scaling ratios use new 100,000-post controls built "
        "from those exact artifacts; the earlier 20-method ordinary artifacts are excluded from ratios.", "",
        "RSX uses native Wire/wasm64 against SDK `e3a34291`; upstream Rust uses Candid/wasm32 with Rust 1.99.0 and "
        "ic-cdk 0.20.3 (stable: ic-stable-structures 0.7.2). Motoko uses Candid, moc 1.16.1/core 2.6.2, EOP and "
        "memory64. The default benchmark Wasm limit is 3 GiB. Any explicit alternative limit is named in the tables "
        "and retained settings receipts; normal query/update instruction limits are unchanged. The separate 6 GiB "
        "Motoko case uses its own same-limit 100,000-post controls for both ordinary and heavy ratios.", "",
        "Complete instructions include public wrappers, codecs, text/hash/join work, cleanup and page charges. "
        "The separately exported heap-page charge is included already; stable-source charges are not exported "
        "separately, so subtraction does not isolate CPU. Independent code, representations, compiler and transport "
        "differences prevent attributing the result solely to memory. RPC percentiles are local sequential PocketIC "
        "wall times with tracing/client overhead, not mainnet latency or production throughput. Calls are sequential "
        "within each run; sibling runs overlap on the host, so timing remains a local diagnostic.", "",
        "Population occurs once, outside tracing, in committed batches of at most 500, with periodic capacity/status "
        "receipts. `seed_batch` is not a timed phase. The ordinary `stats-read` phase is timed; other setup/validation "
        "stats queries are outside capture. A controller snapshot preserves the pristine seeded baseline. Ordinary measurements and their "
        "explicit same-code upgrade check run first; loading and verifying that baseline, then deleting its snapshot, "
        "precedes heavy setup and measurements. Snapshot restore is a management operation, not an upgrade/KEEP test. "
        "Snapshot storage appears separately below because it increases IC total accounting while the ordinary suite runs.", "",
        "## Population and admission", ""]

    def row(*cells):
        lines.append("| " + " | ".join(map(str, cells)) + " |")

    row("Selected arm / limit", "Outcome", "Committed seed batches", "Recorded seed posts / likes")
    row("---", "---", "---:", "---:")
    for arm in order:
        r = scale[arm]
        stats = r["population"].get("lastSuccessfulStats") or r.get("failureStats", {})
        row(labels[arm], r["status"] if r["status"] == "PASS" else f"FAIL: {r['failedStage']}", number(r["population"]["batches"]),
            f"{number(stats.get('posts', 0))} / {number(stats.get('likes', 0))}")
    attempts = [r for name, r in records.items() if manifest["records"][name]["role"] != "ordinary-baseline" and r["status"] == "FAIL"]
    for r in attempts:
        request = r["population"].get("inFlightRequest") or {}
        stats = r.get("failureStats") or r["population"].get("lastSuccessfulStats") or {}
        inspection = r.get("failureInspection") or r["population"].get("lastCapacity") or r["installed"]
        metrics = inspection["status"]["memory_metrics"]
        lines.extend(["", f"{NAMES[r['arm']]} failed at `{r['failedStage']}` with a "
            f"{int(r['sourceFlags']['wasmMemoryLimit']) / 1073741824:g} GiB setting. The in-flight seed request was "
            f"`{json.dumps(request, separators=(',', ':'))}`. Last committed stats: `{json.dumps(stats, sort_keys=True, separators=(',', ':'))}`. "
            f"Failure inspection heap/stable capacity: {mib(metrics['wasm_memory_size'])}/{mib(metrics['stable_memory_size'])} MiB. "
            f"Error: `{r['error'].splitlines()[0]}`. Unfinished phases produce no inferred samples."])
    lines.extend(["", "## Ordinary operations", "",
        "Cells contain exact instruction mean per complete call, followed by the ratio to the matched 100,000-post "
        "ordinary control. A tenfold database does not imply tenfold per-call work: page limits and requests remain bounded. "
        "Queries and updates are identified; no-op is reported without subtraction.", ""])
    row("Operation", *(labels[arm] for arm in order))
    row("---", *("---:" for _ in order))
    template = baseline["heap"]["benchmark"]["phases"]
    for phase in template:
        key = phase["name"]
        cells = []
        for arm in order:
            suite = scale[arm].get("ordinary", {})
            if suite.get("status") != "PASS":
                cells.append("—")
                continue
            p = next(p for p in suite["benchmark"]["phases"] if p["name"] == key)
            b = next(p for p in baseline[arm]["benchmark"]["phases"] if p["name"] == key)
            cells.append(f"{exact(p['meanInstructions'])} ({p['meanInstructions'] / b['meanInstructions']:.3f}×)")
        row(f"{key} ({'query' if phase['kind'] == 'query' else 'update'}, n={phase['samples']})", *cells)
    row("Five-call interaction (n=32)", *(f"{exact(scale[arm]['ordinary']['benchmark']['mixed']['meanInstructions'])} "
        f"({scale[arm]['ordinary']['benchmark']['mixed']['meanInstructions'] / baseline[arm]['benchmark']['mixed']['meanInstructions']:.3f}×)"
        if scale[arm].get("ordinary", {}).get("status") == "PASS" else "—" for arm in order))
    heap = scale["heap"].get("ordinary", {})
    if heap.get("status") == "PASS":
        examples = []
        for name in ("noop", "reply", "post-get"):
            p = next(p for p in heap["benchmark"]["phases"] if p["name"] == name)
            examples.append(f"`{name}` {exact(p['meanInstructions'])} total / {exact(p['meanHeapPageInstructions'])} heap-page instructions "
                            f"({100 * p['meanHeapPageInstructions'] / p['meanInstructions']:.2f}%)")
        lines.extend(["", "Selected heap examples are dominated by exported page charges: " + "; ".join(examples) + ". "
            "The literal no-op body reads no application state. These complete endpoint costs do not establish a full-heap scan "
            "or isolate collection costs; no-op is not a universal fee to subtract. Assigning individual pages to Candid, "
            "the allocator or another layer requires attribution profiling."])
    lines.extend(["", "### Local ordinary RPC wall latency, p50 / p95 ms", ""])
    row("Operation", *(labels[arm] for arm in order))
    row("---", *("---:" for _ in order))
    for key in [p["name"] for p in template] + ["mixed"]:
        cells = []
        for arm in order:
            suite = scale[arm].get("ordinary", {})
            if suite.get("status") != "PASS":
                cells.append("—")
                continue
            p = suite["benchmark"]["mixed"] if key == "mixed" else next(p for p in suite["benchmark"]["phases"] if p["name"] == key)
            cells.append(f"{quantile(p['wallMillis'], .5):.2f} / {quantile(p['wallMillis'], .95):.2f}")
        row("Five-call interaction" if key == "mixed" else key, *cells)
    lines.extend(["", "## Heavy operations", "",
        "All heavy calls use 16 samples. Ratios reuse the exact-artifact 100,000-post heavy receipts, not rebuilt controls. "
        "Real ordinary edits, moderation, likes, watch/read activity and eight replies precede this suite on the restored "
        "baseline. Maintenance scans full stored bodies and indexes, then rewrites complete persistent summaries. "
        "With 16 samples, nearest-rank p95 equals the maximum. Content audit still scans 4,096 posts per call, "
        "but mean body bytes grow from 2,141,882.125 to 2,145,666.25, and returned category groups from 64 to "
        "410.375 as configured categories grow 64→640. Its end-to-end ratio includes greater aggregation and "
        "reply encoding work; it is not identical-work storage isolation.", ""])
    row("Operation / metric", *(labels[arm] for arm in order))
    row("---", *("---:" for _ in order))
    for base_phase in heavy_base["heap"]["benchmark"]["phases"]:
        key = base_phase["name"]
        phases = {arm: next((p for p in scale[arm].get("heavy", {}).get("benchmark", {}).get("phases", []) if p["name"] == key), None)
                  if scale[arm].get("heavy", {}).get("status") == "PASS" else None for arm in order}
        row(f"{key}: complete instructions (ratio)", *(f"{exact(phases[arm]['meanInstructions'])} "
            f"({phases[arm]['meanInstructions'] / next(p for p in heavy_base[arm]['benchmark']['phases'] if p['name'] == key)['meanInstructions']:.3f}×)"
            if phases[arm] else "—" for arm in order))
        row("Included heap-page charge", *(exact(phases[arm]["meanHeapPageInstructions"]) if phases[arm] else "—" for arm in order))
        row("Local RPC p50 / p95 ms", *(f"{quantile(phases[arm]['wallMillis'], .5):.2f} / {quantile(phases[arm]['wallMillis'], .95):.2f}" if phases[arm] else "—" for arm in order))
        p = next((p for p in phases.values() if p), None)
        if p:
            row("Mean real posts / body bytes / summary writes", *(f"{exact(phases[arm]['meanPosts'])} / {exact(phases[arm]['meanBodyBytes'])} / {exact(phases[arm]['meanSummaryRows'])}" if phases[arm] else "—" for arm in order))
    lines.extend(["", "## Memory, snapshots and upgrades", "",
        "Capacities are MiB, not live allocation or host RSS. Each cell shows grown heap / stable / snapshot storage / "
        "total IC accounting. Total accounting includes snapshots; it must not be presented as application heap. "
        "Populated is before the snapshot; ordinary end is before its explicit upgrade; heavy end is before its own upgrade "
        "and after snapshot deletion.", ""])
    row("Measurement boundary", *(labels[arm] for arm in order))
    row("---", *("---:" for _ in order))
    for label, controls in (("Matched 100k ordinary end", baseline), ("Matched 100k heavy end", heavy_base)):
        cells = []
        for arm in order:
            status = controls[arm]["beforeUpgrade"]["status"]
            m = status["memory_metrics"]
            cells.append(" / ".join(mib(value) for value in (m["wasm_memory_size"], m["stable_memory_size"], m["snapshots_size"], status["memory_size"])))
        row(label, *cells)
    for label, suite, key in (("Populated", None, "populated"), ("Ordinary ready", "ordinary", "ready"),
        ("Ordinary end", "ordinary", "beforeUpgrade"), ("Heavy ready", "heavy", "ready"), ("Heavy end", "heavy", "beforeUpgrade")):
        cells = []
        for arm in order:
            r = scale[arm] if suite is None else scale[arm].get(suite, {})
            if key not in r:
                cells.append("—")
                continue
            status = r[key]["status"]
            m = status["memory_metrics"]
            cells.append(" / ".join(mib(value) for value in (m["wasm_memory_size"], m["stable_memory_size"], m["snapshots_size"], status["memory_size"])))
        row(label, *cells)
    for kind, controls in (("ordinary", baseline), ("heavy", heavy_base)):
        cells = []
        for arm in order:
            suite = scale[arm].get(kind, {})
            if suite.get("status") != "PASS":
                cells.append("—")
                continue
            current = suite["beforeUpgrade"]["status"]["memory_metrics"]
            control = controls[arm]["beforeUpgrade"]["status"]["memory_metrics"]
            cells.append(" / ".join(mib(int(current[key]) - int(control[key])) for key in ("wasm_memory_size", "stable_memory_size")))
        row(f"{kind.title()} 1M−100k end heap / stable growth", *cells)
    row("Ordinary / heavy same-code state persistence", *(" / ".join(
        "Yes" if scale[arm].get(kind, {}).get("upgrade", {}).get("statePreserved") else
        "No (expected)" if scale[arm]["arm"] == "heap" and scale[arm].get(kind, {}).get("status") == "PASS" else "—"
        for kind in ("ordinary", "heavy")) for arm in order))
    row("Same-code hook instructions: ordinary / heavy", *(" / ".join(
        number(scale[arm][kind]["upgrade"]["instructions"]) if scale[arm].get(kind, {}).get("status") == "PASS" else "—"
        for kind in ("ordinary", "heavy")) for arm in order))
    lines.extend(["", "Both explicit upgrades compare logical stats and the last seeded post on persistent arms. "
        "The heavy upgrade additionally checks previous-row folds for the first three topic and three author summaries, "
        "plus a 32-post audit. This samples persisted summary state rather than exhaustively reading all 2,048 topic "
        "and 4,096 author summaries. Heap deliberately resets on replacement; its zero hook counter means no recorded "
        "Wasm lifecycle hooks, not a free persistent upgrade. Hook counters exclude compilation and management work. "
        "Snapshot load independently restores the seed "
        "and is followed by exact stats/post and sampled payload/index checks. Take/load/delete, compilation and snapshot "
        "storage charges occur outside application captures. Small calibration verifies this protocol on the measured "
        "PocketIC binary; reviewed local IC source is not claimed to be that binary's exact build source. "
        "The [bounded IC/artifact review](evidence/scale10-2026-10-21/inputs/measurement/scale-ic.md) verifies "
        "Motoko memory64, documents the configured limit versus address-mode ceiling and the EOP GC heuristic, "
        "and separates source facts from actual run outcomes.", "",
        "## Provenance and verification", "",
        "The [manifest](evidence/scale10-2026-10-21/manifest.json) retains exact selected results/failures, "
        "same-artifact ordinary controls, per-execution/source/snapshot receipts, calibration and small frozen host/spec "
        "sources. Matching returned business digests, final state counts, complete execution sums, means, page charges "
        "and local percentile arithmetic are checked offline. Heavy oracle replay also checks known FNV vectors, "
        "slow BigInt arithmetic, work/checksums and expected persisted-summary folds. Sources/artifacts remain unchanged "
        "within every run. Population and Large-row verification are sampled rather than exhaustive.", ""])
    for name in manifest["selectedScaleRuns"] + manifest["ordinaryBaselineRuns"] + manifest.get("additionalAttempts", []) + list(manifest.get("alternativeBaselineRuns", {}).values()):
        info = manifest["records"][name]
        lines.append(f"- `{name}`: [{records[name]['status']} record](evidence/scale10-2026-10-21/{info['path']}).")
    lines.extend(["", "Raw traces, app source, Wasm, targets and worktrees stay ignored. Original absolute paths are provenance. "
        "The compact retained evidence supports arithmetic, source-identity and oracle replay after playground removal; "
        "rebuilding or full raw-trace replay requires ignored artifacts. Publication performs no builds or canister runs.", "",
        "Validate/regenerate with `python3 research/experiments/2026-10-21-forum-comparison/report-scale.py` "
        "(append `--check` to validate without writing). [Experiment notes](../../experiments/2026-10-21-forum-comparison/README.md) "
        "and [measurement guidance](../../../docs/benchmarks.md) define the surrounding scope.", ""])
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    content = render(*validate())
    if args.check:
        assert REPORT.read_text() == content, "Generated scale report is stale"
        print("Scale forum tables current")
    else:
        REPORT.write_text(content)
        print(REPORT)


if __name__ == "__main__":
    main()
