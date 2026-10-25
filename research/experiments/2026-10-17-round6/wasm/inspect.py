#!/usr/bin/env python3
"""Inventory already-built, provenance-matched Wasm; not a dynamic profiler."""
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
args = parser.parse_args()
provenance = json.loads(args.provenance.read_text())
artifact = provenance["artifacts"][args.artifact]
wasm = Path(artifact["path"])
digest = hashlib.sha256(wasm.read_bytes()).hexdigest()
assert digest == artifact["sha256"]
assert wasm.stat().st_size == artifact["bytes"]
wat = subprocess.check_output(["wasm2wat", "--enable-memory64", str(wasm)], text=True)
lines = wat.splitlines(keepends=True)
starts = [i for i, line in enumerate(lines) if line.startswith("  (func ")]
functions = []
needles = (
    "7storage5get64", "7storage5put64", "7storage5id_at",
    "7storage12with_private", "7storage12with_scratch", "6Memory10with_bytes",
)
ops = ("memory.copy", "memory.fill", "call", "call_indirect", "v128.load", "v128.store")
for ordinal, start in enumerate(starts):
    if not any(needle in lines[start] for needle in needles):
        continue
    end = starts[ordinal + 1] if ordinal + 1 < len(starts) else len(lines)
    symbol = re.search(r"\(func (\$\S+)", lines[start]).group(1)
    body = lines[start:end]
    counts = collections.Counter(line.strip().split()[0] for line in body if line.strip())
    functions.append({
        "symbol": symbol,
        "wat_lines": end - start,
        "static_direct_calls": sum(line.strip() == "call " + symbol for line in lines),
        "static_opcodes": {op: counts[op] for op in ops},
        "wat_sha256": hashlib.sha256("".join(body).encode()).hexdigest(),
    })
counts = collections.Counter(line.strip().split()[0] for line in lines if line.strip())
result = {
    "artifact": args.artifact,
    "provenance": str(args.provenance),
    "provenance_sha256": hashlib.sha256(args.provenance.read_bytes()).hexdigest(),
    "wasm": str(wasm),
    "wasm_sha256": digest,
    "wasm_bytes": wasm.stat().st_size,
    "wasm2wat": subprocess.check_output(["wasm2wat", "--version"], text=True).strip(),
    "static_opcodes": {op: counts[op] for op in ops},
    "selected_functions": functions,
    "limits": "Static code sites, not execution frequency, metered charges or native Wasmtime machine code.",
}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps({"artifact": args.artifact, "sha256": digest, "output": str(args.output)}))
