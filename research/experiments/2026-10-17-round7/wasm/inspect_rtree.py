#!/usr/bin/env python3
"""Inspect already-measured RTree aggregate returns, without compiling."""
import argparse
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
    if "7spatial" not in name:
        continue
    if "7spatial10SearchPage" in name and "6Access4read" in name:
        role = "search-page"
    elif "23read_bounded_block_with" in name:
        role = "read-callback-vtable" if "9call_once6vtable" in name else "read-callback"
    elif "11decode_node" in name and "23read_bounded_block_with" not in name:
        role = "decoder"
    elif name.startswith("  (func $_RINvMs") and "9load_node" in name:
        role = "load-node"
    elif name.startswith("  (func $_RINvMs") and "5RTree9insert_at" in name:
        role = "recursive-insert"
    elif name.startswith("  (func $_RINvMs") and "5RTree9remove_at" in name:
        role = "recursive-remove"
    elif "7spatial10split_node" in name:
        role = "split-node"
    else:
        continue
    end = starts[ordinal + 1] if ordinal + 1 < len(starts) else len(lines)
    body = lines[start:end]
    text = "".join(body)
    frame = re.search(r"global.get \$__stack_pointer\s+i64.const (\d+)\s+i64.sub", "".join(body[:15]))
    bulk = []
    for i, line in enumerate(body):
        if line.strip() in ("memory.copy", "memory.fill"):
            constant = re.fullmatch(r"\s*i64.const (\d+)\s*", body[i - 1])
            bulk.append({"opcode": line.strip(), "line": i + 1, "constant_bytes": int(constant[1]) if constant else None})
    record = {
        "role": role,
        "symbol": re.search(r"\(func (\$\S+)", name)[1],
        "wat_lines": len(body),
        "stack_frame_bytes": int(frame[1]) if frame else None,
        "static_bulk_operations": bulk,
        "extract_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if args.extract:
        path = args.output.with_name(args.output.stem + "-" + role + ".wat.txt")
        assert not any(record.get("extract") == str(path) for record in records)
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
    "limits": "Static submitted code shape; copy sites can lie on different paths. Frame sizes are individual reservations, not peak stack. No dynamic frequency or IC charge attribution.",
}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({"output": str(args.output), "functions": len(records)}))
