#!/usr/bin/env python3
"""Inspect archived, provenance-matched Hash Wasm; never compile or run it."""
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
parser.add_argument("--extract", help="Only extract symbols matching this regex")
args = parser.parse_args()
provenance_bytes = args.provenance.read_bytes()
artifact = json.loads(provenance_bytes)["artifacts"][args.artifact]
wasm = Path(artifact["path"])
wasm_bytes = wasm.read_bytes()
assert hashlib.sha256(wasm_bytes).hexdigest() == artifact["sha256"]
assert len(wasm_bytes) == artifact["bytes"]
lines = subprocess.check_output(
    ["wasm2wat", "--enable-memory64", str(wasm)], text=True
).splitlines(keepends=True)
starts = [i for i, line in enumerate(lines) if line.startswith("  (func ")]
records = []
for ordinal, start in enumerate(starts):
    name = lines[start]
    if "8hash_map" not in name:
        continue
    end = starts[ordinal + 1] if ordinal + 1 < len(starts) else len(lines)
    body = lines[start:end]
    text = "".join(body)
    symbol = re.search(r"\(func (\$\S+)", name)[1]
    frame = re.search(
        r"global.get \$__stack_pointer\s+i64.const (\d+)\s+i64.sub",
        "".join(body[:20]),
    )
    opcodes = collections.Counter(line.strip().split()[0] for line in body if line.strip())
    bulk = []
    allocations = []
    write_calls = []
    callees = []
    for i, line in enumerate(body):
        opcode = line.strip()
        if opcode in ("memory.copy", "memory.fill"):
            constant = re.fullmatch(r"\s*i64.const (\d+)\s*", body[i - 1])
            bulk.append({
                "opcode": opcode,
                "line": i + 1,
                "constant_bytes": int(constant[1]) if constant else None,
            })
        if opcode.startswith("call "):
            callee = opcode.removeprefix("call ")
            callees.append(callee)
            if ("RuntimeAllocator" in callee and "GlobalAlloc5alloc" in callee) or "__rust_alloc" in callee:
                constant = re.fullmatch(r"\s*i64.const (\d+)\s*", body[i - 1])
                allocations.append({
                    "line": i + 1,
                    "callee": callee,
                    "preceding_constant": int(constant[1]) if constant else None,
                    "context": [part.strip() for part in body[max(0, i - 5):i + 1]],
                })
            if any(token in callee for token in ("write_block", "write_private", "write_node", "write_at")):
                write_calls.append({
                    "line": i + 1,
                    "callee": callee,
                    "context": [part.strip() for part in body[max(0, i - 8):i + 1]],
                })
    record = {
        "symbol": symbol,
        "wat_lines": len(body),
        "stack_frame_bytes": int(frame[1]) if frame else None,
        "static_bulk_operations": bulk,
        "static_allocator_calls": allocations,
        "static_write_calls": write_calls,
        "direct_callees": dict(collections.Counter(callees)),
        "static_opcode_counts": {
            op: opcodes[op] for op in (
                "memory.copy", "memory.fill", "v128.load", "v128.store",
                "i64.load", "i64.store", "i32.load", "i32.store",
                "call", "call_indirect",
            )
        },
        "extract_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if args.extract and re.search(args.extract, symbol):
        path = args.output.with_name(f"{args.output.stem}-function-{len(records):03}.wat.txt")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        record["extract"] = str(path)
    records.append(record)
result = {
    "artifact": args.artifact,
    "wasm_sha256": artifact["sha256"],
    "wasm_bytes": artifact["bytes"],
    "provenance": str(args.provenance),
    "provenance_sha256": hashlib.sha256(provenance_bytes).hexdigest(),
    "functions": records,
    "limits": (
        "Static submitted-Wasm sites and individual frame reservations; not dynamic "
        "frequency, peak stack, rounded heap allocation, or IC page charges. Allocator "
        "argument constants and Store write widths require checking signatures and "
        "surrounding instructions, not merely the preceding constant."
    ),
}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({"output": str(args.output), "functions": len(records)}))
