#!/usr/bin/env python3
"""Source-only repr(C) arithmetic; does not compile or measure a candidate."""
import argparse
import csv
import hashlib
import json
import pathlib
import subprocess


def rounded(value, alignment):
    return (value + alignment - 1) // alignment * alignment


def record(fields):
    offset, alignment = 0, 1
    offsets = {}
    for name, (size, align, _) in fields:
        alignment = max(alignment, align)
        offset = rounded(offset, align)
        offsets[name] = offset
        offset += size
    return rounded(offset, alignment), alignment, offsets


def scalar(size, align):
    return size, align, {}


U8, U32, U64 = scalar(1, 1), scalar(4, 4), scalar(8, 8)
HANDLE, PRINCIPAL = scalar(32, 8), scalar(30, 1)


def option(payload):
    return record([("tag", U8), ("value", payload)])


def enum(*payloads):
    align = max(x[1] for x in payloads)
    union = scalar(rounded(max(x[0] for x in payloads), align), align)
    return record([("tag", U32), ("payload", union)])


def heads(data, error):
    key = record([("namespace", U64), ("execution", U64), ("node", U32),
                  ("visit", U64), ("version", U32)])
    wake = scalar(16, 8)
    parent = scalar(8, 4)
    address = record([("canister", PRINCIPAL), ("id", U64)])
    failure = enum(error)
    outcome = enum(data, failure)
    task = record([
        ("key", key), ("input", data), ("safety", U32),
        ("safe_until", option(U64)), ("retries", scalar(64, 4)),
        ("attempt", U32), ("uncertain", U8), ("reply", option(outcome)),
        ("request", option(HANDLE)), ("handler", U8),
        ("external", option(address)), ("next", option(U32)),
        ("resolved_through", U32),
    ])
    node = record([
        ("id", U32), ("parent", option(parent)), ("step", U32),
        ("data", data), ("visit", U64), ("visit_finished", U8),
        ("phase", enum(U32)), ("task", option(task)),
        ("wake", option(wake)), ("queued", U8),
        ("continuation", option(U32)), ("producer", option(PRINCIPAL)),
        ("children", option(HANDLE)), ("results", option(HANDLE)),
        ("remaining", U32),
    ])
    execution = record([
        ("id", U64), ("version", U32), ("signature", option(scalar(32, 1))),
        ("input", data), ("created_at", U64), ("nodes", HANDLE),
        ("status", outcome), ("finished_at", option(U64)),
        ("expiry", option(wake)), ("next_node", U32),
        ("history", option(HANDLE)), ("trace_sequence", U64),
        ("trace_generation", U64),
    ])
    return {"task": task, "node": node, "execution": execution, "outcome": outcome}


def describe(layouts, include_offsets=False):
    output = {}
    for name, (size, align, offsets) in layouts.items():
        output[name] = {"bytes": size, "alignment": align,
                        "if_private_stride": max(64, rounded(size, 8)),
                        "if_private_capacity": 3968 // max(64, rounded(size, 8))}
        if include_offsets:
            output[name]["offsets"] = offsets
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", type=pathlib.Path, required=True)
    args = parser.parse_args()
    root = args.source_root.resolve()
    baseline = heads(scalar(384, 8), scalar(64, 8))
    measured = root / "rrt/research/qualification/takt-embedded-payloads/head-layout.csv"
    for row in csv.DictReader(measured.open()):
        for name in baseline:
            assert baseline[name][0] == int(row[name + "_slot"]), (row, name)
    cases = {"scalar_u64": 8, "medium304": 304, "fallback1024": 1024,
             "four_simple264": 264, "four_parallel_relay304": 304,
             "four_fanout320": 320}
    output = {"kind": "source-derived layout arithmetic, not a compiled candidate or cost measurement",
              "source_commit": subprocess.check_output(
                  ["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip(),
              "assumptions": ["repr(C) explicit Native record/enum/Option slots",
                              "Error::Slot is 4 bytes; all selected data thresholds remain 384/64",
                              "hypothetical raw selected byte buffer has alignment 1",
                              "slab4096 - block_header64 - slab_meta64 = 3968 usable bytes",
                              "class stride is max(64, align_up(size, 8)); pools are resource-private"],
              "baseline": describe(baseline, include_offsets=True), "cases": {}}
    for name, size in cases.items():
        selected = size if size <= 384 else 32
        raw = heads(scalar(selected, 1), scalar(4, 1))
        aligned = heads(scalar(rounded(selected, 8), 8), scalar(8, 8))
        output["cases"][name] = {"data_slot": size, "selected_data_bytes": selected,
                                "raw_align1": describe(raw),
                                "alternative_align8": describe(aligned)}
    pins = ["ver1/crates/cdk-rsx-store/src/retained/inline.rs",
            "ver1/crates/cdk-rsx-store/src/retained/value.rs",
            "ver1/crates/cdk-rsx-store/src/retained.rs",
            "ver1/crates/cdk-rsx-store/src/retained/cell.rs",
            "ver1/crates/cdk-rsx-store/src/storage/pool.rs",
            "ver1/crates/cdk-rsx-store-derive/src/native.rs",
            "ver1/crates/cdk-rsx-collections/src/retained/native_map.rs",
            "ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs",
            "rrt/crates/cdk-rsx-takt/src/memory/v1.rs",
            "rrt/crates/cdk-rsx-takt/src/engine.rs",
            "rrt/research/qualification/takt-embedded-payloads/head-layout.csv",
            "rrt/research/compact-value-feasibility-2026-10-19.md",
            "rrt/research/experiments/tiny-vectors/evidence/transition-shapes.json"]
    pins += [f"rrt/bench/fourcans/src/workflows/{name}/memory/v1.rs"
             for name in ["local", "sequence", "parallel", "scheduled", "child", "relay", "fanout"]]
    output["source_sha256"] = {p: hashlib.sha256((root / p).read_bytes()).hexdigest() for p in pins}
    print(json.dumps(output, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
