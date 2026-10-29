#!/usr/bin/env python3
"""Read-only reduction of a saved canister profile; never starts PocketIC."""
import argparse
import collections
import gzip
import hashlib
import json
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", type=Path)
    parser.add_argument("--names", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    encoded = args.trace.read_bytes()
    raw = gzip.decompress(encoded) if args.trace.suffix == ".gz" else encoded
    trace = json.loads(raw)
    names_raw = args.names.read_bytes()
    name_doc = json.loads(names_raw)
    names = {f["function_index"]: f["name"] for f in name_doc["functions"]}
    modules = trace.get("modules", {})
    result = {
        "format": "tripwire-heavy16-derived-profile-review-v1",
        "trace": str(args.trace.resolve()),
        "trace_encoded_sha256": sha(encoded),
        "trace_raw_sha256": sha(raw),
        "names": str(args.names.resolve()),
        "names_sha256": sha(names_raw),
        "names_wasm_sha256": name_doc["wasmSha256"],
        "server_binary_hash": trace.get("server_binary_hash"),
        "trace_truncated": trace.get("truncated"),
        "dropped_executions": trace.get("dropped_executions"),
        "recorded_bytes": trace.get("recorded_bytes"),
        "scope": "Flat static/dynamic charges and non-inlined entry hits; API aggregates; first-fault page origins. No inferred allocation sizes, object lifetimes, missing stack frames, or line-level attribution.",
        "executions": [],
    }
    for execution in trace.get("executions", []):
        profile = execution.get("instruction_profile")
        if profile is None:
            continue
        if execution.get("module_hash") != name_doc["wasmSha256"]:
            raise ValueError("Function-name mapping does not match installed module hash")
        module = modules.get(execution["module_hash"], {})
        needed = {p["origin_id"] for p in profile.get("page_charges", [])}
        operators = {o["origin_id"]: o for o in module.get("operators", []) if o["origin_id"] in needed}
        totals, entries = collections.Counter(), collections.Counter()
        for block in profile.get("blocks", []):
            index = int(block["function_index"])
            totals[index] += int(block["instructions"])
            if int(block["entry_weight"]):
                entries[index] += int(block["hits"])
        for charge in profile.get("dynamic_charges", []):
            if charge["function_index"] is not None:
                totals[int(charge["function_index"])] += int(charge["instructions"])
        sums = {
            "static_instructions": sum(int(b["instructions"]) for b in profile.get("blocks", [])),
            "dynamic_instructions": sum(int(c["instructions"]) for c in profile.get("dynamic_charges", [])),
            "api_instructions": sum(sum(int(c[k]) for k in ("base_instructions", "byte_instructions", "direct_instructions")) for c in profile.get("api_calls", [])),
            "heap_page_instructions": sum(int(c["instructions"]) for c in profile.get("page_charges", []) if c["memory"] == "heap"),
        }
        flags = {k: profile.get(k) for k in ("truncated", "module_origin_map_truncated", "module_origin_map_unavailable", "stack_details_truncated", "page_details_truncated")}
        pages = []
        for charge in profile.get("page_charges", []):
            page = dict(charge)
            operator = operators.get(charge["origin_id"])
            if operator:
                page["original_operator"] = operator
                page["original_function_name"] = names.get(operator["function_index"])
            pages.append(page)
        result["executions"].append({
            "sequence_number": execution["sequence_number"],
            "function": execution["function"],
            "module_hash": execution["module_hash"],
            "instructions": execution["instructions"],
            "page_access_instructions": execution["page_access_instructions"],
            "flags": flags,
            "ledger": profile["ledger"],
            "detail_sums": sums,
            "detail_matches_ledger": {k: v == int(profile["ledger"][k]) for k, v in sums.items()},
            "api_calls": profile.get("api_calls", []),
            "top_flat_static_dynamic_functions": [{"function_index": i, "name": names.get(i), "instructions": value, "non_inlined_entries": entries[i]} for i, value in totals.most_common(40)],
            "allocator_entries": [{"function_index": i, "name": names.get(i), "non_inlined_entries": count} for i, count in sorted(entries.items()) if any(s in names.get(i, "") for s in ("AllocatorHeap", "RuntimeAllocator", "__rust_alloc", "__rust_dealloc", "page_pool"))],
            "page_charges": pages,
        })
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"output": str(args.output), "sha256": sha(args.output.read_bytes()), "profiles": len(result["executions"])}))


if __name__ == "__main__":
    main()
