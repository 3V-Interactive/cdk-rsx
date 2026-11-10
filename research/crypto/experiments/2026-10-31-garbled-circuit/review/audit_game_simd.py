#!/usr/bin/env python3
"""Independent bounded SIMD-ChaCha artifact/probe/measurement audit.
SPDX-License-Identifier: MIT. No Cargo compilation or server access.
Previous round2 verifier and receipts are immutable hashed dependencies.
"""
import argparse
import collections
import csv
import hashlib
import json
from pathlib import Path
import re
import subprocess
import audit_round2 as prior
from audit_round2 import (ROOT, REVIEW, PROFILE_IDS, PROFILE_CONTEXTS, AES32_PROFILE,
    MAX_GAME_BYTES, PINNED_PIC, sha, read, read_gzip, middle, exact_bytes,
    audit_artifact, audit_session, audit_traces, compare_capture, audit_xof,
    audit_primitive_probes, audit_profile, independent_primitive_reference, delta_rows)

FEATURES = ["batched-aes", "game-prg-simd", "prg-simd", "prg-xof4"]

def audit_run(run, result_dir, expected_features):
    directory = run / result_dir
    artifact, archive = audit_artifact(run, result_dir, expected_features)
    session = audit_session(directory)
    traces, trace_summary = audit_traces(directory, artifact["wasm_sha256"])
    assert len(traces) == 199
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
    expected = {(r["case_id"], r["batch"], r["prg_bytes"]): r for r in reference["rows"] if r.get("profile_id") in PROFILE_IDS}
    assert len(reference["rows"]) == 79 and len(expected) == 24
    results_bytes = (directory / "results.json").read_bytes()
    results, plan = json.loads(results_bytes), read(directory / "plan.json")
    assert results["status"] == "PASS"
    assert len(plan["measured"]) == len(expected) == 24 and len(plan["blocked"]) == 52
    rows = results["rows"]
    assert len(rows) == 100
    assert [json.loads(line) for line in (directory / "rows.jsonl").read_text().splitlines()] == rows
    measured = [r for r in rows if r["status"] == "MEASURED"]
    blocked = [r for r in rows if r["status"] == "BLOCKED"]
    assert len(measured) == 48 and len(blocked) == 52
    assert len(results["details"]) == 24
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
    assert len(body_rows) == 24
    assert native_items == 2 * sum(row["batch"] for row in expected.values())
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
        csv_status = "PASS: all 100 rows and all fields equal JSON, including nested exact integers"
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
            "population": {"body_rows": 24, "harness_rows": 24, "blocked_rows": 52,
                           "body_samples": 48, "harness_samples": 48, "setup_samples": 96,
                           "probe_traces": 1, "xof_traces": len(correctness["xof"]), "noop_traces": 2,
                           "game_prg_traces": len(correctness["game"]), "aes32_traces": 1,
                           "native_checksum_items_compared": native_items, "wasm_probe_pairs": 1024},
            "traces": trace_summary, "sample_differences": differences,
            "xof_bytewise": xof,
            "game_prg_bytewise": game, "aes32_bytewise": aes32,
            "json_sha256": sha(results_bytes), "csv": csv_status,
            "costs": [{"benchmark": k[0], "batch": k[1], "prg_bytes": k[2], **v} for k, v in body_rows.items()]}


