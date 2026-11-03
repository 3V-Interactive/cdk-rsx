#!/usr/bin/env python3
"""Verify raw evidence and report per-operation costs against direct controls."""
from __future__ import annotations
import argparse
import base64
from collections import defaultdict
import csv
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
module = importlib.util.spec_from_file_location("coverage_ledger", HERE / "coverage.py")
coverage = importlib.util.module_from_spec(module)
module.loader.exec_module(coverage)


def load(path):
    return json.loads(Path(path).read_text())


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def integer(value):
    return None if value is None else int(value)


def diff(before, after):
    return {"before": before, "after": after, "delta": after-before,
            "percent": None if before == 0 else 100*(after-before)/before}


def verify_page_coverage(trace, reported):
    fields = {"heapAccessed": "accessed_pages", "heapDirty": "dirty_pages",
              "stableAccessed": "stable_accessed_pages", "stableDirty": "stable_dirty_pages"}
    totals = dict.fromkeys(fields, 0)
    modules = {}
    for event in trace["executions"]:
        ranges = modules.setdefault(event.get("module_hash") or "unavailable-module-hash",
                                    {field: [] for field in fields})
        for name, source in fields.items():
            values = [(int(a), int(b)) for a, b in event[source]]
            assert all(0 <= a <= b for a, b in values)
            totals[name] += sum(b-a for a, b in values)
            ranges[name].extend(values)
    assert reported["unitBytes"] == 65536
    assert {k: int(v) for k, v in reported["sumAcrossExecutions"].items()} == totals
    assert len(reported["unionByModule"]) == len(modules)
    for actual, (module_hash, fields) in zip(reported["unionByModule"], modules.items()):
        assert actual["moduleHash"] == module_hash
        for name, ranges in fields.items():
            merged = []
            for a, b in sorted(ranges):
                if merged and a <= merged[-1][1]:
                    merged[-1][1] = max(merged[-1][1], b)
                else:
                    merged.append([a, b])
            assert [[int(a), int(b)] for a, b in actual[name]["ranges"]] == merged
            assert int(actual[name]["pages"]) == sum(b-a for a, b in merged)
    return totals


def verify_row(row):
    if row["status"] != "PASS":
        return None
    trace_path = Path(row["trace"]["path"])
    assert sha(trace_path) == row["trace"]["gzipSha256"], trace_path
    raw = gzip.decompress(trace_path.read_bytes())
    assert len(raw) == row["trace"]["rawBytes"]
    assert hashlib.sha256(raw).hexdigest() == row["trace"]["rawSha256"]
    trace = json.loads(raw)
    assert trace["server_binary_hash"] == "6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6"
    for flag in ["truncated", "dropped_instructions_incomplete", "runtime_costs_truncated",
                 "subnet_runtime_costs_truncated", "runtime_cost_totals_incomplete",
                 "subnet_runtime_cost_totals_incomplete"]:
        assert trace[flag] is False, (trace_path, flag)
    assert int(trace["dropped_executions"]) == int(trace["dropped_instructions"]) == 0
    executed = pages = stable_accessed = stable_dirty = 0
    assert int(trace["wasm_page_size"]) == 65536
    for event in trace["executions"]:
        assert event["attempt"]["instructions_available"]
        assert event["attempt"]["memory_details_available"]
        assert not event["detail_truncated"]
        assert not event["attempt"]["slice_details_truncated"]
        assert "non replicated" not in event["api_type"].lower(), "oracle/query work in update trace"
        executed += int(event["instructions"])
        pages += int(event["page_access_instructions"])
        stable_accessed += sum(int(end)-int(start) for start, end in event["stable_accessed_pages"])
        stable_dirty += sum(int(end)-int(start) for start, end in event["stable_dirty_pages"])
    metrics = row["metrics"]
    assert executed == int(metrics["instructions"])
    assert pages == int(metrics["includedPageInstructions"])
    assert stable_accessed == int(metrics["stableAccessedPages"])
    assert stable_dirty == int(metrics["stableDirtyPages"])
    coverage = verify_page_coverage(trace, metrics["pageCoverage"])
    assert coverage["heapAccessed"] == int(metrics["accessedPages"])
    assert coverage["heapDirty"] == int(metrics["dirtyPages"])
    assert len(trace["executions"]) == int(metrics["executions"])
    assert sum(e["disposition"]["state"] == "discarded" for e in trace["executions"]) == int(metrics["discarded"])
    non_wasm = sum(int(e["amount"]) for e in trace["runtime_cost_totals"]
                   if e["unit"] == "execution_instructions" and e["kind"] == "debit")
    assert executed+non_wasm == int(metrics["totalExecutionInstructions"])
    pre = [int(e["details"]["instruction_limit"]) for e in trace["runtime_costs"]
           if e["rule_id"] == "ic.cycles.execution.v1" and e["kind"] == "prepayment"
           and "instruction_limit" in e.get("details", {})]
    refunds = [int(e["details"]["unused_instructions"]) for e in trace["runtime_costs"]
               if e["rule_id"] == "ic.cycles.execution.v1" and e["kind"] == "refund"
               and "unused_instructions" in e.get("details", {})]
    budget = pre[0]-refunds[0] if len(pre) == len(refunds) == 1 else None
    if row["category"] == "migration" and budget is not None:
        assert budget == executed+non_wasm, "upgrade management charge omitted/double-counted"
    receipt = load(row["trace"]["receipt"])
    assert int(receipt["beforeCycles"])-int(receipt["afterCycles"]) == int(metrics["cycleDebit"])
    state_path = Path(row["state"]["path"])
    assert sha(state_path) == row["state"]["sha256"]
    assert state_path.stat().st_size == row["state"]["bytes"]
    return {"traceSha256": sha(trace_path), "instructions": executed,
            "includedPages": pages, "nonWasmInstructions": non_wasm,
            "upgradeBudgetFromPrepaymentRefund": budget, "stateSha256": sha(state_path)}


