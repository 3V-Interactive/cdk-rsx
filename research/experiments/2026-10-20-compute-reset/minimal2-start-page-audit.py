#!/usr/bin/env python3
"""Read archived Heavy16 start entries and exact raw-Wasm static addresses.

This is a focused analysis, not another IC runner or whole-workload qualifier.
Whole-run qualification is scheduler-audit.mjs and the existing per-run receipts.
Requires wasm-objdump; writes only its sibling JSON report.
"""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import gzip
import json
import re
import subprocess

ROOT = Path(__file__).resolve().parents[3]
BUILDS = ROOT / "rrt/tmp/perf-round12/minimal-upgrades"
RUNS = ROOT / "research/experiments/2026-10-19-page-locality/runs"
PAGE = 65536
ARTIFACTS = {
    "foundation": ("fourcans-build1", "84f8084ca98c27a56ed4b295f68ffd8309546f9ec74ddc2be67a2ff4d838f208", 4096),
    "combined": ("fourcans-combined1", "b46bf9ea92991a16d96466ccb505617a6912e2ddbb970b0ab54a34b47adb4fd3", 4096),
    "shared-allocation": ("shared-allocation-build1", "b2867851b9a3aa3b993c48d9ed5bf357a583b4a6f5836e7fedc97eab54212697", 4096),
    "payload-combined": ("payload-combined-build1", "700732e89675510bc6f987f0dbf364914a126771c18ceb225a4ed2461f4ca0b2", 4096),
    "runtime-heap": ("runtime-heap-build1", "d0ab0b00e75289e19ef2db0b0ae89ecc59a0f3280aa532665f9f289b4930667d", 1304),
    "frame-combined": ("frame-combined-build1", "1c6cb9d184a218336a217eb33dc6813b8294fd5902a85c8523471a188c1c20c7", 1304),
    "directory-cache": ("directory-cache-build1", "cebf7d1d4ccdc9a9b00d732be5fd9e41d88d5707ccdf7ab1ef873b98efde518c", 4096),
}


def digest(data):
    return sha256(data).hexdigest()


