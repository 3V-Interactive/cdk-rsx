#!/usr/bin/env python3
"""Read-only independent validation of the second-round GF/AES32/experimental-PRG images.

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
import struct


PINNED_PIC = "6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6"
ROOT = Path("/srv/shared/code/newstack")
REVIEW = Path(__file__).resolve().parent
PROFILE_IDS = ["game-prg-chacha8-v1", "game-prg-chacha12-v1", "control-prg-chacha20-v1"]
PROFILE_CONTEXTS = ["p2p-gc-bench/game-prg/chacha8/v1/session-key", "p2p-gc-bench/game-prg/chacha12/v1/session-key", "p2p-gc-bench/game-prg/chacha20-control/v1/session-key"]
AES32_PROFILE = "rustcrypto-aes128-fixslice32-v1"
MAX_GAME_BYTES = 1 << 38
NOBLE = ROOT / "tests/pocketic/node_modules/@noble/hashes/blake3.js"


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
        if row["path"].startswith(("crypto/algo/garbled-circuit/", "crypto/algo/aes/", "crypto/algo/prg/", "crypto/bench/garbled-circuit/")):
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
    assert len(traces) == 639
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
    assert len(reference["rows"]) == len(expected) == 79
    results_bytes = (directory / "results.json").read_bytes()
    results, plan = json.loads(results_bytes), read(directory / "plan.json")
    assert results["status"] == "PASS"
    assert len(plan["measured"]) == len(expected) == 79 and len(plan["blocked"]) == 52
    rows = results["rows"]
    assert len(rows) == 210
    assert [json.loads(line) for line in (directory / "rows.jsonl").read_text().splitlines()] == rows
    measured = [r for r in rows if r["status"] == "MEASURED"]
    blocked = [r for r in rows if r["status"] == "BLOCKED"]
    assert len(measured) == 158 and len(blocked) == 52
    assert len(results["details"]) == 79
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
        audit_profile(row, expected[key], results, reference)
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
        if row["scenario"] == "aes128-general-key":
            width = {"aes32-block": 1, "aes32-pair": 2, "aes32-four": 4}[case]
            assert row["blocks_per_invocation"] == width
            assert row["logical_block_count"] == row["batch"] * width
            assert row["cost_per_block"] == {"numerator": row["raw_cost"], "denominator": str(row["batch"] * width)}
        if row["scenario"] in ["equality8-gate-only", "application-prg"]:
            assert row["query_count"] == row["batch"]
            assert row["cost_per_query"] == row["cost_per_operation"]
            if row["scenario"] == "equality8-gate-only":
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
    assert len(body_rows) == 79
    assert native_items == 2 * sum(row["batch"] for row in reference["rows"])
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
    game, aes32 = audit_primitive_probes(correctness, reference, traces)
    for cohort in correctness["xof"]:
        covered.add(cohort["capture"]["endpoint"]["tracePath"])
    covered.update(c["capture"]["endpoint"]["tracePath"] for c in correctness["game"])
    covered.add(correctness["aes32"]["endpoint"]["tracePath"])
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
        csv_status = "PASS: all 210 rows and all fields equal JSON, including nested exact integers"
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
            "population": {"body_rows": 79, "harness_rows": 79, "blocked_rows": 52,
                           "body_samples": 158, "harness_samples": 158, "setup_samples": 316,
                           "probe_traces": 1, "xof_traces": len(correctness["xof"]), "noop_traces": 2,
                           "game_prg_traces": len(correctness["game"]), "aes32_traces": 1,
                           "native_checksum_items_compared": native_items, "wasm_probe_pairs": 1024},
            "traces": trace_summary, "sample_differences": differences,
            "xof_bytewise": xof,
            "game_prg_bytewise": game, "aes32_bytewise": aes32,
            "json_sha256": sha(results_bytes), "csv": csv_status,
            "costs": [{"benchmark": k[0], "batch": k[1], "prg_bytes": k[2], **v} for k, v in body_rows.items()]}


def audit_instrumented(run):
    directory = run / "instrumented-checks"
    artifact, _ = audit_artifact(run, "instrumented-checks", ["batched-aes", "instrumentation", "prg-simd", "prg-xof4"])
    session = audit_session(directory)
    traces, trace_summary = audit_traces(directory, artifact["wasm_sha256"])
    assert len(traces) == 5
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
    game, aes32 = audit_primitive_probes(correctness, reference, traces)
    covered = {correctness["probe"]["endpoint"]["tracePath"]}
    covered.update(c["capture"]["endpoint"]["tracePath"] for c in correctness["xof"])
    covered.update(c["capture"]["endpoint"]["tracePath"] for c in correctness["game"])
    covered.add(correctness["aes32"]["endpoint"]["tracePath"])
    assert covered == set(traces)
    return {"status": "PASS", "artifact": artifact, "session": session,
            "traces": trace_summary, "total_counts": counts, "per_query_counts": per_query,
            "xof_bytewise": xof,
            "game_prg_bytewise": game, "aes32_bytewise": aes32,
            "scope": "Separate instrumented correctness image; zero primary performance rows."}


def audit_profile(row, native, results, reference):
    assert results["gc_suite_id"] == reference["suite_id"]
    expected_profiles = [{"gc_suite_compatible": False, "profile_id": name, "key_context": context}
                         for name, context in zip(PROFILE_IDS, PROFILE_CONTEXTS)]
    assert results["standalone_profiles"] == reference["standalone_profiles"] == expected_profiles
    if "profile_id" in native:
        assert row["profile_id"] == native["profile_id"]
        assert row["suite_id"] is None and row["suite_name"] is None
        assert row["gc_suite_compatible"] is False
        if row["profile_id"] in PROFILE_IDS:
            index = PROFILE_IDS.index(row["profile_id"])
            assert row["key_context"] == native["key_context"] == PROFILE_CONTEXTS[index]
            assert row["scenario"] == "application-prg"
        else:
            assert row["profile_id"] == AES32_PROFILE
            assert row["key_context"] is None and row["scenario"] == "aes128-general-key"
    else:
        assert row["suite_id"] == row["profile_id"] == reference["suite_id"]
        assert row["gc_suite_compatible"] is True and row["key_context"] is None
    assert "per-query temporary stream/helper drops" in row["raw_cost_scope"]


def chacha_block(key, nonce, counter, rounds):
    """Separate Python interpretation, anchored to pinned Botan output below."""
    assert len(key) == 32 and len(nonce) == 12 and 0 <= counter < (1 << 32)
    mask = (1 << 32) - 1
    initial = list(struct.unpack("<4I", b"expand 32-byte k"))
    initial += list(struct.unpack("<8I", key))
    initial += [counter] + list(struct.unpack("<3I", nonce))
    state = initial.copy()

    def rotate(value, distance):
        return ((value << distance) | (value >> (32 - distance))) & mask

    def quarter(a, b, c, d):
        state[a] = (state[a] + state[b]) & mask
        state[d] = rotate(state[d] ^ state[a], 16)
        state[c] = (state[c] + state[d]) & mask
        state[b] = rotate(state[b] ^ state[c], 12)
        state[a] = (state[a] + state[b]) & mask
        state[d] = rotate(state[d] ^ state[a], 8)
        state[c] = (state[c] + state[d]) & mask
        state[b] = rotate(state[b] ^ state[c], 7)

    for _ in range(rounds // 2):
        for indices in [(0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15),
                        (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14)]:
            quarter(*indices)
    return struct.pack("<16I", *((a + b) & mask for a, b in zip(initial, state)))


def chacha_bytes(key, nonce, position, length, rounds):
    assert 0 <= position <= position + length <= MAX_GAME_BYTES
    output = bytearray()
    while len(output) < length:
        offset = position % 64
        block = chacha_block(key, nonce, position // 64, rounds)
        take = min(64 - offset, length - len(output))
        output += block[offset:offset + take]
        position += take
    return bytes(output)


def fixture_bytes(seed, index=0, length=32):
    mask = (1 << 64) - 1
    state = seed ^ ((index * 0xd1342543de82ef95) & mask)
    result = bytearray()
    while len(result) < length:
        state = (state + 0x9e3779b97f4a7c15) & mask
        value = ((state ^ (state >> 30)) * 0xbf58476d1ce4e5b9) & mask
        value = ((value ^ (value >> 27)) * 0x94d049bb133111eb) & mask
        value ^= value >> 31
        result += value.to_bytes(8, "little")
    return bytes(result[:length])


def node_json(source, value):
    result = subprocess.run(["node", "--input-type=module", "-e", source],
                            input=json.dumps(value).encode(), stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, check=True)
    return json.loads(result.stdout)


def independent_primitive_reference(reference):
    fixture = ROOT / "crypto/algo/prg/fixtures/ietf-vectors.tsv"
    assert sha(fixture.read_bytes()) == "86068e190fbe3bb9e124bf079c672b2624ae4fee600bd5ff77dcaa924cc521b8"
    rows = list(csv.DictReader(fixture.open(), delimiter="\t"))
    assert len(rows) == 88
    for row in rows:
        actual = chacha_bytes(bytes.fromhex(row["key_hex"]), bytes.fromhex(row["nonce_hex"]),
                              int(row["position_decimal"]), len(row["keystream_hex"]) // 2,
                              int(row["rounds"]))
        assert actual.hex() == row["keystream_hex"], row["name"]
    seed = int(reference["seed"])
    master = fixture_bytes(seed ^ 0x47414d455f505247)
    session = fixture_bytes(seed ^ 0x47435f42454e4348)
    derivation = "import{blake3}from'" + NOBLE.as_uri() + "';import{readFileSync}from'node:fs';const a=JSON.parse(readFileSync(0,'utf8'));process.stdout.write(JSON.stringify(a.contexts.map(context=>Buffer.from(blake3(Buffer.from(a.material,'hex'),{context:new TextEncoder().encode(context),dkLen:32})).toString('hex'))))"
    keys = [bytes.fromhex(value) for value in node_json(derivation, {"contexts": PROFILE_CONTEXTS, "material": (master + session).hex()})]
    assert len(set(keys)) == 3
    cases = reference["game_prg_probe"]["cases"]
    expected = reference["game_prg_probe"]["expected"]
    assert len(cases) == len(expected) == 44
    for case, output in zip(cases, expected):
        assert isinstance(case["position"], str) and isinstance(case["query"], str)
        position, length = int(case["position"]), case["output_len"]
        accepted = position + length <= MAX_GAME_BYTES
        assert output["accepted"] is accepted
        assert int(output["end_position"]) == (position + length if accepted else position)
        if accepted:
            nonce = int(case["query"]).to_bytes(8, "little") + bytes([case["purpose"], 0, 0, 0])
            actual = chacha_bytes(keys[case["profile"]], nonce, position, length, [8, 12, 20][case["profile"]])
        else:
            actual = bytes([0xa5]) * length
        assert actual == bytes(output["output"])
    aes = reference["aes32_probe"]
    openssl = node_json("import{createCipheriv}from'node:crypto';import{readFileSync}from'node:fs';const a=JSON.parse(readFileSync(0,'utf8'));process.stdout.write(JSON.stringify({openssl:process.versions.openssl,node:process.version,outputs:a.map(x=>{const c=createCipheriv('aes-128-ecb',Buffer.from(x.key),null);c.setAutoPadding(false);return [...Buffer.concat([c.update(Buffer.from(x.input.slice(0,x.blocks).flat())),c.final()])];})}))", aes["cases"])
    assert openssl["outputs"] == aes["expected"]
    assert bytes(aes["expected"][0]).hex() == "69c4e0d86a7b0430d8cdb78070b4c55a"
    return {"status": "PASS", "python_chacha_kat_rows": 88,
            "python_chacha_kat_bytes": sum(len(row["keystream_hex"]) // 2 for row in rows),
            "kat_fixture_sha256": sha(fixture.read_bytes()), "game_probe_cases": 44,
            "game_full_bytes": sum(case["output_len"] for case in cases),
            "kdf_backend": str(NOBLE), "kdf_backend_sha256": sha(NOBLE.read_bytes()),
            "aes_independent_backend": "Node crypto/OpenSSL AES-128-ECB, no padding", "aes_backend_version": openssl["openssl"],
            "node_version": openssl["node"], "aes_cases": len(aes["cases"]),
            "aes_full_bytes": sum(map(len, aes["expected"])),
            "scope": "Independent JS BLAKE3 KDF + Python ChaCha bytes and Node OpenSSL AES anchor the saved native full-byte reference, outside all timed runtime regions."}


def audit_primitive_probes(correctness, reference, traces):
    cases = reference["game_prg_probe"]["cases"]
    expected = reference["game_prg_probe"]["expected"]
    assert correctness["game_prg_bytewise_cases"] == len(cases) == 44
    seen, digest, byte_count, rejected = [], hashlib.sha256(), 0, 0
    for cohort in correctness["game"]:
        compare_capture(cohort["capture"], traces, "probe_game_prg")
        records = cohort["capture"]["reply"]["records"]
        assert len(records) == len(cohort["case_indices"])
        cohort_bytes = 0
        for index, record in zip(cohort["case_indices"], records):
            case, native = cases[index], expected[index]
            position, length = int(case["position"]), case["output_len"]
            actual = exact_bytes(record["output"])
            assert actual == bytes(native["output"]) and len(actual) == length
            assert record["accepted"] == native["accepted"] == (position + length <= MAX_GAME_BYTES)
            assert int(record["end_position"]) == int(native["end_position"]) == (position + length if record["accepted"] else position)
            assert record["canaries_ok"] is True
            if not record["accepted"]:
                assert actual == bytes([0xa5]) * length
                rejected += 1
            seen.append(index); byte_count += length; cohort_bytes += length
            digest.update(index.to_bytes(4, "little")); digest.update(actual)
        assert cohort_bytes <= 24 * 1024 and len(records) <= 64
    assert seen == list(range(44)) and rejected == 3
    assert {c["output_offset"] for c in cases} == set(range(32))
    assert {c["chunk"] for c in cases} == {0, 1, 16, 63, 64, 65, 257}
    assert {c["purpose"] for c in cases} == {0, 1, 2, 255}
    assert any(int(c["query"]) == (1 << 64) - 1 for c in cases)
    for profile in range(3):
        for position, length in [(MAX_GAME_BYTES - 64, 64), (MAX_GAME_BYTES - 1, 1), (MAX_GAME_BYTES, 0), (MAX_GAME_BYTES, 1)]:
            assert any(c["profile"] == profile and int(c["position"]) == position and c["output_len"] == length for c in cases)
    game = {"status": "PASS", "cases": 44, "bytes_compared": byte_count,
            "indexed_output_sha256": digest.hexdigest(), "cohorts": len(correctness["game"]),
            "profiles": PROFILE_IDS, "terminal_full_partial_empty_reject_per_profile": True,
            "rejections_before_write_and_advance": rejected, "canaries_and_end_positions": True,
            "destination_offsets": list(range(32)), "scope": "Actual installed Wasm output/acceptance/position versus independently anchored native full-byte reference."}
    aes_capture = correctness["aes32"]
    compare_capture(aes_capture, traces, "probe_aes32")
    actual_outputs = [exact_bytes(x) for x in aes_capture["reply"]["outputs"]]
    expected_outputs = [bytes(x) for x in reference["aes32_probe"]["expected"]]
    assert correctness["aes32_bytewise_cases"] == len(actual_outputs) == len(expected_outputs) == 32
    assert actual_outputs == expected_outputs
    assert {c["blocks"] for c in reference["aes32_probe"]["cases"]} == {1, 2, 4}
    aes32 = {"status": "PASS", "cases": 32, "bytes_compared": sum(map(len, actual_outputs)),
             "ordered_output_sha256": sha(b"".join(actual_outputs)), "profile": AES32_PROFILE,
             "actual_blocks_per_call": [1, 2, 4], "fips197_and_general_keys": True,
             "scope": "Actual installed Wasm bytes versus registry native AES, additionally checked with independent OpenSSL outside timed regions."}
    return game, aes32


def delta_rows(before, after):
    before_keys = [(r["benchmark"], r["batch"], r["prg_bytes"]) for r in before]
    after_keys = [(r["benchmark"], r["batch"], r["prg_bytes"]) for r in after]
    assert before_keys == after_keys
    return [{"benchmark": old["benchmark"], "batch": old["batch"], "prg_bytes": old["prg_bytes"],
             "before": old, "after": new,
             **{field + "_delta": str(int(new[field]) - int(old[field]))
                for field in ["raw_cost", "whole_message_cost", "page_fee_cost"]}}
            for old, new in zip(before, after)]


def audit_previous_contract(base, current_reference, current_costs):
    previous = ROOT / "playground/gc-20261031/final-round-001"
    previous_reference_bytes = (previous / "native-reference.json").read_bytes()
    reference = json.loads(previous_reference_bytes)
    wanted = {(r["case_id"], r["batch"], r["prg_bytes"]): r for r in current_reference["rows"]}
    assert len(reference["rows"]) == 46
    for row in reference["rows"]:
        current = wanted[(row["case_id"], row["batch"], row["prg_bytes"])]
        assert row["checksum"] == current["checksum"] and row["checksums"] == current["checksums"]
    old_results_bytes = (previous / "optimized-results/results.json").read_bytes()
    old_results = json.loads(old_results_bytes)
    old_audit_bytes = (REVIEW / "audit_final.json").read_bytes()
    assert sha(old_audit_bytes) == "b2c4da6214e3b34f219ba7fa8ea7c3d9c639db4ac60153a7036070e3f471b298"
    prior = json.loads(old_audit_bytes)
    prior_run = next(r for r in prior["runs"] if r["run"].endswith("/optimized-results"))
    assert prior_run["json_sha256"] == sha(old_results_bytes)
    assert prior_run["native_reference_sha256"] == sha(previous_reference_bytes)
    old_costs = [{"benchmark": row["benchmark"], "batch": row["batch"], "prg_bytes": row["prg_bytes"],
                  **{name: row[name] for name in ["raw_cost", "whole_message_cost", "page_fee_cost", "harness_cost", "adjusted_cost"]}}
                 for row in old_results["rows"] if row["status"] == "MEASURED" and not row["benchmark"].endswith(".empty-harness")]
    new_costs = [r for r in current_costs if (r["benchmark"], r["batch"], r["prg_bytes"]) in
                 {(r["benchmark"], r["batch"], r["prg_bytes"]) for r in old_costs}]
    return {"status": "PASS", "frozen_gc_populations": 46, "all_native_outputs_unchanged": True,
            "prior_audit_sha256": sha(old_audit_bytes), "prior_results_sha256": sha(old_results_bytes),
            "comparisons": delta_rows(old_costs, new_costs),
            "scope": "Historical qualified optimized artifact versus current optimized artifact. Whole artifacts changed; these are measured differences, not isolated causal attribution to GF arithmetic."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", type=Path, default=ROOT / "playground/gc-20261031/round2-001")
    parser.add_argument("--output", type=Path, default=REVIEW / "audit_round2.json")
    args = parser.parse_args()
    reference = read(args.base / "native-reference.json")
    independent = independent_primitive_reference(reference)
    runs = [audit_run(args.base, "results", []),
            audit_run(args.base, "optimized-results", ["batched-aes", "prg-simd", "prg-xof4"]),
            audit_run(args.base, "aes32-results", ["aes32", "prg-simd", "prg-xof4"])]
    a, b, c = runs
    assert len({r["artifact"]["wasm_sha256"] for r in runs}) == 3
    assert len({r["native_reference_sha256"] for r in runs}) == 1
    assert len({r["artifact"]["sdk_source_closure_sha256"] for r in runs}) == 1
    assert a["artifact"]["archive_gc_source_hashes"] == b["artifact"]["archive_gc_source_hashes"] == c["artifact"]["archive_gc_source_hashes"]
    instrumented = audit_instrumented(args.base)
    for group in [*runs, instrumented]:
        for probe in ["xof_bytewise", "game_prg_bytewise", "aes32_bytewise"]:
            assert group[probe] == a[probe]
    pinned_sources = read(REVIEW / "source-identities.json")["ic_source_review"]["files"]
    for item in [*runs, instrumented]:
        for source in pinned_sources:
            assert item["traces"]["charge_rule_source_hashes"][source["path"]] == source["sha256"]
            assert sha((Path("/srv/shared/ic") / source["path"]).read_bytes()) == source["sha256"]
    suite_bytes = (ROOT / "crypto/algo/garbled-circuit/suite.txt").read_bytes()
    module = "import{blake3}from'" + NOBLE.as_uri() + "';import{readFileSync}from'node:fs';process.stdout.write(Buffer.from(blake3(readFileSync(0))).toString('hex'))"
    suite_hash = subprocess.run(["node", "--input-type=module", "-e", module], input=suite_bytes,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True).stdout.decode()
    assert suite_hash == read(args.base / "results/results.json")["gc_suite_id"] == reference["suite_id"]
    result = {"schema": "gc-independent-round2-optimization-audit-v1", "status": "PASS", "date": "2026-10-31",
              "method": "Independent Python archive/hash/trace/ledger/row checks, Python ChaCha+JS KDF and OpenSSL AES full-byte reference checks; no Cargo build, no server, no source edits outside the assigned review directory.",
              "audit_script_sha256": sha(Path(__file__).read_bytes()), "runs": runs,
              "instrumented": instrumented, "independent_primitive_reference": independent,
              "comparisons": {"scalar_to_optimized64": delta_rows(a["costs"], b["costs"]),
                              "optimized64_to_aes32": delta_rows(b["costs"], c["costs"])},
              "previous_frozen_contract": audit_previous_contract(args.base, reference, b["costs"]),
              "cross_run": {"separate_scalar_optimized64_aes32_images": True, "all_79_populations_matched": True,
                            "all_full_byte_probes_identical": True, "native_reference_identical": True,
                            "sdk_source_closure_identical": True, "crypto_source_hashes_identical": True,
                            "standalone_profiles_never_claim_frozen_gc_suite": True,
                            "suite_id_independent_blake3": suite_hash,
                            "suite_blake3_backend": str(NOBLE), "suite_blake3_backend_sha256": sha(NOBLE.read_bytes())},
              "limits": ["Gate/function-stage and explicitly separate application-PRG costs, not OT or full private protocol costs.",
                         "ChaCha8/12 are experimental profiles with distinct byte contracts and no new quantitative security claim.",
                         "No dynamic instruction profiles; exact source archives and charge-rule source identities are retained.",
                         "Two samples qualify saved IC counter results only; wall-time and peak-live-heap claims remain unmeasured.",
                         "Source-owner wiping does not guarantee register/compiler-spill erasure.",
                         "Fixed-key garbling concrete security and malicious-GC security remain unqualified as documented in the primary-source review."]}
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"status": "PASS", "output": str(args.output), "runs": len(runs),
                      "primary_traces": sum(r["traces"]["trace_count"] for r in runs),
                      "instrumented_traces": instrumented["traces"]["trace_count"],
                      "optimized64_artifact": b["artifact"]["wasm_sha256"], "aes32_artifact": c["artifact"]["wasm_sha256"]}))


if __name__ == "__main__":
    main()