def sizes(artifact):
    stem = Path(artifact["stem"])
    manifest_path = Path(artifact["manifest"])
    assert sha(manifest_path) == artifact["manifestSha256"]
    manifest = load(manifest_path)
    assert manifest["wasmSha256"] == artifact["wasmSha256"]
    assert sha(str(stem)+".wasm") == artifact["wasmSha256"]
    for suffix in (".inspect.json", ".build.json"):
        path = Path(str(stem)+suffix)
        recorded = next(row for row in manifest["outputs"] if Path(row["path"]) == path)
        assert path.stat().st_size == recorded["bytes"]
        assert sha(path) == recorded["sha256"]
    # These are canonical inspection values; Code bytes are intentionally not
    # guessed by a handwritten Wasm parser. Root's builder records WABT sizes.
    inspect = load(str(stem)+".inspect.json")
    build = load(str(stem)+".build.json")
    wabt = shutil.which("wasm-objdump")
    assert wabt, "WABT wasm-objdump is required for executable Code-section sizes"
    sections = subprocess.run([wabt, "-h", str(stem)+".wasm"], text=True,
                              capture_output=True, check=True).stdout
    code_match = re.search(r"^\s*Code\s+start=.*?size=0x([0-9a-f]+)", sections, re.M)
    assert code_match, "WABT did not report a Code section"
    code = int(code_match[1], 16)
    return {"stem": str(stem), "wasmSha256": artifact["wasmSha256"],
            "preparedBytes": Path(str(stem)+".wasm").stat().st_size,
            "localGzipBytes": len(gzip.compress(Path(str(stem)+".wasm").read_bytes(), compresslevel=6, mtime=0)),
            "localGzipLevel": 6,
            "canonicalInspection": inspect, "canonicalBuild": build,
            "codeSectionBytes": code,
            "codeScope": "WABT Code-section size; local deterministic gzip is distinct from PocketIC module accounting.",
            "wabt": {"path": wabt, "sha256": sha(wabt), "sections": sections}}


