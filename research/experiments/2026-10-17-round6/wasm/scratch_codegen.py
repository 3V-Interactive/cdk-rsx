#!/usr/bin/env python3
"""Preserve the measured scratch candidate's shared Wasm helpers, without builds."""
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[4]
OUT = Path(__file__).resolve().parent
records = {}
for label, run in (("baseline", "045958"), ("scratch", "052712")):
    provenance = ROOT / f"bench/results/2026-10-17-{run}/merged/provenance.json"
    artifact = json.loads(provenance.read_text())["artifacts"]["deque-retained"]
    wasm = Path(artifact["path"])
    assert hashlib.sha256(wasm.read_bytes()).hexdigest() == artifact["sha256"]
    lines = subprocess.check_output(
        ["wasm2wat", "--enable-memory64", str(wasm)], text=True
    ).splitlines(keepends=True)
    starts = [i for i, line in enumerate(lines) if line.startswith("  (func ")]
    matches = [
        (ordinal, start) for ordinal, start in enumerate(starts)
        if "6Memory10with_bytes" in lines[start] and "5FnMut" in lines[start]
    ]
    assert len(matches) == 1
    ordinal, start = matches[0]
    body = lines[start:starts[ordinal + 1]]
    path = OUT / f"{label}-deque-shared-with-bytes.wat.txt"
    path.write_text("".join(body))
    callback = next(i for i, line in enumerate(body) if "call_indirect" in line)
    # Both functions put the retained branch before the stable scratch branch.
    # Compare every opcode through that first callback, including its error arms,
    # ignoring only block nesting and relative branch label numbers.
    prefix = []
    for line in body[2:callback + 1]:
        line = re.sub(r"\s*;.*", "", line).strip()
        line = re.sub(r" \(;.*", "", line)
        if line.startswith(("block", "end")):
            continue
        if re.match(r"br(?:_if)? \d+", line):
            line = line.split()[0]
        if line:
            prefix.append(line)
    restore = [i for i, line in enumerate(body) if "global.set $__stack_pointer" in line][-1]
    epilogue = [line.strip().rstrip(")") for line in body[restore - 3:restore + 2]]
    records[label] = {
        "wasm_sha256": artifact["sha256"],
        "extract": str(path.relative_to(ROOT)),
        "extract_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "wat_lines": len(body),
        "prefix_through_retained_callback": prefix,
        "stack_restore_and_following_opcode": epilogue,
    }
assert records["baseline"]["prefix_through_retained_callback"] == records["scratch"]["prefix_through_retained_callback"]
records["conclusion"] = (
    "Prefix opcodes through the retained callback match after ignoring only "
    "block nesting and relative branch labels. The candidate successful epilogue "
    "adds an explicit return. Stable scratch paths remain in the full extracts. "
    "This is code-shape evidence, not a complete dynamic IC execution trace."
)
(OUT / "scratch-codegen.json").write_text(json.dumps(records, indent=2) + "\n")
print(json.dumps({"retained_prefix_equal": True, "output": str(OUT / "scratch-codegen.json")}))
