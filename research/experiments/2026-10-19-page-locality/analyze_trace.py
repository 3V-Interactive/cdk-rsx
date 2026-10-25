#!/usr/bin/env python3
"""Summarize native PocketIC heap traces without instrumenting a canister.

Each input is one canister's MemoryAccessTrace JSON. Counts are summed separately
per execution: touching the same page in two callbacks incurs two accesses.
Regions describe addresses, not attribution to Rust functions or object owners.
"""
import argparse
from collections import Counter, defaultdict
import gzip
import json
from pathlib import Path
import statistics

PAGE = 65536
PAGE_CHARGE = 80000


def count(ranges, lo=0, hi=2**64):
    return sum(max(0, min(end, hi) - max(start, lo)) for start, end in ranges)


def validate_ranges(ranges):
    previous = -1
    for start, end in ranges:
        if not 0 <= start < end or start < previous:
            raise ValueError("page ranges must be sorted, disjoint and nonempty")
        previous = end


def stats(rows, regions):
    instructions = sum(row["instructions"] for row in rows)
    charge = sum(row["page_access_instructions"] for row in rows)
    result = {
        "executions": len(rows),
        "instructions": instructions,
        "heap_page_instructions": charge,
        "heap_page_percent": 100 * charge / instructions if instructions else 0,
        "accessed_page_events": sum(count(r["accessed_pages"]) for r in rows),
        "dirty_page_events": sum(count(r["dirty_pages"]) for r in rows),
        "mean_instructions": instructions / len(rows) if rows else 0,
        "median_instructions": statistics.median(r["instructions"] for r in rows) if rows else 0,
        "regions": {},
    }
    for name, lo, hi in regions:
        accessed = sum(count(r["accessed_pages"], lo, hi) for r in rows)
        dirty = sum(count(r["dirty_pages"], lo, hi) for r in rows)
        result["regions"][name] = {
            "accessed_page_events": accessed,
            "dirty_page_events": dirty,
            "heap_page_instructions": PAGE_CHARGE * (accessed + dirty),
        }
    return result


def summarize(traces, regions=(), top=20):
    groups = defaultdict(list)
    accepted, discarded, failures = [], [], []
    per_canister = {}
    accessed_heat, dirty_heat = Counter(), Counter()
    for name, trace in traces:
        if trace["wasm_page_size"] != PAGE:
            raise ValueError("expected 64 KiB Wasm page ranges")
        sequences = set()
        local = []
        for row in trace["executions"]:
            seq = row["sequence_number"]
            if seq in sequences:
                raise ValueError(f"duplicate sequence in {name}: {seq}")
            sequences.add(seq)
            a, d = row["accessed_pages"], row["dirty_pages"]
            validate_ranges(a)
            validate_ranges(d)
            if any(count(a, lo, hi) != hi - lo for lo, hi in d):
                raise ValueError("dirty page absent from accessed ranges")
            expected = PAGE_CHARGE * (count(a) + count(d))
            if row["page_access_instructions"] != expected:
                raise ValueError("trace uses a different heap charging rule")
            api = row["api_type"]
            if "query" in api or api.startswith("composite ") or api == "inspect message":
                discarded.append(row)
                continue
            if row["outcome"] == "error":
                failures.append(row)
                continue
            local.append(row)
            accepted.append(row)
            groups[(row["api_type"], row["function"])].append(row)
            for ranges, heat in [(a, accessed_heat), (d, dirty_heat)]:
                for lo, hi in ranges:
                    heat.update(range(lo, hi))
        per_canister[name] = stats(local, regions)
    return {
        "scope": "Successful replicated executions in supplied trace windows; heap only. All query/inspect outcomes (including composite callbacks) are separate, followed by failed replicated executions. Callback table IDs are not Rust function attribution.",
        "page_bytes": PAGE,
        "instructions_per_access_or_dirty_page": PAGE_CHARGE,
        "regions": [{"name": n, "start_page": lo, "end_page_exclusive": hi} for n, lo, hi in regions],
        "successful_replicated": stats(accepted, regions),
        "query_or_inspect": stats(discarded, regions),
        "failed_replicated": stats(failures, regions),
        "per_canister": per_canister,
        "per_function": [
            {"api_type": api, "function": function, **stats(rows, regions)}
            for (api, function), rows in sorted(groups.items(), key=lambda item: -sum(r["instructions"] for r in item[1]))
        ],
        "hot_absolute_pages_across_canisters": [
            {"page": page, "accessed_executions": accessed_heat[page], "dirty_executions": dirty_heat[page]}
            for page, _ in (accessed_heat + dirty_heat).most_common(top)
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("traces", nargs="+", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--static-end", type=int, help="verified artifact static/runtime boundary, bytes")
    parser.add_argument("--retained-base", type=int, help="verified artifact runtime/retained boundary, bytes")
    args = parser.parse_args()
    regions = []
    if args.static_end is not None or args.retained_base is not None:
        if not (args.static_end is not None and args.retained_base is not None
                and 0 < args.static_end < args.retained_base
                and args.static_end % PAGE == args.retained_base % PAGE == 0):
            parser.error("supply both ordered, page-aligned artifact boundaries")
        regions = [("stack_and_statics", 0, args.static_end // PAGE),
                   ("runtime_and_bootstrap", args.static_end // PAGE, args.retained_base // PAGE),
                   ("retained", args.retained_base // PAGE, 2**64)]
    traces = []
    for path in args.traces:
        with (gzip.open(path, "rt") if path.suffix == ".gz" else path.open()) as source:
            traces.append((str(path), json.load(source)))
    result = summarize(traces, regions)
    text = json.dumps(result, indent=2) + "\n"
    if args.output:
        args.output.write_text(text)
    else:
        print(text, end="")


if __name__ == "__main__":
    main()