def native_attachment(path):
    value = load(path)
    assert value["format"] == "ashroot-overhead-native-counts-v1", path
    names = value["counterNames"]
    assert names and len(names) == len(set(names)), path
    assert value["observations"], path
    identities = set()
    for row in value["observations"]:
        identity = (row["case"], row["engine"], row["role"], row["population"])
        assert identity not in identities, (path, identity)
        identities.add(identity)
        assert row["engine"] in ("nyxus", "hylix", "minima")
        assert row["role"] in ("ashroot", "reference", "flat")
        assert len(row["counters"]) == len(names)
        assert all(isinstance(n, int) and n >= 0 for n in row["counters"])
        assert path.stem == row["engine"]+"-"+row["role"]
    receipt_path = path.parent/"receipt.json"
    receipt = load(receipt_path)
    assert receipt["format"] == "ashroot-overhead-native-builds-v1"
    assert receipt["completedUtc"] and receipt["nativeTestOptLevel"] == 0
    assert any(c["name"] == path.stem and c["exitCode"] == 0 for c in receipt["commands"])
    corpus = receipt.get("corpus")
    if corpus:
        assert Path(corpus["path"]).stat().st_size == corpus["bytes"]
        assert sha(corpus["path"]) == corpus["sha256"]
    return {"path": str(path), "sha256": sha(path), "result": value,
            "attachmentAudit": {"observations": len(identities), "counterVectorWidth": len(names),
                "successfulReceipt": {"path": str(receipt_path), "sha256": sha(receipt_path)},
                "newstackHead": receipt["newstackHead"], "sdkHead": receipt["sdkHead"],
                "scope": "Validates attachment format, identities, corpus and successful opt0 receipt. The native receipt records start source status; it is not an independent compiler/binary or end-source freshness proof."}}


def memory_snapshot(snapshot):
    raw = base64.b64decode(snapshot["rawStatusBase64"], validate=True)
    assert hashlib.sha256(raw).hexdigest() == snapshot["rawStatusSha256"]
    status = snapshot["status"]
    return {"memory_size": int(status["memory_size"]),
            **{name: int(value) for name, value in status["memory_metrics"].items()}}


def check_protocol_samples(samples):
    """Same case/engine/population across roles must perform the same API work."""
    groups = defaultdict(list)
    for s in samples:
        if s["status"] == "PASS" and s["category"] != "component":
            groups[(s["caseId"], s["engine"], s["population"])].append(s)
    for key, rows in groups.items():
        first = rows[0]
        for row in rows[1:]:
            assert row["logicalWork"] == first["logicalWork"], f"unequal completed logical work: {key}"
            assert bool(row["trap"]) == bool(first["trap"]), key
            if "requestWire" in row:
                assert row["requestWire"] == first["requestWire"], f"different runtime arguments: {key}"
            a, b = load(row["state"]["path"]), load(first["state"]["path"])
            assert a == b, f"different independent full-state oracle outputs: {key}"


def compare_roles(samples):
    by_point = defaultdict(dict)
    for row in samples:
        if row["status"] == "PASS" and row["category"] != "component":
            by_point[(row["caseId"], row["engine"], row["population"])][row["role"]] = row
    output = []
    for (case_id, engine, n), roles in sorted(by_point.items()):
        if "ashroot" not in roles:
            continue
        refs = [roles[r] for r in ("reference", "flat") if r in roles]
        if not refs:
            continue
        best = min(refs, key=lambda r: int(r["metrics"]["instructions"]))
        measured = roles["ashroot"]
        metrics = {}
        for key in ("instructions", "includedPageInstructions", "instructionsExcludingHeapPages", "totalExecutionInstructions",
                    "cycleDebit", "accessedPages", "dirtyPages", "stableAccessedPages", "stableDirtyPages", "executions",
                    "apiInstructions", "frameInstructions", "hostMillis"):
            a, b = best["metrics"].get(key), measured["metrics"].get(key)
            if a is not None and b is not None:
                a, b = (float(a), float(b)) if key == "hostMillis" else (int(a), int(b))
                metrics[key] = diff(a, b)
        output.append({"caseId": case_id, "engine": engine, "population": n,
                       "category": measured["category"], "covers": measured["covers"],
                       "bestObservedReference": best["role"],
                       "referenceSelectionMetric": "instructions",
                       "metrics": metrics, "referenceAlternatives": {
                           r["role"]: r["metrics"] for r in refs},
                       "sourceScope": "Observed point minimum among audited direct layouts, not a universally optimal algorithm or pure dispatch overhead."})
    return output