def audit_terminal(run, primary):
    directory = run / "terminal-checks"
    artifact, _ = audit_artifact(run, "terminal-checks", FEATURES)
    assert artifact["wasm_sha256"] == primary["artifact"]["wasm_sha256"]
    session = audit_session(directory)
    traces, summary = audit_traces(directory, artifact["wasm_sha256"])
    assert len(traces) == 5
    reference_bytes = (run / "terminal-reference.json").read_bytes()
    receipt = read(run / "terminal-reference-receipt.json")
    original_bytes = (run / "native-reference.json").read_bytes()
    original = json.loads(original_bytes)
    reference = json.loads(reference_bytes)
    extra_path = REVIEW / "game-simd-terminal-oracle.json"
    extra_bytes = extra_path.read_bytes()
    assert sha(extra_bytes) == "98d35f07668f8825746cb66affafede5f08c3352aa7c541232c0a0a9a5182d0b"
    extra = json.loads(extra_bytes)
    assert receipt["reference_sha256"] == sha(reference_bytes)
    derived = receipt["derived_from"]
    assert derived["reference_sha256"] == sha(original_bytes)
    assert derived["extra_fixture_sha256"] == sha(extra_bytes)
    assert derived["extra_cases"] == 6 and derived["extra_bytes"] == 1539
    for key, value in original.items():
        if key != "game_prg_probe":
            assert reference[key] == value
    assert reference["game_prg_probe"]["cases"][:44] == original["game_prg_probe"]["cases"]
    assert reference["game_prg_probe"]["expected"][:44] == original["game_prg_probe"]["expected"]
    assert reference["game_prg_probe"]["cases"][44:] == extra["cases"]
    assert reference["game_prg_probe"]["expected"][44:] == extra["expected"]
    correctness = read(directory / "correctness.json")
    assert correctness["native_reference_sha256"] == sha(reference_bytes)
    compare_capture(correctness["probe"], traces, "probe_equality")
    assert correctness["probe"]["reply"]["answers"] == original["probe"]["answers"]
    assert correctness["probe"]["reply"]["label_checksums"] == original["probe"]["label_checksums"]
    assert correctness["probe"]["reply"]["structural_counts"] is None
    xof = audit_xof(correctness, reference, traces)
    assert xof == primary["xof_bytewise"]
    assert correctness["game_prg_bytewise_cases"] == 50
    indices, digest, extra_digest, output_count = [], hashlib.sha256(), hashlib.sha256(), 0
    for cohort in correctness["game"]:
        compare_capture(cohort["capture"], traces, "probe_game_prg")
        records = cohort["capture"]["reply"]["records"]
        assert len(records) == len(cohort["case_indices"]) <= 64
        for index, actual in zip(cohort["case_indices"], records):
            expected = reference["game_prg_probe"]["expected"][index]
            assert actual["accepted"] == expected["accepted"]
            assert str(actual["end_position"]) == expected["end_position"]
            assert actual["canaries_ok"] is True
            data = exact_bytes(actual["output"])
            assert data == bytes(expected["output"])
            digest.update(index.to_bytes(4, "little")); digest.update(data)
            if index >= 44:
                assert actual["accepted"] is True and int(actual["end_position"]) == MAX_GAME_BYTES
                extra_digest.update((index - 44).to_bytes(4, "little")); extra_digest.update(data)
            indices.append(index); output_count += len(data)
    assert indices == list(range(50)) and output_count == 19989
    compare_capture(correctness["aes32"], traces, "probe_aes32")
    assert [exact_bytes(x) for x in correctness["aes32"]["reply"]["outputs"]] == [bytes(x) for x in reference["aes32_probe"]["expected"]]
    covered = {correctness["probe"]["endpoint"]["tracePath"], correctness["aes32"]["endpoint"]["tracePath"]}
    covered.update(x["capture"]["endpoint"]["tracePath"] for x in correctness["xof"] + correctness["game"])
    assert covered == set(traces)
    results = read(directory / "results.json")
    assert results["status"] == "PASS" and results["instrumented"] is False and results["rows"] == []
    return {"status": "PASS", "run": str(directory), "session": session, "traces": summary,
            "same_canonical_wasm": True, "reference_sha256": sha(reference_bytes),
            "original_native_reference_sha256": sha(original_bytes), "extra_oracle_sha256": sha(extra_bytes),
            "extra_oracle_preserved": str(extra_path), "game_cases": 50, "game_exact_bytes": output_count,
            "indexed_game_output_sha256": digest.hexdigest(), "terminal_four_block_cases": 6,
            "terminal_exact_bytes": 1539, "indexed_terminal_output_sha256": extra_digest.hexdigest(),
            "geometry": "Per profile MAX−257/len257 consumes one cached byte then counters u32::MAX−3..MAX; MAX−256/len256 calls the aligned final four-block group. All chunk0; full bytes/canaries/end checked.",
            "scope": "Separate correctness-only session with a transparently derived reference; no primary timing rows."}


