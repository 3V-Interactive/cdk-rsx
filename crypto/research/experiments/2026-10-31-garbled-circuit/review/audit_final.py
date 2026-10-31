#!/usr/bin/env python3
"""Read-only independent validation of the final compact-PRG/AES GC images.

SPDX-License-Identifier: MIT. Does not build Cargo or contact/start a server.
Only the requested audit JSON is written; all input files are read as evidence.
"""
import argparse
import base64
import collections
import csv
import gzip
import hashlib
import json
from pathlib import Path
import subprocess


PINNED_PIC = "6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6"
ROOT = Path("/srv/shared/code/newstack")
REVIEW = Path(__file__).resolve().parent


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(path):
    return json.loads(Path(path).read_bytes())


def read_gzip(path):
    return json.loads(gzip.decompress(Path(path).read_bytes()))


def verify_file(path, receipt):
    data = Path(path).read_bytes()
    assert len(data) == receipt["bytes"], str(path)
    assert sha(data) == receipt["sha256"], str(path)
    return data


def middle(values):
    values = sorted(map(int, values))
    i = len(values) // 2
    return str(values[i] if len(values) % 2 else (values[i-1] + values[i]) // 2)


def ranges_count(ranges):
    end = -1
    result = 0
    for start, limit in ranges:
        start, limit = int(start), int(limit)
        assert end <= start < limit
        result += limit - start
        end = limit
    return result


def audit_artifact(run, result_dir="results", expected_features=()):
    result = run / result_dir
    receipt = read(result / "artifact.json")
    manifest_path = Path(receipt["manifestPath"])
    assert manifest_path.is_relative_to(run)
    manifest_bytes = manifest_path.read_bytes()
    assert sha(manifest_bytes) == receipt["manifestSha256"]
    manifest = json.loads(manifest_bytes)
    assert manifest["sourceUnchangedDuringBuild"] is True
    assert manifest["canonicalBuild"]["source_unchanged_during_build"] is True
    assert manifest["canonicalBuild"]["target"] == "wasm64-unknown-unknown"
    assert manifest["canonicalBuild"]["runtime"] == "typed-root"
    stem = manifest_path.name.removesuffix(".manifest.json")
    assert all(Path(row["path"]).name.startswith(stem) for row in manifest["outputs"])
    outputs = {"gc-bench" + Path(row["path"]).name.removeprefix(stem): row for row in manifest["outputs"]}
    assert len(outputs) == len(manifest["outputs"])
    for row in outputs.values():
        assert Path(row["path"]).is_relative_to(run)
        verify_file(row["path"], row)
    archive_path = Path(outputs["gc-bench.source-archive.json.gz"]["path"])
    archive = read_gzip(archive_path)
    source_root = Path(archive["recorded_build_root"])
    archive_map = {}
    archive_gc = {}
    for row in archive["files"]:
        full = str(source_root / row["path"])
        assert full not in archive_map
        data = base64.b64decode(row["contents_base64"], validate=True)
        assert len(data) == row["bytes"] and sha(data) == row["sha256"], full
        archive_map[full] = {k: row[k] for k in ["bytes", "sha256"]}
        if row["path"].startswith(("crypto/algo/garbled-circuit/", "crypto/bench/garbled-circuit/")):
            archive_gc[row["path"]] = row["sha256"]
    manifest_map = {row["path"]: {k: row[k] for k in ["bytes", "sha256"]} for row in manifest["sources"]}
    assert len(manifest_map) == len(manifest["sources"])
    assert archive_map == manifest_map
    assert read(outputs["gc-bench.source-before.json"]["path"]) == manifest["sources"]
    assert receipt["sourceFiles"] == len(archive_map)
    assert receipt["filesChecked"] == len(archive_map) + len(outputs)
    del archive
    codec = read(result / "host-codec.json")
    generated = result / ".generated"
    assert sha((generated / "wire-runtime.mjs").read_bytes()) == codec["wire-runtime.mjs"]
    assert codec["wire-runtime.mjs"] == outputs["gc-bench.wire.runtime.mjs"]["sha256"]
    codec_name = stem + ".wire.codec.mjs"
    assert sha((generated / codec_name).read_bytes()) == codec[codec_name]
    assert codec[codec_name] == outputs["gc-bench.wire.codec.mjs"]["sha256"]
    adapter_path = ROOT / "tests/pocketic/wire-client.mjs"
    helper_path = ROOT / "bench/minima-graph/artifacts.mjs"
    host_sources = {row["path"]: row for row in read(result / "host-receipt.json")["source"]["files"].values()}
    adapter = adapter_path.read_bytes()
    helper = helper_path.read_bytes()
    assert sha(adapter) == codec["adapter_sha256"] == host_sources[str(adapter_path)]["sha256"]
    assert (generated / "wire-client.mjs").read_bytes() == adapter
    assert sha(helper) == codec["artifact_helper_original_sha256"] == host_sources[str(helper_path)]["sha256"]
    original_import = b"'../../tests/pocketic/wire-client.mjs'"
    assert helper.count(original_import) == 1
    local_helper = (generated / "artifacts.mjs").read_bytes()
    assert local_helper == helper.replace(original_import, b"'./wire-client.mjs'")
    assert sha(local_helper) == codec["artifact_helper_local_sha256"]
    sdk_sources = {p: row for p, row in archive_map.items() if p.startswith(str(ROOT / "cdk-rsx") + "/")}
    debug = read_gzip(outputs["gc-bench.debug-sources.json.gz"]["path"])
    assert debug["installed_sha256"] == manifest["wasmSha256"]
    debug_names = set()
    for row in debug["files"]:
        assert row["path"] not in debug_names
        debug_names.add(row["path"])
        data = base64.b64decode(row["contents_base64"], validate=True)
        assert len(data) == row["bytes"] and sha(data) == row["sha256"]
    debug_count = len(debug_names)
    del debug
    origin = read(outputs["gc-bench.origin.json"]["path"])
    assert origin["installed_sha256"] == manifest["wasmSha256"] == receipt["wasmSha256"]
    assert origin["raw_sha256"] == outputs["gc-bench.raw.wasm"]["sha256"]
    assert outputs["gc-bench.wasm"]["sha256"] == manifest["wasmSha256"]
    installation = read(result / "installation.json")
    assert installation["canonical_wasm_sha256"] == manifest["wasmSha256"]
    installed = read(result / "inspection/installed.json")
    # Saved management status is the gzip transport identity; trace execution
    # identity is separately the uncompressed canonical Wasm identity.
    status = installed.get("status", installed)
    module_hash = status["module_hash"][0]
    if isinstance(module_hash, dict):
        assert set(module_hash) == {str(i) for i in range(32)}
        module_hash = [module_hash[str(i)] for i in range(32)]
    assert module_hash == list(bytes.fromhex(installation["transport_sha256"]))
    assert sha(base64.b64decode(installed["rawStatusBase64"], validate=True)) == installed["rawStatusSha256"]
    transport = gzip.compress(Path(outputs["gc-bench.wasm"]["path"]).read_bytes(), compresslevel=6, mtime=0)
    assert sha(transport) == installation["transport_sha256"] and len(transport) == installation["transport_bytes"]
    assert sorted(manifest["features"]) == sorted(expected_features)
    return {
        "manifest_sha256": sha(manifest_bytes), "wasm_sha256": manifest["wasmSha256"],
        "wasm_bytes": outputs["gc-bench.wasm"]["bytes"], "outputs_checked": len(outputs),
        "source_files_checked": len(archive_map), "debug_source_files_checked": debug_count,
        "source_archive_sha256": outputs["gc-bench.source-archive.json.gz"]["sha256"],
        "host_codec": "PASS: exact generated bytes and factory adapter; helper differs only in its one import path",
        "sdk_source_closure_files": len(sdk_sources),
        "sdk_source_closure_sha256": sha(json.dumps(sdk_sources, sort_keys=True, separators=(",", ":")).encode()),
        "features": manifest["features"], "commit": manifest["commit"],
        "compiler": manifest["compiler"], "profile": manifest["canonicalBuild"]["profile"],
        "archive_gc_source_hashes": archive_gc,
    }, archive_map


def audit_session(directory):
    receipt = read(directory / "session/receipt.json")
    binary = Path(receipt["binaryPath"])
    assert receipt["binarySha256"] == PINNED_PIC
    assert sha(binary.read_bytes()) == PINNED_PIC
    catalog_bytes = (directory / "session/computation-catalog.json").read_bytes()
    assert sha(catalog_bytes) == receipt["catalogSha256"]
    catalog = json.loads(catalog_bytes)
    assert catalog["server_binary_sha256"] == PINNED_PIC
    shutdown = read(directory / "session/shutdown.json")
    assert shutdown["exitCode"] == 0 and shutdown["signal"] is None
    assert shutdown["temporaryDirectoryRemoved"] is True
    assert not Path(shutdown["temporaryDirectory"]).exists()
    return {"binary_sha256": PINNED_PIC, "binary_version": receipt["binaryVersion"],
            "catalog_file_sha256": receipt["catalogSha256"],
            "catalog_identity": catalog["catalog_sha256"],
            "settings": receipt["settings"], "shutdown": shutdown}


def audit_traces(directory, wasm_hash):
    result = {}
    flags = collections.Counter()
    rules = collections.defaultdict(set)
    physical = 0
    for path in sorted((directory / "traces").glob("*/trace.json.gz")):
        compressed = path.read_bytes()
        raw = gzip.decompress(compressed)
        trace = json.loads(raw)
        receipt = read(path.parent / "receipt.json")
        assert sha(compressed) == receipt["gzipSha256"] and len(compressed) == receipt["gzipBytes"]
        assert sha(raw) == receipt["rawSha256"] and len(raw) == receipt["rawBytes"]
        assert trace["server_binary_hash"] == PINNED_PIC
        for name in ["truncated", "dropped_instructions_incomplete", "runtime_costs_truncated",
                     "subnet_runtime_costs_truncated", "runtime_cost_totals_incomplete",
                     "subnet_runtime_cost_totals_incomplete"]:
            assert trace[name] is False, (path, name)
        assert int(trace["dropped_executions"]) == int(trace["dropped_instructions"]) == 0
        summary = receipt["summary"]
        assert summary["instructionTotalsComplete"] is True and summary["memoryDetailsComplete"] is True
        assert summary["cacheOrNoWasmExecution"] is False and summary["missingExecutionRows"] == 0
        assert receipt["callError"] is None
        assert receipt["profile"] is False
        assert receipt["expectedCalls"] == 1
        executions = trace["executions"]
        committed = [e for e in executions if e["attempt"]["status"] == "completed" and e["disposition"]["state"] == "committed"]
        assert len(committed) == 1
        entry = committed[0]
        assert entry["api_type"].lower() == "update" and entry["outcome"] == "reply"
        logical = entry["disposition"]["logical_execution_id"]
        assert logical in trace["logical_executions"]
        attempts, sequences = set(), set()
        for e in executions:
            assert e["attempt"]["attempt_id"] not in attempts
            assert e["sequence_number"] not in sequences
            attempts.add(e["attempt"]["attempt_id"]); sequences.add(e["sequence_number"])
            for key in ["function", "api_type", "module_hash", "module_hash_kind", "call_context_id"]:
                assert e[key] == entry[key]
            assert e["disposition"]["logical_execution_id"] == logical
            assert e["module_hash"] == wasm_hash and e["module_hash_kind"] == "installed_uncompressed_sha256"
            assert e["attempt"]["instructions_available"] is True
            assert e["attempt"]["memory_details_available"] is True
            assert e["detail_truncated"] is False and e["attempt"]["slice_details_truncated"] is False
            assert "instruction_profile" not in e
            assert sum(int(s["instructions"]) for s in e["attempt"]["slices"]) == int(e["attempt"]["total_round_instructions"])
            if e is not entry:
                assert e["attempt"]["status"] == "aborted" and e["disposition"]["state"] == "discarded"
        config = next(iter(trace["runtime_configurations"].values()))
        assert config["cost_schedule"] == "Normal"
        assert config["subnet_size"] == config["reference_subnet_size"] == "13"
        assert config["scheduler.page_overhead"] == "5000"
        assert config["memory.os_page_bytes"] == "4096" and config["memory.wasm_page_bytes"] == "65536"
        assert config["scheduler.max_instructions_per_message"] == "40000000000"
        page_count = 0
        for e in executions:
            count = ranges_count(e["accessed_pages"]) + ranges_count(e["dirty_pages"])
            assert e["stable_accessed_pages"] == e["stable_dirty_pages"] == []
            assert int(e["stable_memory_size"]) == 0
            assert count * 80000 == int(e["page_access_instructions"])
            assert int(e["instructions"]) >= int(e["page_access_instructions"])
            page_count += count
        instructions = sum(int(e["instructions"]) for e in executions)
        assert int(summary["groups"]["replicated"]["instructions"]) == instructions
        assert int(summary["groups"]["replicated"]["pageAccessInstructions"]) == page_count * 80000
        # Reconcile each retained ledger against its totals, without treating
        # scheduler round overhead as guest instructions or cycles as instructions.
        for events_key, totals_key in [("runtime_costs", "runtime_cost_totals"),
                                        ("subnet_runtime_costs", "subnet_runtime_cost_totals")]:
            sums, counts = collections.Counter(), collections.Counter()
            for e in trace[events_key]:
                key = (e["rule_id"], e["unit"], e["kind"])
                sums[key] += int(e["amount"]); counts[key] += 1
            assert len(sums) == len(trace[totals_key])
            for total in trace[totals_key]:
                key = (total["rule_id"], total["unit"], total["kind"])
                assert sums[key] == int(total["amount"]) and counts[key] == int(total["events"])
        before = int(read(path.parent / "cycles-before.json")["cycles"])
        after = int(read(path.parent / "cycles-after.json")["cycles"])
        assert before == int(receipt["beforeCycles"]) and after == int(receipt["afterCycles"])
        cycle_net = sum((-1 if e["kind"] == "refund" else 1) * int(e["amount"])
                        for e in trace["runtime_costs"] if e["unit"] == "cycles")
        assert before - after == int(receipt["cycleDebit"]) == cycle_net
        for rule in trace["charge_rules"].values():
            for source in rule.get("source", []):
                if source.get("sha256"):
                    rules[source["file"]].add(source["sha256"])
        flags["profile_false"] += 1
        flags["single_slice"] += int(int(entry["attempt"]["slice_count"]) == 1)
        physical += len(executions)
        result[str(path)] = {"entry": entry, "receipt": receipt,
                             "all_round": str(sum(int(e["attempt"]["total_round_instructions"]) for e in executions)),
                             "all_page": str(page_count * 80000), "attempts": len(executions)}
    assert all(len(hashes) == 1 for hashes in rules.values())
    return result, {"trace_count": len(result), "physical_executions": physical,
                    "flags": dict(flags), "charge_rule_source_hashes": {p: next(iter(h)) for p, h in sorted(rules.items())},
                    "scope": "Complete guest, page, cycle and scheduler ledgers; no dynamic instruction profiles or per-block source attribution were captured."}


def compare_capture(capture, traces, method):
    assert capture["ok"] is True
    if method == "noop":
        assert capture["reply"] is None
    else:
        assert capture["reply"] is not None
    if capture["reply"] is not None and "ok" in capture["reply"]:
        assert capture["reply"]["ok"] is True and capture["reply"]["error"] == ""
    saved = traces[capture["endpoint"]["tracePath"]]
    entry, receipt = saved["entry"], saved["receipt"]
    endpoint = capture["endpoint"]
    assert entry["function"] == "canister_update " + method
    assert endpoint["instructions"] == entry["instructions"]
    assert endpoint["pageAccessInstructions"] == entry["page_access_instructions"]
    assert endpoint["cycleDebit"] == receipt["cycleDebit"]
    assert endpoint["memoryDetailsAvailable"] is True
    assert endpoint["accessedHeapRegions"] == entry["accessed_pages"]
    assert endpoint["dirtyHeapRegions"] == entry["dirty_pages"]
    accounting = endpoint["executionAccounting"]
    assert accounting["physicalAttempts"] == saved["attempts"]
    assert accounting["committedMessageInstructions"] == entry["instructions"]
    assert accounting["allAttemptRoundInstructions"] == saved["all_round"]
    assert accounting["allAttemptPageInstructions"] == saved["all_page"]
    assert accounting["allAttemptMemoryDetailsAvailable"] is True


def exact_bytes(value):
    if isinstance(value, list):
        return bytes(value)
    assert isinstance(value, dict)
    assert set(value) == {str(i) for i in range(len(value))}
    return bytes(value[str(i)] for i in range(len(value)))


def audit_xof(correctness, reference, traces):
    assert correctness["xof_bytewise_cases"] == 64
    cases = reference["xof_probe"]["cases"]
    expected = reference["xof_probe"]["expected"]
    assert len(cases) == len(expected) == 64
    indices = []
    output_bytes = 0
    digest = hashlib.sha256()
    for cohort in correctness["xof"]:
        compare_capture(cohort["capture"], traces, "probe_xof")
        records = cohort["capture"]["reply"]["records"]
        assert len(records) == len(cohort["case_indices"])
        cohort_bytes = 0
        for index, record in zip(cohort["case_indices"], records):
            case = cases[index]
            assert isinstance(case["position"], str), "High positions must not pass through JSON floating point"
            start, length = int(case["position"]), case["output_len"]
            assert 0 <= start <= (1 << 64) - 1 and start + length <= (1 << 64) - 1
            actual = exact_bytes(record["output"])
            assert actual == bytes(expected[index]["output"])
            assert len(actual) == length
            assert record["canaries_ok"] is True
            assert int(record["end_position"]) == int(expected[index]["end_position"]) == start + length
            digest.update(index.to_bytes(4, "little")); digest.update(actual)
            indices.append(index)
            output_bytes += length; cohort_bytes += length
        assert cohort_bytes <= 24 * 1024
    assert indices == list(range(64))
    assert {c["mode"] for c in cases} == {0, 1, 2}
    lengths = {0, 1, 63, 64, 65, 255, 256, 257, 272, 511, 512, 513, 1024, 4097}
    for mode in range(3):
        assert {c["output_len"] for c in cases if c["mode"] == mode} == lengths
    assert {c["chunk"] for c in cases} == {0, 1, 16, 63, 64, 65, 257}
    assert {c["output_offset"] for c in cases} == set(range(32))
    assert {c["message_len"] for c in cases} == {0, 1, 63, 64, 65, 73, 1023, 1024, 1025}
    carry_start = ((1 << 32) - 3) * 64
    assert any(int(c["position"]) == carry_start and c["output_len"] >= 257 and c["chunk"] in [0, 257] for c in cases)
    assert any(int(c["position"]) + c["output_len"] == (1 << 64) - 1 for c in cases)
    return {"status": "PASS", "cases": 64, "cohorts": len(correctness["xof"]),
            "bytes_compared": output_bytes, "indexed_output_sha256": digest.hexdigest(),
            "modes": ["hash", "keyed hash", "derive key"], "output_lengths_per_mode": sorted(lengths),
            "message_lengths": sorted({c["message_len"] for c in cases}),
            "chunks": sorted({c["chunk"] for c in cases}), "destination_offsets": list(range(32)),
            "low32_counter_carry_in_four_block_path": True, "near_u64_max_byte_positions": True,
            "canaries_and_exact_end_positions": True,
            "scope": "Actual installed underlying BLAKE3 XOF bytes versus native reference; compact GC prefix construction additionally has native full-byte equivalence tests and target checksum comparisons."}


def audit_run(run, result_dir, expected_features):
    directory = run / result_dir
    artifact, archive = audit_artifact(run, result_dir, expected_features)
    session = audit_session(directory)
    traces, trace_summary = audit_traces(directory, artifact["wasm_sha256"])
    assert len(traces) == 373
    reference_bytes = (run / "native-reference.json").read_bytes()
    reference = json.loads(reference_bytes)
    reference_receipt = read(run / "native-reference-receipt.json")
    assert sha(reference_bytes) == reference_receipt["reference_sha256"]
    assert reference_receipt["portable_aes"] is True and "--cfg aes_force_soft" in reference_receipt["rustflags"]
    assert reference_receipt["sdk_commit"] == "d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b"
    assert reference_receipt["factory_commit"] == artifact["commit"]
    if Path(reference_receipt["binary"]).exists():
        assert sha(Path(reference_receipt["binary"]).read_bytes()) == reference_receipt["binary_sha256"]
    source_matches = 0
    for path, digest in reference_receipt["source_sha256"].items():
        saved = archive.get(str(ROOT / path))
        if saved is not None:
            assert saved["sha256"] == digest, path
            source_matches += 1
    assert reference["native_exhaustive_pairs"] == 65536 and reference["instrumentation"] is False
    expected = {(r["case_id"], r["batch"], r["prg_bytes"]): r for r in reference["rows"]}
    results_bytes = (directory / "results.json").read_bytes()
    results, plan = json.loads(results_bytes), read(directory / "plan.json")
    assert results["status"] == "PASS"
    assert len(plan["measured"]) == len(expected) == 46 and len(plan["blocked"]) == 52
    rows = results["rows"]
    assert len(rows) == 144
    assert [json.loads(line) for line in (directory / "rows.jsonl").read_text().splitlines()] == rows
    measured = [r for r in rows if r["status"] == "MEASURED"]
    blocked = [r for r in rows if r["status"] == "BLOCKED"]
    assert len(measured) == 92 and len(blocked) == 52
    assert len(results["details"]) == 46
    native_items = 0
    differences = []
    body_rows = {}
    covered = set()
    for row in measured:
        harness = row["benchmark"].endswith(".empty-harness")
        case = row["benchmark"].removesuffix(".empty-harness")
        key = (case, row["batch"], row["prg_bytes"])
        assert key in expected and row["sample_count"] == len(row["samples"]) == 2
        assert row["artifact_hash"] == artifact["wasm_sha256"] and row["source_commit"] == artifact["commit"]
        assert sorted(row["artifact_features"]) == sorted(expected_features)
        assert row["suite_id"] == results["suite_id"] == reference["suite_id"]
        for name in ["sent_payload_bytes", "received_payload_bytes", "sent_framing_bytes", "received_framing_bytes", "rounds", "peak_heap_bytes", "wall_time_median_ns", "wall_time_p95_ns"]:
            assert row[name] is None, (key, name)
        for name in ["logical_ot_count", "generated_ot_count", "check_ot_count", "base_ot_count"]:
            assert row[name] == 0
        for sample in row["samples"]:
            compare_capture(sample, traces, "run")
            covered.add(sample["endpoint"]["tracePath"])
            reply = sample["reply"]
            assert reply["control"] == harness and reply["batch"] == row["batch"]
            assert reply["checked_outputs"] == (0 if harness else row["batch"])
            assert len(reply["checksums"]) == row["batch"]
            if not harness:
                assert reply["checksum"] == expected[key]["checksum"]
                assert reply["checksums"] == expected[key]["checksums"]
                native_items += len(reply["checksums"])
            assert int(reply["prelude_instructions"]) + int(reply["body_instructions"]) + int(reply["check_instructions"]) <= int(sample["endpoint"]["instructions"])
        assert row["raw_cost"] == middle(s["reply"]["body_instructions"] for s in row["samples"])
        assert row["whole_message_cost"] == middle(s["endpoint"]["instructions"] for s in row["samples"])
        assert row["page_fee_cost"] == middle(s["endpoint"]["pageAccessInstructions"] for s in row["samples"])
        assert row["cost_per_operation"] == {"numerator": row["raw_cost"], "denominator": str(row["batch"])}
        assert row["whole_message_cost_per_operation"] == {"numerator": row["whole_message_cost"], "denominator": str(row["batch"])}
        if row["scenario"] == "equality8-gate-only":
            assert row["query_count"] == row["batch"]
            assert row["cost_per_query"] == row["cost_per_operation"]
            assert row["logical_garbling_bytes"] == (None if harness else 352 * row["batch"])
            assert row["logical_return_label_bytes"] == (None if harness else 16 * row["batch"])
        else:
            assert row["cost_per_query"] is None and row["query_count"] == 0
        if harness:
            assert row["harness_cost"] is None and row["adjusted_cost"] is None
        else:
            controls = next(r for r in measured if r["benchmark"] == case + ".empty-harness" and r["batch"] == key[1] and r["prg_bytes"] == key[2])
            assert row["harness_cost"] == controls["raw_cost"]
            assert int(row["adjusted_cost"]) == int(row["raw_cost"]) - int(row["harness_cost"])
            body_rows[key] = {name: row[name] for name in ["raw_cost", "whole_message_cost", "page_fee_cost", "harness_cost", "adjusted_cost"]}
        values = {"body": [s["reply"]["body_instructions"] for s in row["samples"]],
                  "prelude": [s["reply"]["prelude_instructions"] for s in row["samples"]],
                  "check": [s["reply"]["check_instructions"] for s in row["samples"]],
                  "whole": [s["endpoint"]["instructions"] for s in row["samples"]],
                  "page": [s["endpoint"]["pageAccessInstructions"] for s in row["samples"]],
                  "request_bytes": [s["benchmark_request_bytes"] for s in row["samples"]]}
        difference = {k: v for k, v in values.items() if v[0] != v[1]}
        if difference:
            differences.append({"benchmark": row["benchmark"], "batch": row["batch"], "differences": difference})
    assert len(body_rows) == 46
    for detail in results["details"]:
        assert len(detail["staging"]) == 4
        for staging in detail["staging"]:
            compare_capture(staging, traces, "setup")
            covered.add(staging["endpoint"]["tracePath"])
    for row in blocked:
        assert row["sample_count"] == 0
        for name in ["raw_cost", "harness_cost", "adjusted_cost", "cost_per_query", "generated_ot_count", "check_ot_count", "base_ot_count", "sent_payload_bytes", "received_payload_bytes", "sent_framing_bytes", "received_framing_bytes", "rounds", "wasm_pages", "peak_heap_bytes", "wall_time_median_ns", "wall_time_p95_ns"]:
            assert row[name] is None
    correctness = read(directory / "correctness.json")
    assert correctness["native_exhaustive_pairs"] == 65536 and correctness["wasm_bounded_pairs"] == 1024
    probe = correctness["probe"]
    compare_capture(probe, traces, "probe_equality")
    covered.add(probe["endpoint"]["tracePath"])
    assert probe["reply"]["answers"] == reference["probe"]["answers"]
    assert probe["reply"]["label_checksums"] == reference["probe"]["label_checksums"]
    assert probe["reply"]["answers"] == [p["alice"] == p["bob"] for p in reference["probe"]["pairs"]]
    xof = audit_xof(correctness, reference, traces)
    for cohort in correctness["xof"]:
        covered.add(cohort["capture"]["endpoint"]["tracePath"])
    noops = read(directory / "noop.json")
    assert len(noops) == 2
    for noop in noops:
        compare_capture(noop, traces, "noop")
        covered.add(noop["endpoint"]["tracePath"])
    assert covered == set(traces)
    csv_path = directory / "results.csv"
    csv_status = "unavailable after documented post-measurement CSV serialization failure"
    if csv_path.exists():
        csv.field_size_limit(10000000)
        table = list(csv.DictReader(csv_path.open()))
        assert len(table) == len(rows)
        for observed, wanted in zip(table, rows):
            for key, value in wanted.items():
                field = observed[key]
                if value is None:
                    assert field == ""
                elif isinstance(value, (dict, list)):
                    assert json.loads(field) == value
                elif isinstance(value, bool):
                    assert field == str(value).lower()
                else:
                    assert field == str(value)
        csv_status = "PASS: all 144 rows and all fields equal JSON, including nested exact integers"
    if (directory / "failure.json").exists():
        failure = read(directory / "failure.json")
        assert "serialize a BigInt" in failure["error"]
        assert failure["rows"] == rows
    for delta in differences:
        detail = next(d for d in results["details"] if d["plan"]["case_id"] == delta["benchmark"].removesuffix(".empty-harness") and d["plan"]["batch"] == delta["batch"])
        control = delta["benchmark"].endswith(".empty-harness")
        suffix = "-harness" if control else "-body"
        ids = [s["reply"]["fixture_id"] for s in detail["staging"] if s["label"].endswith(suffix)]
        delta["staged_fixture_ids"] = ids
        assert all(k in ["whole", "request_bytes"] for k in delta["differences"]), delta
        assert delta["differences"].get("request_bytes") == [2, 3]
        assert list(map(int, ids)) == [126, 128]
        assert int(delta["differences"]["whole"][1]) - int(delta["differences"]["whole"][0]) == 45
        delta["explanation"] = "Fixture ID 126 to 128 crosses the Wire u64 varint boundary, adding one request byte and 45 whole-update instructions. Body, prelude, check, page and checksum values are identical."
    return {"run": str(directory), "status": "PASS", "artifact": artifact, "session": session,
            "native_reference_sha256": sha(reference_bytes), "native_source_hashes_matched_in_archive": source_matches,
            "population": {"body_rows": 46, "harness_rows": 46, "blocked_rows": 52,
                           "body_samples": 92, "harness_samples": 92, "setup_samples": 184,
                           "probe_traces": 1, "xof_traces": len(correctness["xof"]), "noop_traces": 2,
                           "native_checksum_items_compared": native_items, "wasm_probe_pairs": 1024},
            "traces": trace_summary, "sample_differences": differences,
            "xof_bytewise": xof,
            "json_sha256": sha(results_bytes), "csv": csv_status,
            "costs": [{"benchmark": k[0], "batch": k[1], "prg_bytes": k[2], **v} for k, v in body_rows.items()]}


def audit_instrumented(run):
    directory = run / "instrumented-checks"
    artifact, _ = audit_artifact(run, "instrumented-checks", ["batched-aes", "instrumentation", "prg-simd", "prg-xof4"])
    session = audit_session(directory)
    traces, trace_summary = audit_traces(directory, artifact["wasm_sha256"])
    assert len(traces) == 3
    results = read(directory / "results.json")
    assert results["status"] == "PASS" and results["instrumented"] is True and results["rows"] == []
    correctness = read(directory / "correctness.json")
    compare_capture(correctness["probe"], traces, "probe_equality")
    counts = correctness["probe"]["reply"]["structural_counts"]["some"]
    per_query = {"alice_hashes": 28, "bob_hashes": 14, "alice_xors": 8, "bob_xors": 8,
                 "alice_nots": 8, "bob_nots": 8, "alice_ands": 7, "bob_ands": 7}
    assert {k: int(v) for k, v in counts.items()} == {k: v * 1024 for k, v in per_query.items()}
    native = read(run / "native-reference.json")["probe"]
    assert correctness["probe"]["reply"]["answers"] == native["answers"]
    assert correctness["probe"]["reply"]["label_checksums"] == native["label_checksums"]
    reference = read(run / "native-reference.json")
    xof = audit_xof(correctness, reference, traces)
    covered = {correctness["probe"]["endpoint"]["tracePath"]}
    covered.update(c["capture"]["endpoint"]["tracePath"] for c in correctness["xof"])
    assert covered == set(traces)
    return {"status": "PASS", "artifact": artifact, "session": session,
            "traces": trace_summary, "total_counts": counts, "per_query_counts": per_query,
            "xof_bytewise": xof,
            "scope": "Separate instrumented correctness image; zero primary performance rows."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", type=Path, default=ROOT / "playground/gc-20261031/final-round-001")
    parser.add_argument("--output", type=Path, default=REVIEW / "audit_final.json")
    args = parser.parse_args()
    runs = [audit_run(args.base, "results", []),
            audit_run(args.base, "optimized-results", ["batched-aes", "prg-simd", "prg-xof4"])]
    a, b = runs
    assert a["artifact"]["wasm_sha256"] != b["artifact"]["wasm_sha256"]
    assert [(r["benchmark"], r["batch"], r["prg_bytes"]) for r in a["costs"]] == [(r["benchmark"], r["batch"], r["prg_bytes"]) for r in b["costs"]]
    assert a["xof_bytewise"] == b["xof_bytewise"]
    assert a["native_reference_sha256"] == b["native_reference_sha256"]
    assert a["artifact"]["sdk_source_closure_sha256"] == b["artifact"]["sdk_source_closure_sha256"]
    instrumented = audit_instrumented(args.base)
    assert instrumented["xof_bytewise"] == b["xof_bytewise"]
    comparisons = []
    for baseline, optimized in zip(a["costs"], b["costs"]):
        comparisons.append({"benchmark": baseline["benchmark"], "batch": baseline["batch"],
                            "prg_bytes": baseline["prg_bytes"], "scalar": baseline,
                            "optimized": optimized,
                            "body_delta": str(int(optimized["raw_cost"]) - int(baseline["raw_cost"])),
                            "whole_delta": str(int(optimized["whole_message_cost"]) - int(baseline["whole_message_cost"])),
                            "page_delta": str(int(optimized["page_fee_cost"]) - int(baseline["page_fee_cost"]))})
    pinned_sources = read(REVIEW / "source-identities.json")["ic_source_review"]["files"]
    for item in [*runs, instrumented]:
        for source in pinned_sources:
            assert item["traces"]["charge_rule_source_hashes"][source["path"]] == source["sha256"]
            assert sha((Path("/srv/shared/ic") / source["path"]).read_bytes()) == source["sha256"]
    suite_bytes = (ROOT / "crypto/algo/garbled-circuit/suite.txt").read_bytes()
    noble = ROOT / "tests/pocketic/node_modules/@noble/hashes/blake3.js"
    module = "import{blake3}from'" + noble.as_uri() + "';import{readFileSync}from'node:fs';process.stdout.write(Buffer.from(blake3(readFileSync(0))).toString('hex'))"
    suite_hash = subprocess.run(["node", "--input-type=module", "-e", module], input=suite_bytes,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True).stdout.decode()
    assert suite_hash == read(args.base / "results/results.json")["suite_id"]
    result = {"schema": "gc-independent-final-optimization-audit-v1", "status": "PASS", "date": "2026-10-31",
              "method": "Independent Python archive/hash/trace/ledger/row checks; no Cargo build, no server, no source edits outside the assigned review directory.",
              "audit_script_sha256": sha(Path(__file__).read_bytes()), "runs": runs,
              "instrumented": instrumented, "comparisons": comparisons,
              "cross_run": {"separate_scalar_and_optimized_canonical_images": True, "all_46_populations_matched": True,
                            "native_reference_identical": True, "sdk_source_closure_identical": True,
                            "suite_id_independent_blake3": suite_hash,
                            "suite_blake3_backend": str(noble), "suite_blake3_backend_sha256": sha(noble.read_bytes())},
              "limits": ["Gate/function-stage costs, not OT or full private protocol costs.",
                         "No dynamic instruction profiles; exact source archives and charge-rule source identities are retained.",
                         "Two samples qualify saved IC counter results only; wall-time and peak-live-heap claims remain unmeasured.",
                         "Fixed-key garbling concrete security and malicious-GC security remain unqualified as documented in the primary-source review."]}
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"status": "PASS", "output": str(args.output), "runs": len(runs),
                      "primary_traces": sum(r["traces"]["trace_count"] for r in runs),
                      "instrumented_traces": instrumented["traces"]["trace_count"],
                      "artifact": b["artifact"]["wasm_sha256"]}))


if __name__ == "__main__":
    main()