def compare_components(samples):
    """Compare complete prepared compositions in the same compiled image."""
    by_point = {(r["caseId"], r["engine"], r["role"], r["population"]): r
                for r in samples if r["status"] == "PASS"}
    output = []
    mapping = {"insert-table-0": ("component-primary", 0, 240),
               "insert-table-2": ("component-composed-five", 2, 241),
               "insert-four-minimum": ("component-composed-five", 2, 241)}
    for api in samples:
        if api["status"] != "PASS" or api["caseId"] not in mapping:
            continue
        component_id, table, prepared_table = mapping[api["caseId"]]
        component = by_point.get((component_id, api["engine"], api["role"], api["population"]))
        if component is None:
            continue
        assert api["artifact"] == component["artifact"], "different compiled-image envelope"
        a, b = load(api["state"]["path"]), load(component["state"]["path"])
        for field in ("key", "row", "payload"):
            assert a["request"][field] == b["request"][field], (api["caseId"], field)
        primary = lambda state, target: next(rows for t, rows in state["tables"] if t == target)
        indexes = lambda state, target: [(i, entries) for t, i, entries in state["indexes"] if t == target]
        for phase in ("before", "after"):
            assert primary(a[phase], table) == primary(b[phase], prepared_table), "unequal prepared primary rows/order"
            assert indexes(a[phase], table) == indexes(b[phase], prepared_table), "unequal prepared index entries/order"
        assert int(api["logicalWork"]["code"]) == int(component["logicalWork"]["code"]) == 0
        metrics = {}
        for name in ("instructions", "includedPageInstructions", "instructionsExcludingHeapPages", "totalExecutionInstructions", "cycleDebit",
                     "accessedPages", "dirtyPages", "stableAccessedPages", "stableDirtyPages",
                     "apiInstructions", "frameInstructions"):
            old, new = component["metrics"].get(name), api["metrics"].get(name)
            if old is not None and new is not None:
                metrics[name] = diff(int(old), int(new))
        output.append({"apiCase": api["caseId"], "componentCase": component_id,
                       "engine": api["engine"], "compiledImageRole": api["role"], "population": api["population"],
                       "artifact": api["artifact"], "metrics": metrics,
                       "scope": "Same image, same before/after primary rows/index entries and candidate. Components report entry changes; API results report row insertions. The gap includes differing result bookkeeping and omitted integrity/coordination work, not the full integrity-preserving reference tax."})
    return {"pairs": output, "oneIndexComposition": {
        "status": "NO_COMPLETE_PREPARED_CONTROL",
        "reason": "Primitive101 measures one Set mutation only. No complete primary-plus-one-Set composition exists; isolated100+101 samples are never added to fabricate one."},
        "acrossImageRoleScope": "The shared component implementation can vary with its surrounding compiled image. Such differences are image effects, not Ashroot API dispatch tax."}


