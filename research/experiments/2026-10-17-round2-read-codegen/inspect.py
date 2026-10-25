#!/usr/bin/env python3
"""Extract checked-read helper code from a final Wasm without building or editing it."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument("wasm", type=Path)
parser.add_argument("--label", required=True)
args = parser.parse_args()
out = Path(__file__).parent
wat = subprocess.check_output(["wasm2wat", "--enable-memory64", str(args.wasm)], text=True)
lines = wat.splitlines(keepends=True)
functions = []
for name in ("raw_block", "live_arena", "decode_block"):
    needle = str(len(name)) + name
    matches = [i for i, line in enumerate(lines) if line.startswith("  (func ") and needle in line]
    calls = [i + 1 for i, line in enumerate(lines) if "call $" in line and needle in line]
    for ordinal, start in enumerate(matches):
        end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith("  (func ")), len(lines))
        snippet = "".join(lines[start:end])
        suffix = "" if len(matches) == 1 else "-" + str(ordinal)
        (out / f"{args.label}-{name}{suffix}.wat.txt").write_text(snippet)
        functions.append({"name": name, "wat_start_line": start + 1, "wat_end_line": end,
                          "static_lines": end - start, "sha256": hashlib.sha256(snippet.encode()).hexdigest(),
                          "call_lines": calls})
    if not matches:
        functions.append({"name": name, "defined": False, "call_lines": calls})
info = {"wasm": str(args.wasm), "wasm_bytes": args.wasm.stat().st_size,
        "wasm_sha256": hashlib.sha256(args.wasm.read_bytes()).hexdigest(),
        "method": "wasm2wat --enable-memory64; named checked-read helper extraction",
        "functions": functions}
(out / f"{args.label}-codegen.json").write_text(json.dumps(info, indent=2) + "\n")
print(json.dumps(info, indent=2))
