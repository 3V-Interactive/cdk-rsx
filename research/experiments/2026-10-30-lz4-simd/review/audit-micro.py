#!/usr/bin/env python3
"""Independently check saved LZ4 screen artifacts, traces and result bytes."""
import argparse
import base64
import collections
import gzip
import hashlib
import json
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def decode_block(encoded, capacity):
    """Small review-only decoder for validating successful standard blocks."""
    pos = 0
    output = bytearray()

    def extended(initial):
        nonlocal pos
        if initial != 15:
            return initial
        value = initial
        while True:
            if pos >= len(encoded):
                raise ValueError("truncated length")
            byte = encoded[pos]
            pos += 1
            value += byte
            if byte != 255:
                return value

    while True:
        if pos >= len(encoded):
            raise ValueError("missing token")
        token = encoded[pos]
        pos += 1
        literals = extended(token >> 4)
        if literals > len(encoded) - pos or literals > capacity - len(output):
            raise ValueError("literal bounds")
        output.extend(encoded[pos:pos + literals])
        pos += literals
        if pos == len(encoded):
            return bytes(output)
        if len(encoded) - pos < 2:
            raise ValueError("missing offset")
        offset = int.from_bytes(encoded[pos:pos + 2], "little")
        pos += 2
        length = 4 + extended(token & 15)
        if not offset or offset > len(output) or length > capacity - len(output):
            raise ValueError("match bounds")
        for _ in range(length):
            output.append(output[-offset])


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("results", type=Path)
    parser.add_argument("artifact", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    failures = []
    receipts = []
    result = load(args.results / "results.json")
    correctness = load(args.results / "correctness.json")
    artifact = load(args.results / "artifact.json")
    manifest_path = args.artifact / "compression-bench.manifest.json"
    manifest = load(manifest_path)
    host = load(args.results / "host-receipt.json")
    assert sha(manifest_path.read_bytes()) == artifact["manifestSha256"]
    assert manifest["wasmSha256"] == artifact["wasmSha256"]
    assert result["status"] == correctness["status"] == "PASS"
    assert manifest["sourceUnchangedDuringBuild"]
    for entry in manifest["outputs"]:
        path = args.artifact / Path(entry["path"]).name
        data = path.read_bytes()
        assert len(data) == entry["bytes"] and sha(data) == entry["sha256"], path
    archive_path = args.artifact / "compression-bench.source-archive.json.gz"
    archive = json.loads(gzip.decompress(archive_path.read_bytes()))
    prefix = archive["recorded_build_root"].rstrip("/") + "/"
    source_receipts = {x["path"].removeprefix(prefix): (x["bytes"], x["sha256"])
                       for x in manifest["sources"]}
    archive_receipts = {x["path"]: (x["bytes"], x["sha256"]) for x in archive["files"]}
    assert len(source_receipts) == len(manifest["sources"])
    assert len(archive_receipts) == len(archive["files"])
    assert source_receipts == archive_receipts
    for entry in archive["files"]:
        data = base64.b64decode(entry["contents_base64"])
        assert len(data) == entry["bytes"] and sha(data) == entry["sha256"], entry["path"]
    # Check the frozen benchmark counter/validation boundary, not a later live tree.
    driver = next(x for x in archive["files"] if x["path"].endswith(
        "/compression/bench/canister/src/driver/mod.rs"))
    driver_text = base64.b64decode(driver["contents_base64"]).decode()
    assert driver_text.index("let started = instructions();") < driver_text.index("let ended = instructions();")
    assert driver_text.index("let ended = instructions();") < driver_text.index(
        "block::decompress_into(bytes, &mut f.scratch)") < driver_text.index("let checked = instructions();")

    trace_paths = set()
    configuration_digests = set()
    charge_rule_digests = set()

    def check_endpoint(endpoint):
        path = Path(endpoint["tracePath"])
        if path in trace_paths:
            return
        trace_paths.add(path)
        compressed = path.read_bytes()
        raw = gzip.decompress(compressed)
        receipt = load(path.parent / "receipt.json")
        assert sha(compressed) == receipt["gzipSha256"]
        assert sha(raw) == receipt["rawSha256"]
        assert len(raw) == receipt["rawBytes"] and len(compressed) == receipt["gzipBytes"]
        trace = json.loads(raw)
        assert trace["server_binary_hash"] == host["pocketIcSha256"]
        charge_rule_digests.add(sha(json.dumps(trace["charge_rules"], sort_keys=True,
                                             separators=(",", ":")).encode()))
        for config in trace["runtime_configurations"].values():
            configuration_digests.add(sha(json.dumps(config, sort_keys=True,
                                                   separators=(",", ":")).encode()))
        for key in ["truncated", "dropped_instructions_incomplete", "runtime_costs_truncated",
                    "runtime_cost_totals_incomplete"]:
            assert not trace.get(key), (path, key)
        assert int(trace.get("dropped_executions", 0)) == 0
        assert int(trace.get("dropped_instructions", 0)) == 0
        rows = [x for x in trace["executions"] if x["api_type"] == "update"]
        assert len(rows) == 1
        row = rows[0]
        assert row["module_hash"] == manifest["wasmSha256"]
        assert row["outcome"] == "reply" and not row["detail_truncated"]
        assert row["disposition"]["state"] == "committed"
        assert row["instructions"] == endpoint["instructions"]
        assert row["page_access_instructions"] == endpoint["pageAccessInstructions"]
        access = sum(int(b) - int(a) for a, b in row["accessed_pages"])
        dirty = sum(int(b) - int(a) for a, b in row["dirty_pages"])
        assert int(row["page_access_instructions"]) == 80000 * (access + dirty)
        ledger = collections.Counter()
        for cost in trace["runtime_costs"]:
            if cost["unit"] == "cycles":
                ledger[cost["rule_id"]] += (-1 if cost["kind"] == "refund" else 1) * int(cost["amount"])
        debit = int(receipt["beforeCycles"]) - int(receipt["afterCycles"])
        assert debit == int(receipt["cycleDebit"]) == int(endpoint["cycleDebit"])
        assert sum(ledger.values()) == debit
        receipts.append({"path": str(path), "raw_sha256": sha(raw), "gzip_sha256": sha(compressed),
                         "instructions": int(row["instructions"]),
                         "page_instructions": int(row["page_access_instructions"]),
                         "cycle_balance": debit, "cycle_ledger": dict(ledger)})

    cases = []
    for index, batch in enumerate(correctness["batches"]):
        path = args.results / f"correctness-{index}.json.gz"
        subset = json.loads(gzip.decompress(path.read_bytes()))
        assert len(subset) == batch["cases"]
        cases.extend(subset)
        check_endpoint(batch["endpoint"])
    assert len(cases) == correctness["cases"]
    accepted = rejected = compressed_cases = 0
    for case in cases:
        reply = case["reply"]
        assert reply["guards_ok"]
        assert reply["decode_ok"] == case["expected_ok"], case["name"]
        if not reply["decode_ok"]:
            rejected += 1
            continue
        accepted += 1
        expected = bytes.fromhex(case["raw"])
        assert bytes.fromhex(reply["decoded"]) == expected, case["name"]
        assert decode_block(bytes.fromhex(case["encoded"]), case["capacity"]) == expected, case["name"]
        if case["compress"]:
            compressed_cases += 1
            assert decode_block(bytes.fromhex(reply["compressed"]), len(expected)) == expected, case["name"]
    assert rejected == correctness["rejected"]
    assert compressed_cases == correctness["upstreamCheckedWasmBlocks"]

    summaries = []
    for row in result["results"]:
        plan = row["row"]
        assert row["status"] == "measured"
        raw = (args.results / "inputs" / (plan["name"] + ".raw")).read_bytes()
        assert len(raw) == plan["length"]
        for phase in ["setup", "reference", "control", "warmup"]:
            if phase == "reference" and plan["direction"] == "compress":
                assert row[phase] is None
                continue
            assert row[phase]["ok"], (plan["label"], phase)
            check_endpoint(row[phase]["endpoint"])
        samples = []
        for sample in row["samples"]:
            assert sample["ok"] and sample["reply"]["ok"]
            reply = sample["reply"]
            assert reply["logical_operations"] == plan["batch"]
            assert int(reply["logical_input_bytes"]) == plan["batch"] * plan["length"]
            assert len(reply["written"]) == plan["batch"]
            assert reply["verified_outputs"] == (1 if plan["buffer"] == "single" else plan["batch"])
            assert reply["full_cohort_checked"] == (plan["buffer"] == "cohort")
            assert all(n == reply["written"][0] for n in reply["written"])
            check_endpoint(sample["endpoint"])
            output = sample["output"]
            data = Path(output["path"]).read_bytes()
            assert len(data) == output["bytes"] == reply["written"][0]
            assert sha(data) == output["sha256"]
            assert (decode_block(data, len(raw)) if plan["direction"] == "compress" else data) == raw
            samples.append({"sample": sample["sample"], "body_instructions": int(reply["body_instructions"]),
                            "prelude_instructions": int(reply["prelude_instructions"]),
                            "check_instructions": int(reply["check_instructions"]),
                            "whole_instructions": int(sample["endpoint"]["instructions"]),
                            "whole_page_instructions": int(sample["endpoint"]["pageAccessInstructions"]),
                            "whole_cycle_debit": int(sample["endpoint"]["cycleDebit"]),
                            "written": reply["written"][0], "output_sha256": sha(data)})
        assert not row["footprintCleared"]["active_fixture"]
        summaries.append({"row": plan, "samples": samples,
                          "footprint_staged": row["footprintStaged"],
                          "footprint_after": row["footprintAfter"],
                          "footprint_cleared": row["footprintCleared"]})
    assert len(summaries) == result["measuredRows"] == result["plannedRows"]
    output = {"status": "PASS", "failures": failures, "result_directory": str(args.results),
              "auditor_sha256": sha(Path(__file__).read_bytes()),
              "artifact_sha256": manifest["wasmSha256"], "artifact_commit": manifest["commit"],
              "host_commit": host["source"]["factoryCommit"], "sdk_commit": host["source"]["sdkCommit"],
              "server_sha256": host["pocketIcSha256"],
              "compiler": manifest["compiler"], "features": manifest["features"],
              "configuration_digests": sorted(configuration_digests),
              "charge_rule_digests": sorted(charge_rule_digests),
              "helper_sources": [{"path": x["path"], "sha256": x["sha256"]}
                                 for x in manifest["sources"]
                                 if x["path"].endswith(("/simd_match.rs", "/simd_copy.rs"))],
              "installed_wasm_bytes": (args.artifact / "compression-bench.wasm").stat().st_size,
              "archived_sources": len(archive["files"]), "checked_artifact_outputs": len(manifest["outputs"]),
              "correctness_cases": len(cases), "accepted_cases": accepted, "rejected_cases": rejected,
              "independently_decoded_wasm_blocks": compressed_cases,
              "checked_physical_updates": len(trace_paths), "trace_receipts": receipts,
              "rows": summaries,
              "scope": "Read-only audit of saved actual-Wasm receipts, checked archive bytes and independently decoded successful LZ4 blocks. Counter0 body includes its recorded loop/codec/probe region; whole updates also include local postvalidation. No phase subtraction, page/object attribution, rerun or extrapolation."}
    args.output.write_text(json.dumps(output, indent=2) + "\n")
    print(json.dumps({key: output[key] for key in ["status", "artifact_sha256", "installed_wasm_bytes",
        "archived_sources", "checked_artifact_outputs", "correctness_cases", "accepted_cases",
        "rejected_cases", "independently_decoded_wasm_blocks", "checked_physical_updates"]}))


if __name__ == "__main__":
    main()