def static_addresses(label):
    directory, expected, size = ARTIFACTS[label]
    path = BUILDS / directory
    manifest_bytes = (path / "manifest.json").read_bytes()
    manifest = json.loads(manifest_bytes)
    for name in ("reactor_cell.raw.wasm", "reactor_cell.wasm"):
        row, = [r for r in manifest["outputs"] if Path(r["path"]).name == name]
        assert digest((path / name).read_bytes()) == row["sha256"]
    assert digest((path / "reactor_cell.wasm").read_bytes()) == expected
    text = subprocess.check_output(["wasm-objdump", "-d", str(path / "reactor_cell.raw.wasm")], text=True)
    functions = re.split(r"(?m)^(?=[0-9a-f]+ func\[)", text)
    allocator, = [f for f in functions if "RuntimeAllocator" in f.splitlines()[0] and "GlobalAlloc5alloc>:" in f.splitlines()[0]]
    start, = [f for f in functions if "<canister_update start>:" in f.splitlines()[0]]
    codec, = map(int, re.findall(r"i32.load8_u 0 (\d+)", allocator))
    methods = int(re.findall(r"i64.load 3 (\d{7,})", start)[0])
    # Heap is 1296 bytes on the actual target. New repr(C) offset assertions
    # establish this flag offset; old 4096-aligned artifacts agree with it.
    base = codec - 1296
    if size == 4096:
        assert base % 4096 == 0
    else:
        assert base % 8 == 0
    return {
        "build": str(path.relative_to(ROOT)), "source_commit": manifest["commit"],
        "manifest_sha256": digest(manifest_bytes), "wasm_sha256": expected,
        "raw_sha256": digest((path / "reactor_cell.raw.wasm").read_bytes()),
        "runtime_heap": {"base": base, "bytes": size, "codec": codec,
                         "first_page": base // PAGE, "last_page": (base + size - 1) // PAGE},
        "sdk_methods_borrow_word": {"address": methods, "page": methods // PAGE},
    }


def start_pages(label, run_name):
    run = RUNS / run_name
    launch = json.loads((run / "launch.json").read_bytes())
    assert launch["wasm_sha256"] == ARTIFACTS[label][1]
    path = run / "memory-trace/1000load-1024batch/completed"
    index_bytes = (path / "index.json").read_bytes()
    index = json.loads(index_bytes)
    assert len(index["files"]) == 16
    access, dirty, histogram, per_canister = Counter(), Counter(), Counter(), []
    instructions = fees = calls = 0
    for file in index["files"]:
        compressed = (path / Path(file["path"]).name).read_bytes()
        raw = gzip.decompress(compressed)
        assert digest(compressed) == file["gzipSha256"]
        assert digest(raw) == file["rawSha256"] and len(raw) == file["rawBytes"]
        trace = json.loads(raw)
        assert trace["wasm_page_size"] == PAGE
        ca, cd, count = Counter(), Counter(), 0
        for row in trace["executions"]:
            if row["function"] != "canister_update start":
                continue
            assert row["api_type"] == "update" and row["outcome"] == "reply" and row["dirty_pages_tracked"]
            ranges = (row["accessed_pages"], row["dirty_pages"])
            pages = []
            for spans in ranges:
                assert all(0 <= a < b <= row["wasm_memory_size"] for a, b in spans)
                assert all(spans[i - 1][1] < spans[i][0] for i in range(1, len(spans)))
                pages.append({p for a, b in spans for p in range(a, b)})
            a, d = pages
            assert d <= a
            assert row["page_access_instructions"] == 80000 * (len(a) + len(d)) <= row["instructions"]
            instructions += row["instructions"]
            fees += row["page_access_instructions"]
            calls += 1
            count += 1
            histogram[len(a), len(d)] += 1
            ca.update(a)
            cd.update(d)
        assert count == 1125
        access.update(ca)
        dirty.update(cd)
        per_canister.append({"cell": file["cell"], "calls": count,
                             "all_accessed": sorted(p for p, n in ca.items() if n == count),
                             "all_dirty": sorted(p for p, n in cd.items() if n == count)})
    assert calls == 18000
    universal_a = sorted(p for p, n in access.items() if n == calls)
    universal_d = sorted(p for p, n in dirty.items() if n == calls)
    universal_fees = calls * 80000 * (len(universal_a) + len(universal_d))
    return {"run": str(run.relative_to(ROOT)), "completed_index_sha256": digest(index_bytes),
            "verified_raw_files": len(index["files"]), "calls": calls, "instructions": instructions,
            "included_page_instructions": fees, "mean_accessed": sum(access.values()) / calls,
            "mean_dirty": sum(dirty.values()) / calls, "all_accessed": universal_a, "all_dirty": universal_d,
            "universal_page_instructions": universal_fees, "other_page_instructions": fees - universal_fees,
            "fixed_region_counts": {p: {"accessed": access[p], "dirty": dirty[p]} for p in (15, 26, 27, 32, 33, 34, 256)},
            "count_histogram": [{"accessed": a, "dirty": d, "calls": n} for (a, d), n in sorted(histogram.items())],
            "per_canister": per_canister}


report = {"scope": "Archived whole start entries; 64KiB region charges are included in total instructions.",
          "server_sha256": "1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c",
          "artifacts": {label: static_addresses(label) for label in ARTIFACTS},
          "starts": {label: start_pages(label, "rrt-minimal-" + run + "-500m-complete") for label, run in
                     (("foundation", "typed-root"), ("combined", "combined"), ("shared-allocation", "shared-allocation"),
                      ("payload-combined", "payload-combined"), ("directory-cache", "directory-cache"))},
          "limits": ["Absolute regions do not identify the individual allocations within a slab.",
                     "Pages33/34 are allocator-backed slabs; exact object attribution is a source-derived hypothesis.",
                     "Heap headers and codec flags are located from archived raw Wasm, not guessed from linker order.",
                     "Static co-location is artifact-specific; natural alignment does not guarantee future co-location.",
                     "This analysis does not rerun IC or replace whole-workload/source/lifecycle qualification."]}
Path(__file__).with_suffix(".json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps({k: {x: v[x] for x in ("instructions", "included_page_instructions", "all_accessed", "all_dirty")}
                  for k, v in report["starts"].items()}))
