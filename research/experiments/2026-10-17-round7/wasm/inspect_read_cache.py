#!/usr/bin/env python3
"""Read only: inspect provenance-matched immutable-admission Wasm code shape."""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import re
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument("provenance", type=Path)
parser.add_argument("artifact")
parser.add_argument("--output", required=True, type=Path)
parser.add_argument("--extract", action="store_true")
args = parser.parse_args()
artifact = json.loads(args.provenance.read_text())["artifacts"][args.artifact]
wasm = Path(artifact["path"])
assert hashlib.sha256(wasm.read_bytes()).hexdigest() == artifact["sha256"]
assert wasm.stat().st_size == artifact["bytes"]
lines = subprocess.check_output(
    ["wasm2wat", "--enable-memory64", str(wasm)], text=True
).splitlines(keepends=True)
starts = [i for i, line in enumerate(lines) if line.startswith("  (func ")]
records = []
for ordinal, start in enumerate(starts):
    name = lines[start]
    label = None
    if "7storage" in name and "_4Read" in name:
        for needle, description in (
            ("9StoreRead4meta", "Read-meta"),
            ("12block_access", "Read-block-access"),
            ("17with_object_bytes", "Read-object-bytes"),
            ("24with_bounded_block_bytes", "Read-bounded-block-bytes"),
        ):
            if needle in name:
                label = description
    if "11InlineCache" in name and "10ResourceId" in name and "6insert" in name:
        if "10Descriptor" in name:
            label = "Descriptor-cache-insert"
        elif "14ReadDescriptor" in name:
            label = "ReadDescriptor-cache-insert"
    if label is None:
        continue
    end = starts[ordinal + 1] if ordinal + 1 < len(starts) else len(lines)
    body = lines[start:end]
    text = "".join(body)
    frame = re.search(r"global.get \$__stack_pointer\s+i64.const (\d+)\s+i64.sub", "".join(body[:15]))
    opcodes = collections.Counter(line.strip().split()[0] for line in body if line.strip())
    copies = []
    allocations = []
    for i, line in enumerate(body):
        if line.strip() == "memory.copy":
            constant = re.fullmatch(r"\s*i64.const (\d+)\s*", body[i - 1])
            copies.append({"line": i + 1, "constant_bytes": int(constant[1]) if constant else None})
        if "RuntimeAllocator" in line and "GlobalAlloc5alloc" in line:
            constant = re.fullmatch(r"\s*i64.const (\d+)\s*", body[i - 1])
            allocations.append({"line": i + 1, "constant_requested_bytes": int(constant[1]) if constant else None})
    record = {
        "role": label,
        "symbol": re.search(r"\(func (\$\S+)", name)[1],
        "wat_lines": len(body),
        "stack_frame_bytes": int(frame[1]) if frame else None,
        "static_memory_copies": copies,
        "static_allocator_calls": allocations,
        "static_opcode_counts": {op: opcodes[op] for op in ("memory.copy", "memory.fill", "v128.load", "v128.store", "call", "call_indirect")},
        "extract_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if args.extract:
        path = args.output.with_name(args.output.stem + "-" + label + ".wat.txt")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        record["extract"] = str(path)
    records.append(record)
result = {
    "artifact": args.artifact,
    "wasm_sha256": artifact["sha256"],
    "wasm_bytes": artifact["bytes"],
    "provenance": str(args.provenance),
    "provenance_sha256": hashlib.sha256(args.provenance.read_bytes()).hexdigest(),
    "functions": records,
    "limits": "Static per-function frame reservations, copy sites and allocator-request constants; not peak stack, dynamic frequency, rounded heap allocation or IC charge attribution.",
}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({"output": str(args.output), "functions": len(records)}))
