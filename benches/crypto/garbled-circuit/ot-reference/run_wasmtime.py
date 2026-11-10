#!/usr/bin/env python3
"""Run the standalone wasm32-WASI fixture; fuel is never IC instructions."""
import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path

import wasmtime


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("wasm", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--fuel", type=int, default=50_000_000_000)
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--count", type=int, choices=[8, 80, 800, 8000])
    selection.add_argument("--control", choices=["noop", "base128"])
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    config = wasmtime.Config()
    config.wasm_exceptions = True
    config.consume_fuel = True
    engine = wasmtime.Engine(config)
    module = wasmtime.Module.from_file(engine, str(args.wasm))
    imports = [{"module": item.module, "name": item.name} for item in module.imports]
    if any(item["module"] != "wasi_snapshot_preview1" for item in imports):
        raise RuntimeError("Unexpected non-WASI import; no native crypto callbacks allowed")
    store = wasmtime.Store(engine)
    store.set_fuel(args.fuel)
    wasi = wasmtime.WasiConfig()
    wasi.argv = ["gc_ot_probe"] + ([str(args.count)] if args.count else [args.control] if args.control else [])
    wasi.stdout_file = str(args.out / "stdout.jsonl")
    wasi.stderr_file = str(args.out / "stderr.txt")
    store.set_wasi(wasi)
    linker = wasmtime.Linker(engine)
    linker.define_wasi()
    error = None
    try:
        instance = linker.instantiate(store, module)
        instance.exports(store)["_start"](store)
    except wasmtime.ExitTrap as exc:
        if exc.code:
            error = str(exc)
    except Exception as exc:
        error = str(exc)
    consumed = args.fuel - store.get_fuel()
    rows = [json.loads(line) for line in (args.out / "stdout.jsonl").read_text().splitlines()]
    chosen = [row for row in rows if row.get("kind") == "chosen-message"]
    expected_counts = [args.count] if args.count else [8, 80, 800, 8000]
    if args.control:
        expected_counts = []
    passed = (error is None and [row["logical_ots"] for row in chosen] == expected_counts
              and all(row.get("ok") for row in rows)
              and all(row["checked_outputs"] == row["logical_ots"] for row in chosen))
    if args.control:
        expected_kind = "noop-control" if args.control == "noop" else "base-ot-control"
        passed = passed and len(rows) == 1 and rows[0].get("kind") == expected_kind
    memory = instance.exports(store)["memory"] if "instance" in locals() else None
    declared_memory = next(item.type for item in module.exports
                           if isinstance(item.type, wasmtime.MemoryType))
    receipt = {
        "scope": "standalone wasm32-WASI, neither wasm64 IC nor installed canister",
        "wasmtime_python_version": importlib.metadata.version("wasmtime"),
        "wasm_sha256": hashlib.sha256(args.wasm.read_bytes()).hexdigest(),
        "wasm_bytes": args.wasm.stat().st_size,
        "imports": imports,
        "wasm_exceptions": True,
        "wasmtime_fuel_limit": args.fuel,
        "wasmtime_fuel_consumed": consumed,
        "fuel_scope": "whole standalone fixture including all selected tests, setup, output checks and stdout",
        "selected_logical_count": args.count,
        "selected_control": args.control,
        "initial_linear_memory_pages": declared_memory.limits.min,
        "maximum_linear_memory_pages": declared_memory.limits.max,
        "final_linear_memory_pages": memory.size(store) if memory else None,
        "linear_memory_page_bytes": 65536,
        "memory_scope": "Whole Wasm linear-memory capacity including stack, static data and heap; not live heap or IC page fees",
        "ic_instruction_count": None,
        "error": error,
        "passed": passed,
    }
    (args.out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
