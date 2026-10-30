#!/usr/bin/env python3
"""Audit exact saved bounded profiles without touching a PocketIC instance."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("on", type=Path)
parser.add_argument("--off", type=Path)
parser.add_argument("--output", required=True, type=Path)
args = parser.parse_args()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(directory):
    run = json.loads((directory / "run.json").read_text())
    compressed = (directory / "trace.json.gz").read_bytes()
    raw = gzip.decompress(compressed)
    assert sha(compressed) == run["trace"]["gzipSha256"]
    assert sha(raw) == run["trace"]["rawSha256"]
    trace = json.loads(raw)
    assert trace["server_binary_hash"] == run["serverSha256"]
    assert len(trace["executions"]) == run["trace"]["executions"]
    assert not int(trace["dropped_executions"])
    assert not int(trace["dropped_instructions"])
    assert not trace["dropped_instructions_incomplete"]
    entries = []
    for entry in trace["executions"]:
        assert entry["module_hash_kind"] == "installed_uncompressed_sha256"
        assert entry["module_hash"] == run["wasmSha256"]
        profile = entry.get("instruction_profile")
        selected = {key: entry[key] for key in ["sequence_number", "api_type", "function",
                    "instructions", "page_access_instructions", "outcome", "detail_truncated",
                    "attempt", "disposition", "accessed_pages", "dirty_pages"]}
        if profile:
            ledger = profile["ledger"]
            assert ledger["reconciled"]
            assert int(ledger["reported_instructions"]) == int(entry["instructions"])
            assert int(ledger["unexplained_instructions"]) == 0
            selected["ledger"] = ledger
            selected["profile_flags"] = {key: profile[key] for key in ["truncated",
                "stack_details_truncated", "page_details_truncated", "module_origin_map_truncated",
                "module_origin_map_unavailable"]}
            selected["limitations"] = profile["limitations"]
            selected["retained_detail_counts"] = {
                key: len(profile[key]) for key in ["blocks", "dynamic_charges", "api_calls"]}
            selected["retained_static_detail_matches_ledger"] = (
                sum(int(block["instructions"]) for block in profile["blocks"])
                == int(ledger["static_instructions"]))
        entries.append(selected)
    modules = {}
    for module_hash, module in trace["modules"].items():
        assert bytes(module["module_sha256"]).hex() == module_hash == run["wasmSha256"]
        modules[module_hash] = {
            key: (len(value) if isinstance(value, (list, dict)) else value)
            for key, value in module.items()}
    return run, trace, {"directory": str(directory), "wasm_sha256": run["wasmSha256"],
        "server_sha256": run["serverSha256"], "raw_trace_sha256": sha(raw),
        "gzip_trace_sha256": sha(compressed), "raw_bytes": len(raw),
        "gzip_bytes": len(compressed), "recorded_bytes": trace["recorded_bytes"],
        "trace_truncated": trace["truncated"], "modules": modules, "entries": entries}


on_run, on_trace, on = load(args.on)
output = {"scope": "Bounded Heavy16 prefix diagnostic only; no complete-workload performance qualification.",
          "on": on}
if args.off:
    off_run, off_trace, off = load(args.off)
    assert on_run["wasmSha256"] == off_run["wasmSha256"]
    assert on_run["serverSha256"] == off_run["serverSha256"]
    assert on_run["settings"] == off_run["settings"]
    state_matches = {}
    for name in ["before.json", "after.json", "admission.json"]:
        state_matches[name] = (json.loads((args.on / name).read_text())
                               == json.loads((args.off / name).read_text()))
    matches = []
    for a, b in zip(on_trace["executions"], off_trace["executions"]):
        fields = ["api_type", "function", "instructions", "page_access_instructions", "outcome"]
        values = {key: a[key] == b[key] for key in fields}
        page_sets_available = not a["detail_truncated"] and not b["detail_truncated"]
        values["page_sets_available_both"] = page_sets_available
        values["page_sets_equal"] = (all(a[key] == b[key] for key in ["accessed_pages", "dirty_pages"])
                                     if page_sets_available else None)
        omitted = {"attempt_id", "slices", "slice_details_truncated"}
        values["attempt_metadata_equal_excluding_identity_and_slice_details"] = (
            {key: value for key, value in a["attempt"].items() if key not in omitted}
            == {key: value for key, value in b["attempt"].items() if key not in omitted})
        slices_available = not a["attempt"]["slice_details_truncated"] and not b["attempt"]["slice_details_truncated"]
        values["slice_details_available_both"] = slices_available
        values["slices_equal"] = (a["attempt"]["slices"] == b["attempt"]["slices"]
                                  if slices_available else None)
        values["disposition_equal"] = a["disposition"] == b["disposition"]
        matches.append({"function": a["function"], "matches": values})
    output.update(off=off, state_matches=state_matches, entry_matches=matches,
                  recorded_entry_counts={"on": len(on_trace["executions"]),
                                         "off": len(off_trace["executions"])},
                  unmatched_recorded_entries={
                      "on": len(on_trace["executions"]) - len(matches),
                      "off": len(off_trace["executions"]) - len(matches)},
                  pairing_scope="Recorded common prefix only; truncated capture cannot prove full execution coverage.")
output["status"] = ("ACCOUNTING_ONLY_TRUNCATED" if on["trace_truncated"]
                    else "DETAIL_AVAILABLE_REVIEW_FLAGS")
args.output.write_text(json.dumps(output, indent=2) + "\n")
print(json.dumps({key: value for key, value in output.items() if key not in ["on", "off"]}))
