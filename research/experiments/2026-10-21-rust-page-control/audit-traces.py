#!/usr/bin/env python3
"""Audit retained PocketIC traces; no server, build or canister operations."""
import argparse
import gzip
import hashlib
import json
from collections import defaultdict
from pathlib import Path

PIN = "2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f"


def count(ranges):
    end = -1
    total = 0
    for lo, hi in ranges:
        lo, hi = int(lo), int(hi)
        assert 0 <= lo < hi and lo >= end, ranges
        total += hi - lo
        end = hi
    return total


def audit(path):
    data = path.read_bytes()
    raw = gzip.decompress(data) if path.suffix == ".gz" else data
    t = json.loads(raw)
    assert t["format_version"] == 2 and int(t["wasm_page_size"]) == 65536
    assert t["server_binary_hash"] == PIN
    for key in ("truncated", "dropped_instructions_incomplete", "runtime_costs_truncated",
                "subnet_runtime_costs_truncated", "runtime_cost_totals_incomplete",
                "subnet_runtime_cost_totals_incomplete"):
        assert not t[key], (str(path), key)
    assert int(t["dropped_executions"]) == int(t["dropped_instructions"]) == 0
    grouped = defaultdict(list)
    last = -1
    for r in t["executions"]:
        seq = int(r["sequence_number"])
        assert seq > last
        last = seq
        assert not r["detail_truncated"]
        a = r["attempt"]
        assert a["instructions_available"] and a["memory_details_available"]
        assert not a["slice_details_truncated"]
        assert a["status"] == "completed", (str(path), seq, a)
        accesses, writes = count(r["accessed_pages"]), count(r["dirty_pages"])
        fee, instructions = int(r["page_access_instructions"]), int(r["instructions"])
        assert fee == 80000 * (accesses + writes), (str(path), seq, fee, accesses, writes)
        assert fee <= instructions
        grouped[(r["function"], r["api_type"], r["module_hash"], r["outcome"])].append({
            "instructions": instructions, "pageInstructions": fee,
            "accessedPages": accesses, "dirtyPages": writes,
            "accessedRanges": r["accessed_pages"], "dirtyRanges": r["dirty_pages"],
            "dirtyTracked": r["dirty_pages_tracked"], "disposition": r["disposition"],
        })
    result = []
    for (function, api, module, outcome), rows in grouped.items():
        n = len(rows)
        result.append({"function": function, "api": api, "moduleSha256": module,
            "outcome": outcome, "samples": n,
            **{("mean" + key[0].upper() + key[1:]): sum(r[key] for r in rows) / n
               for key in ("instructions", "pageInstructions", "accessedPages", "dirtyPages")},
            "distinctAccessPatterns": sorted({json.dumps(r["accessedRanges"]) for r in rows}),
            "distinctDirtyPatterns": sorted({json.dumps(r["dirtyRanges"]) for r in rows}),
        })
    return {"path": str(path), "sha256": hashlib.sha256(data).hexdigest(),
            "rawSha256": hashlib.sha256(raw).hexdigest(), "executions": len(t["executions"]),
            "groups": result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="+", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    paths = sorted({p for root in args.paths for p in
                    ([root] if root.is_file() else root.rglob("trace.json.gz"))
                    if p.name != "prior-trace.json.gz"})
    results = [audit(p) for p in paths]
    out = {"serverSha256": PIN, "trackedRegionBytes": 65536,
           "accessPrice": 80000, "dirtyPrice": 80000,
           "traces": results, "traceCount": len(results),
           "executionCount": sum(r["executions"] for r in results)}
    if args.output:
        args.output.write_text(json.dumps(out, indent=2) + "\n")
    print(f"Audited {len(results)} traces / {out['executionCount']} executions")


if __name__ == "__main__":
    main()