def compare_variants(samples_by_variant):
    """Keep optimization changes separate from Ashroot-versus-direct gaps."""
    names = list(samples_by_variant)
    if len(names) < 2:
        return []
    baseline = "baseline" if "baseline" in names else names[0]
    old = {(r["caseId"], r["engine"], r["role"], r["population"]): r
           for r in samples_by_variant[baseline] if r["status"] == "PASS"}
    result = []
    for name in names:
        if name == baseline:
            continue
        for row in samples_by_variant[name]:
            identity = (row["caseId"], row["engine"], row["role"], row["population"])
            previous = old.get(identity)
            if row["status"] != "PASS" or previous is None:
                continue
            assert row["logicalWork"] == previous["logicalWork"], identity
            assert load(row["state"]["path"]) == load(previous["state"]["path"]), identity
            if "requestWire" in row:
                assert row["requestWire"] == previous["requestWire"], identity
            metrics = {}
            for key in ("instructions", "includedPageInstructions", "instructionsExcludingHeapPages", "totalExecutionInstructions",
                        "cycleDebit", "accessedPages", "dirtyPages", "stableAccessedPages", "stableDirtyPages", "apiInstructions", "frameInstructions"):
                a, b = previous["metrics"].get(key), row["metrics"].get(key)
                if a is not None and b is not None:
                    metrics[key] = diff(int(a), int(b))
            result.append({"baseline": baseline, "variant": name,
                           **dict(zip(("caseId", "engine", "role", "population"), identity)),
                           "metrics": metrics})
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("runs", nargs="+", type=Path)
    p.add_argument("--cases", type=Path, default=HERE / "cases.json")
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--native-counts", action="append", type=Path, default=[])
    args = p.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    spec = load(args.cases)
    coverage.validate_spec(spec, HERE / "src/api.rs")
    grouped = defaultdict(list)
    for path in args.runs:
        run = load(path)
        assert run["format"] == "ashroot-overhead-run-v1"
        assert run["provenance"]["cases"]["sha256"] == sha(args.cases), "case corpus changed"
        assert not run.get("failures"), f"run has preserved failures: {path}"
        grouped[run.get("variant", "current")].append((path, run))
    profiles = {}
    samples_by_variant = {}
    csv_rows = []
    for variant, entries in sorted(grouped.items()):
        samples = [s for _, r in entries for s in r["measurements"]]
        for sample in samples:
            if sample["status"] == "PASS":
                metrics = dict(sample["metrics"])
                metrics["instructionsExcludingHeapPages"] = int(metrics["instructions"])-int(metrics["includedPageInstructions"])
                assert metrics["instructionsExcludingHeapPages"] >= 0
                sample["metrics"] = metrics
        samples_by_variant[variant] = samples
        # Never pool repeated real samples silently. Their complete raw data stays
        # in the run, and this report requires one sample per role/case point.
        keys = [(s["caseId"], s["engine"], s["role"], s["population"]) for s in samples]
        assert len(keys) == len(set(keys)), f"duplicate samples in variant {variant}; use another variant label"
        audits = [verify_row(s) for s in samples if s["status"] == "PASS"]
        check_protocol_samples(samples)
        complete = coverage.result_coverage(spec, [r for _, r in entries])
        pairs = compare_roles(samples)
        components = compare_components(samples)
        artifact_rows = {}
        for _, run in entries:
            for name, artifact in run["artifacts"].items():
                value = sizes(artifact)
                if name in artifact_rows:
                    assert artifact_rows[name] == value, "different artifacts under one profile identity"
                artifact_rows[name] = value
        profiles[variant] = {"coverage": complete, "comparisons": pairs, "componentComparisons": components,
            "logicalFloors": [{"caseId": s["caseId"], "engine": s["engine"], "role": s["role"],
                "population": s["population"], "minimum": s.get("minimum")} for s in samples if s["status"] == "PASS"],
            "rawAudits": audits,
            "capacityAccounting": [{"caseId": s["caseId"], "engine": s["engine"], "role": s["role"],
                "population": s["population"], "before": memory_snapshot(s["resourcesBefore"]),
                "after": memory_snapshot(s["resourcesAfter"])} for s in samples if s["status"] == "PASS"],
            "runs": [{"path": str(path), "sha256": sha(path), "provenance": r["provenance"]} for path, r in entries],
            "artifacts": artifact_rows}
        for s in samples:
            memory = {}
            if s["status"] == "PASS":
                for label in ("Before", "After"):
                    snapshot = memory_snapshot(s["resources"+label])
                    for key in ("memory_size", "wasm_memory_size", "stable_memory_size", "wasm_binary_size"):
                        memory[key+label] = snapshot[key]
            csv_rows.append({"variant": variant, **{k:s.get(k) for k in
                ("caseId", "engine", "role", "population", "category", "status")},
                "api": ";".join(s.get("covers", [])),
                **s.get("metrics", {}), **memory, "trace": s.get("trace", {}).get("path")})
    native = [native_attachment(path) for path in args.native_counts]
    result = {"format": "ashroot-overhead-report-v2", "status": "PASS" if all(
        p["coverage"]["status"] == "PASS" for p in profiles.values()) else "INCOMPLETE",
        "casesSha256": sha(args.cases), "analyzerSha256": sha(Path(__file__)),
        "scope": "API/direct comparisons preserve integrity. Prepared component samples are separate; never sum their isolated instruction measurements to predict composed cost. Whole instructions include heap and stable page charges; instructionsExcludingHeapPages subtracts only the finished trace's page_access_instructions heap charge and retains stable page fees and other execution/system charges. Exact stable page fees are unavailable in an unprofiled trace; coverage ranges must not be multiplied into an invented fee. Do not subtract whole-call pages from API/frame counter intervals. Local host times are diagnostic. Memory is capacity/accounting, not live/peak/RSS.",
        "profiles": profiles, "variantChanges": compare_variants(samples_by_variant), "nativeCounts": native,
        "nativeCountsStatus": "ATTACHED" if native else "NOT_SUPPLIED",
        "pageAccounting": {"includedPageInstructions": "Raw trace page_access_instructions: heap access/write charges only; already included in instructions.",
            "instructionsExcludingHeapPages": "Subtracts that heap field only; stable-page fees remain. Not a CPU count.",
            "unprofiledStablePageFee": "UNAVAILABLE: exact fee requires the complete instruction-profile ledger; stable ranges also include direct-read touches that can avoid native fees."}}
    (args.output/"report.json").write_text(json.dumps(result, indent=2)+"\n")
    fields = ["variant", "caseId", "api", "engine", "role", "population", "category", "status",
              "instructions", "includedPageInstructions", "instructionsExcludingHeapPages", "totalExecutionInstructions",
              "cycleDebit", "accessedPages", "dirtyPages", "stableAccessedPages", "stableDirtyPages", "executions", "discarded",
              "apiInstructions", "frameInstructions", "hostMillis", "trace"]
    fields[-1:-1] = [key+label for label in ("Before", "After") for key in
                    ("memory_size", "wasm_memory_size", "stable_memory_size", "wasm_binary_size")]
    with (args.output/"operations.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fields, extrasaction="ignore")
        writer.writeheader(); writer.writerows(csv_rows)
    lines = ["# Ashroot structural overhead measurements", "", result["scope"], "",
             "Status: **"+result["status"]+"**. Native counters: "+result["nativeCountsStatus"]+".", ""]
    for variant, profile in profiles.items():
        lines += ["## "+variant, "", "Coverage: "+profile["coverage"]["status"]+"; "+
                  str(profile["coverage"]["unrunOrFailed"])+" unrun/failed cells.", "",
                  "| Case | API | Engine | N | Best direct layout | Direct executed instructions | Ashroot executed instructions | Delta |",
                  "| --- | --- | --- | ---: | --- | ---: | ---: | ---: |"]
        for pair in profile["comparisons"]:
            metric = pair["metrics"]["instructions"]
            api = ", ".join(pair["covers"])
            lines.append(f"| {pair['caseId']} | {api} | {pair['engine']} | {pair['population']} | {pair['bestObservedReference']} | {metric['before']:,} | {metric['after']:,} | {metric['delta']:+,} |")
        lines += ["", "The reference is selected per measured point by executed instructions, including page charges. Upgrade management/compilation debits are excluded from that column and shown separately below. The selected layout need not minimize compilation or total debit. Gaps include validation, ownership/layout and coordination; they are not all generic-dispatch cost.", ""]
        migrations = [pair for pair in profile["comparisons"] if pair["category"] == "migration"]
        if migrations:
            lines += ["### Upgrade execution and management debits", "",
                      "All instruction columns below retain the same selected direct layout. Management is total execution debit minus finished replicated execution, not a second addition of page costs. Cold/warm compilation differs; totals are observed charges, not a migration-scaling estimate.", "",
                      "| Case | Engine | N | Direct executed | Direct management | Direct total | Ashroot executed | Ashroot management | Ashroot total |",
                      "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
            for pair in migrations:
                executed = pair["metrics"]["instructions"]
                total = pair["metrics"]["totalExecutionInstructions"]
                a, b = executed["before"], executed["after"]
                ta, tb = total["before"], total["after"]
                lines.append(f"| {pair['caseId']} | {pair['engine']} | {pair['population']} | {a:,} | {ta-a:,} | {ta:,} | {b:,} | {tb-b:,} | {tb:,} |")
            lines += [""]
        lines += ["### Same-image prepared compositions", "",
                  "| API case | Prepared component | Engine | Image role | N | API minus component instructions |",
                  "| --- | --- | --- | --- | ---: | ---: |"]
        for pair in profile["componentComparisons"]["pairs"]:
            lines.append(f"| {pair['apiCase']} | {pair['componentCase']} | {pair['engine']} | {pair['compiledImageRole']} | {pair['population']} | {pair['metrics']['instructions']['delta']:+,} |")
        lines += ["", "Components measure prepared structural work inside the same image; they are separate from the complete integrity reference. Individual primary and Set samples are never summed. The one-index composed control is unavailable.", "",
                  "Every measured point includes a logical cost contract in report.json. Exact row installations and per-step index-entry deltas are derived independently; traps and conditional guards receive no invented universal count.", ""]
    if result["variantChanges"]:
        lines += ["## Matched variant changes", "",
                  "| Baseline → variant | Case | Engine | Role | N | Instruction delta |",
                  "| --- | --- | --- | --- | ---: | ---: |"]
        for change in result["variantChanges"]:
            lines.append(f"| {change['baseline']} → {change['variant']} | {change['caseId']} | {change['engine']} | {change['role']} | {change['population']} | {change['metrics']['instructions']['delta']:+,} |")
    (args.output/"report.md").write_text("\n".join(lines)+"\n")
    print(json.dumps({"status": result["status"], "profiles": list(profiles), "samples": len(csv_rows)}))
    return 0 if result["status"] == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
