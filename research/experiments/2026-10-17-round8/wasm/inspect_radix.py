#!/usr/bin/env python3
"""Inspect borrowed Radix mutation helpers in existing matched Wasm artifacts."""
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
    if "19cdk_rsx_collections" not in name or "5radix" not in name:
        continue
    if "13mutation_step" in name:
        prefix = "insert" if "13mutation_stepKb1_" in name else "remove"
        if "23read_private_block_with" in name:
            role = prefix + "-private-bridge"
        elif "17decode_block_with" in name:
            role = prefix + "-overflow-bridge"
        elif name.startswith("  (func $_RNCNCNC"):
            role = prefix + "-structural-node"
        else:
            role = prefix + "-route"
    elif "4load" in name:
        prefix = "load-read" if "4Read" in name else "load-write"
        role = prefix + ("-bridge" if "23read_private_block_with" in name else "")
    elif "E6insert" in name:
        role = "insert"
    elif "E6remove" in name:
        role = "remove"
    elif "E11write_value" in name:
        role = "write-value"
    else:
        continue
    end = starts[ordinal + 1] if ordinal + 1 < len(starts) else len(lines)
    body = lines[start:end]
    text = "".join(body)
    frame = re.search(r"global.get \$__stack_pointer\s+i64.const (\d+)\s+i64.sub", "".join(body[:15]))
    bulk = []
    contexts = []
    for i, line in enumerate(body):
        if line.strip() in ("memory.copy", "memory.fill"):
            constant = re.fullmatch(r"\s*i64.const (\d+)\s*", body[i - 1])
            bulk.append({"opcode": line.strip(), "line": i + 1, "constant_bytes": int(constant[1]) if constant else None})
        if line.lstrip().startswith("call ") and any(x in line for x in ("RuntimeAllocator", "write_private", "13mutation_step", "4load", "own_node")):
            contexts.append({"line": i + 1, "wat": "".join(body[max(0, i - 12):i + 1])})
    record = {
        "role": role,
        "symbol": re.search(r"\(func (\$\S+)", name)[1],
        "wat_lines": len(body),
        "stack_frame_bytes": int(frame[1]) if frame else None,
        "static_bulk_operations": bulk,
        "selected_call_contexts": contexts,
        "extract_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if args.extract:
        path = args.output.with_name(args.output.stem + "-" + role + ".wat.txt")
        assert not any(r.get("extract") == str(path) for r in records)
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
    "limits": "Static submitted code shape; sites can lie on different paths. Per-function reservations are not peak stack. No dynamic frequency, total allocation or IC charge attribution.",
}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({"output": str(args.output), "functions": len(records)}))
