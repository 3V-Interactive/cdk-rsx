#!/usr/bin/env python3
"""Read-only follow-up to audit-micro.py for the selected direct helper call."""
import argparse
import base64
import collections
import gzip
import hashlib
import json
import re
import subprocess
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("public_audit", type=Path)
    parser.add_argument("artifact", type=Path)
    parser.add_argument("selected_source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    audit = json.loads(args.public_audit.read_bytes())
    assert audit["status"] == "PASS" and audit["features"] == ["match-probe"]
    directory = Path(audit["result_directory"])
    probe = json.loads((directory / "correctness.json").read_bytes())["matchProbe"]
    assert probe["cases"] == 16 * 16 * 66
    path = Path(probe["endpoint"]["tracePath"])
    compressed = path.read_bytes()
    raw = gzip.decompress(compressed)
    receipt = json.loads((path.parent / "receipt.json").read_bytes())
    trace = json.loads(raw)
    assert sha(compressed) == receipt["gzipSha256"]
    assert sha(raw) == receipt["rawSha256"]
    assert len(raw) == receipt["rawBytes"] and len(compressed) == receipt["gzipBytes"]
    assert trace["server_binary_hash"] == audit["server_sha256"]
    for key in ("truncated", "dropped_instructions_incomplete", "runtime_costs_truncated",
                "runtime_cost_totals_incomplete"):
        assert not trace.get(key)
    for key in ("dropped_executions", "dropped_instructions"):
        assert int(trace.get(key, 0)) == 0
    rows = [entry for entry in trace["executions"] if entry["api_type"] == "update"]
    assert len(rows) == 1
    row = rows[0]
    assert row["function"] == "canister_update match_probe" and row["outcome"] == "reply"
    assert row["disposition"]["state"] == "committed" and not row["detail_truncated"]
    assert row["module_hash"] == audit["artifact_sha256"]
    assert row["instructions"] == probe["endpoint"]["instructions"]
    assert row["page_access_instructions"] == probe["endpoint"]["pageAccessInstructions"]
    pages = sum(int(end) - int(start) for key in ("accessed_pages", "dirty_pages")
                for start, end in row[key])
    assert int(row["page_access_instructions"]) == 80000 * pages
    ledger = collections.Counter()
    for cost in trace["runtime_costs"]:
        if cost["unit"] == "cycles":
            ledger[cost["rule_id"]] += (-1 if cost["kind"] == "refund" else 1) * int(cost["amount"])
    debit = int(receipt["beforeCycles"]) - int(receipt["afterCycles"])
    assert sum(ledger.values()) == debit == int(receipt["cycleDebit"])
    assert debit == int(probe["endpoint"]["cycleDebit"])
    assert ledger["ic.cycles.execution.v1"] == 5000000 + 2 * int(row["instructions"])

    archive = json.loads(gzip.decompress((args.artifact / "compression-bench.source-archive.json.gz").read_bytes()))
    sources = {entry["path"]: base64.b64decode(entry["contents_base64"])
               for entry in archive["files"]}
    helper_path = "compression/algo/lz4/vendor/lz4_flex/src/block/simd_match.rs"
    probe_path = "compression/bench/canister/src/lib.rs"
    helper = next(value for key, value in sources.items() if key.endswith("/" + helper_path))
    probe_source = next(value for key, value in sources.items() if key.endswith("/" + probe_path))
    assert helper == (args.selected_source / helper_path).read_bytes()
    assert probe_source == (args.selected_source / probe_path).read_bytes()
    for value in (b"for left in 0..16", b"for right in 0..16", b"for mismatch in 0..=65",
                  b"let a = std::hint::black_box(&a[left..left + 66]);",
                  b"assert_eq!(simd_match_probe::count_same_bytes(a, b), mismatch);"):
        assert value in probe_source

    dump = subprocess.check_output(["wasm-objdump", "-d", str(args.artifact / "compression-bench.wasm")], text=True)
    parts = re.split(r"(?m)^([0-9a-f]+ func\[(\d+)\] <[^\n]+>:)\n", dump)
    functions = [(parts[i], int(parts[i + 1]), parts[i + 2]) for i in range(1, len(parts), 3)]
    header, index, body = next(function for function in functions
                               if "simd_match16count_same_bytes>:" in function[0])
    probe_header, probe_index, probe_body = next(function for function in functions
                                                if "<canister_update match_probe>:" in function[0])
    opcodes = {opcode: body.count(opcode) for opcode in
               ("v128.load", "i8x16.ne", "i8x16.bitmask", "i32.ctz")}
    assert opcodes == {"v128.load": 2, "i8x16.ne": 1, "i8x16.bitmask": 1, "i32.ctz": 1}
    probe_opcodes = {opcode: probe_body.count(opcode) for opcode in opcodes}
    assert probe_opcodes == opcodes
    calls_helper = bool(re.search(r"\| call " + str(index) + r"\b", probe_body))
    assert not calls_helper  # This image inlines the source probe's vector loop.
    output = {
        "status": "PASS_INDEPENDENT_MATCH_PROBE_REVIEW",
        "auditor_sha256": sha(Path(__file__).read_bytes()),
        "public_correctness_audit": str(args.public_audit),
        "artifact_source_commit": archive["commit"],
        "artifact_sha256": audit["artifact_sha256"],
        "features": audit["features"],
        "direct_cases": probe["cases"],
        "coverage": "16 left alignments * 16 right alignments * 66 first-mismatch positions 0..65, each over 66 initialized bytes. Assertions check the exact returned index. Public block cases provide the separate codec boundary corpus.",
        "helper_source_sha256": sha(helper),
        "probe_source_sha256": sha(probe_source),
        "archived_helper_and_probe_exactly_match_current_selected_Rust": True,
        "trace": str(path), "trace_gzip_sha256": sha(compressed), "trace_raw_sha256": sha(raw),
        "complete_update_instructions": int(row["instructions"]),
        "page_access_instructions": int(row["page_access_instructions"]),
        "cycle_debit": debit, "cycle_ledger": dict(ledger),
        "wasm_objdump_version": subprocess.check_output(["wasm-objdump", "--version"], text=True).strip(),
        "compiled_helper": {"function_index": index, "header": header,
                            "disassembly_sha256": sha(body.encode()), "opcodes": opcodes},
        "compiled_probe": {"function_index": probe_index, "header": probe_header,
                           "disassembly_sha256": sha(probe_body.encode()),
                           "calls_out_of_line_production_helper": calls_helper,
                           "source_probe_SIMD_loop_inlined": True,
                           "inlined_opcodes": probe_opcodes},
        "scope": "Independent read-only check of the saved actual installed match-probe image, checked source archive, asserted endpoint loop with inlined source-helper SIMD opcodes, complete trace and balanced ledger. No build/server/rerun. This correctness image does not qualify featureless application size or performance. Original 7ef source identity stays intact; 945d documentation equivalence is a separate receipt."
    }
    with args.output.open("x") as file:
        file.write(json.dumps(output, indent=2) + "\n")
    print(json.dumps({key: output[key] for key in ("status", "artifact_source_commit", "artifact_sha256",
          "direct_cases", "complete_update_instructions", "page_access_instructions", "compiled_helper")}))


if __name__ == "__main__":
    main()