def audit_disassembly(run):
    artifact = run / "artifact"
    origin_path = artifact / "gc-bench-game-simd.origin.json"
    origin = read(origin_path)
    installed_path = artifact / "gc-bench-game-simd.wasm"
    raw_path = artifact / "gc-bench-game-simd.raw.wasm"
    installed, raw = installed_path.read_bytes(), raw_path.read_bytes()
    assert sha(installed) == origin["installed_sha256"] and sha(raw) == origin["raw_sha256"]
    rust = [row for row in origin["functions"] if row["kind"] == "rust"]
    for row in rust:
        body = raw[int(row["raw_body_start"]):int(row["raw_body_end"])]
        assert body == installed[int(row["installed_body_start"]):int(row["installed_body_end"])], row["function_index"]
        assert sha(body) == row["body_sha256"]
    command = ["wasm2wat", "--enable-memory64", "--generate-names", str(installed_path)]
    wat = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True).stdout
    lines = wat.decode().splitlines()
    imports = sum(line.startswith("  (import ") and "(func " in line for line in lines)
    starts = [i for i, line in enumerate(lines) if line.startswith("  (func ")]
    found = [(ordinal, begin, end) for ordinal, (begin, end) in enumerate(zip(starts, starts[1:] + [len(lines)]))
             if "crypto_prg" in lines[begin] and "Stream4fill" in lines[begin]]
    assert len(found) == 1
    ordinal, begin, end = found[0]
    index = imports + ordinal
    code = lines[begin:end]
    opcodes = collections.Counter(line.strip().split(" ")[0] for line in code
                                  if line.strip().startswith(("v128.", "i32x4.", "i8x16.")))
    for instruction in ["i32x4.add", "v128.xor", "i8x16.shuffle", "i32x4.shl", "i32x4.shr_u", "v128.load32_splat", "v128.store"]:
        assert opcodes[instruction] > 0
    body = next(row for row in rust if row["function_index"] == index)
    low = int(body["raw_code_relative_start"])
    high = int(body["raw_body_end"]) - int(origin["raw_code_section_offset"])
    dwarf_command = ["llvm-dwarfdump", "--regex", "--name=row_block|four_blocks", str(raw_path)]
    dwarf = subprocess.run(dwarf_command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True).stdout.decode()
    witnesses = []
    for block in dwarf.split("\n\n"):
        if "DW_TAG_inlined_subroutine" not in block:
            continue
        kind = "row_block" if "9row_block" in block else "four_blocks" if "11four_blocks" in block else None
        if kind is None:
            continue
        intervals = [(int(a, 16), int(b, 16)) for a, b in re.findall(r"\[(0x[0-9a-f]+), (0x[0-9a-f]+)\)", block)]
        if not intervals:
            a = re.search(r"DW_AT_low_pc\s+\((0x[0-9a-f]+)\)", block)
            b = re.search(r"DW_AT_high_pc\s+\((0x[0-9a-f]+)\)", block)
            if a and b:
                intervals = [(int(a[1], 16), int(b[1], 16))]
        if not intervals or not all(low <= a < b <= high for a, b in intervals):
            continue
        rounds = next((name for name in ["R8", "R12", "R20"] if name in block), None)
        assert rounds is not None
        witnesses.append({"inlined_source_function": kind, "round_marker": rounds,
                          "raw_code_relative_intervals": intervals, "dwarf_die": block.strip()})
    for kind in ["row_block", "four_blocks"]:
        assert {x["round_marker"] for x in witnesses if x["inlined_source_function"] == kind} == {"R8", "R12", "R20"}
    version = subprocess.run(["wasm2wat", "--version"], stdout=subprocess.PIPE, check=True).stdout.decode().strip()
    return {"status": "PASS", "installed_sha256": sha(installed), "raw_sha256": sha(raw),
            "origin_sha256": sha(origin_path.read_bytes()), "rust_function_bodies_matched_raw_to_installed": len(rust),
            "wasm2wat_version": version, "disassembly_command": command, "installed_wat_sha256": sha(wat),
            "installed_function_index": index, "installed_function_header": lines[begin].strip(),
            "installed_function_body_sha256": body["body_sha256"], "wat_function_lines": [begin + 1, end],
            "static_simd_opcode_counts_in_stream_fill": dict(sorted(opcodes.items())),
            "dwarf_command": dwarf_command, "dwarf_output_sha256": sha(dwarf.encode()), "source_inline_witnesses": witnesses,
            "scope": "Actual canonical installed bytes contain SIMD in Stream::fill. DWARF maps all three row/four generic sources into its identical raw/debug body. Counts are static opcode occurrences, not dynamic instruction profiles."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", type=Path, default=ROOT / "playground/gc-20261031/game-simd-001")
    parser.add_argument("--output", type=Path, default=REVIEW / "audit_game_simd.json")
    args = parser.parse_args()
    support = REVIEW / "audit_round2.py"
    old_receipt_path = REVIEW / "audit_round2.json"
    old_receipt = read(old_receipt_path)
    assert sha(old_receipt_path.read_bytes()) == "d3c726f6025245f1dfa367e5aff6da5a84816ccc9a15f0a500bf53858e385f35"
    assert sha(support.read_bytes()) == old_receipt["audit_script_sha256"]
    reference = read(args.base / "native-reference.json")
    independent = independent_primitive_reference(reference)
    run = audit_run(args.base, "results", FEATURES)
    terminal = audit_terminal(args.base, run)
    disassembly = audit_disassembly(args.base)
    assert disassembly["installed_sha256"] == run["artifact"]["wasm_sha256"]
    math_path = REVIEW / "game-simd-math-verification.json"
    math_proof = read(math_path)
    module_digest = run["artifact"]["archive_gc_source_hashes"]["crypto/algo/prg/src/wasm_simd.rs"]
    assert module_digest == math_proof["source_sha256"] == "32220d87d6091f069f0ccfa0bc59f0afc2dc5d503a1464fe9af5641e0d948699"
    assert math_proof["individual_block_comparisons"] == 1824 and math_proof["upstream_frozen_kats"] == 88
    baseline = next(x for x in old_receipt["runs"] if x["run"].endswith("/optimized-results"))
    keys = {(x["benchmark"], x["batch"], x["prg_bytes"]) for x in run["costs"]}
    old_costs = [x for x in baseline["costs"] if (x["benchmark"], x["batch"], x["prg_bytes"]) in keys]
    comparisons = delta_rows(old_costs, run["costs"])
    assert len(comparisons) == 24
    old_reference = read(ROOT / "playground/gc-20261031/round2-001/native-reference.json")
    assert reference == old_reference
    assert run["xof_bytewise"] == baseline["xof_bytewise"]
    assert run["game_prg_bytewise"] == baseline["game_prg_bytewise"]
    assert run["aes32_bytewise"] == baseline["aes32_bytewise"]
    for source in read(REVIEW / "source-identities.json")["ic_source_review"]["files"]:
        for execution in [run, terminal]:
            assert execution["traces"]["charge_rule_source_hashes"][source["path"]] == source["sha256"]
    result = {"schema": "gc-independent-game-prg-simd-audit-v1", "status": "PASS", "date": "2026-10-31",
              "audit_script_sha256": sha(Path(__file__).read_bytes()),
              "immutable_support_script_sha256": sha(support.read_bytes()), "previous_audit_sha256": sha(old_receipt_path.read_bytes()),
              "run": run, "terminal": terminal, "disassembly": disassembly,
              "static_source_review": {
                  "status": "PASS: no blocking finding", "module_sha256": module_digest,
                  "math_receipt_sha256": sha(math_path.read_bytes()), "math_verification": math_proof,
                  "verifier_review": "The scratch source-mask/lane emulator was rerun in memory without rewriting its receipt; all1824 differential blocks and88BotanKATs reproduced. Its parsed masks/schedule also match the manual source review.",
                  "unsafe_bounds": "Only fixed16-byte loads/stores on rows0..3 and volatile writes into live initialized v128 slots. Last row ends exactly at64 bytes; Wasm intrinsic loads/stores permit unaligned pointers. No untrusted index reaches these helpers.",
                  "counter_proof": "Public Stream preflight caps the entire fill at2^38 bytes before mutation. After cached head bytes, any requested4-block group therefore starts <=u32::MAX−3. Counter increment wraps only after the last permitted group/block, and private position rejects all subsequent nonempty output.",
                  "lane_proof": "Row B/C/D rotate by1/2/3 words to execute standard diagonal quarters, then inverse3/2/1. Four-block lanes carry independent counters; fixed32/64-bit transposes restore four consecutive little-endian blocks.",
                  "cleanup": "Private64-byte core state zeroizes on Drop. Owned4/16-v128 scratch arrays use volatile zero stores plus compiler fence. Upstream wrapper cache retains explicit zeroize feature. Quarter/transpose temporary register/spill copies and caller output remain outside the guarantee.",
                  "constant_time_scope": "Round loops, lane/index permutations, branches and memory addresses depend only on public profile/counter/output geometry, not key or keystream values."},
              "independent_primitive_reference": independent, "comparisons_to_round2_scalar_chacha": comparisons,
              "contract": {"all_24_populations_matched": True, "native_reference_byte_identical_to_round2": True,
                           "existing_44_game_probe_outputs_unchanged": True, "terminal_four_block_cases_all_profiles": True,
                           "same_8_12_20_profile_ids_and_contexts": True, "no_frozen_gc_suite_claim": True},
              "limits": ["Function-stage costs only; no OT or full protocol measurement.",
                         "SIMD source arrays wipe; compiler/register/spill temporary copies and caller outputs are outside the guarantee.",
                         "Static compiled SIMD/source attribution is not dynamic instruction profiling.",
                         "Two samples qualify saved IC counter results only; wall/peak-live-heap/network claims remain unmeasured.",
                         "Feature selects SIMD only on Wasm; native targets retain RustCrypto, so native-only tests cannot qualify this backend."]}
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"status": "PASS", "output": str(args.output), "sha256": sha(args.output.read_bytes()),
                      "primary_traces": run["traces"]["trace_count"], "terminal_traces": terminal["traces"]["trace_count"],
                      "canonical_wasm": run["artifact"]["wasm_sha256"], "inline_source_witnesses": len(disassembly["source_inline_witnesses"])}))


if __name__ == "__main__":
    main()
