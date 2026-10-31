#!/usr/bin/env python3
"""Normalize isolated Wasmtime receipts without converting their fuel units."""
import argparse
import hashlib
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--evidence", type=Path, required=True)
    parser.add_argument("--source-manifest", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    source_hash = hashlib.sha256(args.source_manifest.read_bytes()).hexdigest()
    rows = []
    for path in args.evidence.rglob("receipt.json"):
        receipt = json.loads(path.read_text())
        count = receipt.get("selected_logical_count")
        control = receipt.get("selected_control")
        # The complete audit suite is a correctness run, outside the isolated
        # measurement matrix. Failed earlier attempts remain in their raw files.
        if count is None and control is None:
            continue
        if not receipt["passed"]:
            raise RuntimeError(f"An isolated qualification failed: {path}")
        outputs = [json.loads(line) for line in (path.parent / "stdout.jsonl").read_text().splitlines()]
        if len(outputs) != 1:
            raise RuntimeError(f"Expected one isolated output row: {path}")
        output = outputs[0]
        sample = next((int(part[7:]) for part in path.parts if part.startswith("sample-")), 0)
        rows.append({
            "case": control or f"chosen-{count}",
            "scope": "standalone-wasm32-wasi",
            "phase": "fresh-base-and-chosen" if count else control,
            "party": "both",
            "sample": sample,
            "logical_chosen_ots": count or 0,
            "base_ots": output.get("base_ots", 0),
            "internal_padded_ots": output.get("internal_ots", 0),
            "checked_outputs": output.get("checked_outputs", 0),
            "total_transport_bytes": output.get("total_transport_bytes", output.get("transport_bytes", 0)),
            "wasmtime_fuel": receipt["wasmtime_fuel_consumed"],
            "wasmtime_fuel_limit": receipt["wasmtime_fuel_limit"],
            "wasmtime_version": receipt["wasmtime_python_version"],
            "fuel_policy": "Wasmtime default fuel operator costs; no operator customization; whole process",
            "initial_linear_memory_pages": receipt["initial_linear_memory_pages"],
            "final_linear_memory_pages": receipt["final_linear_memory_pages"],
            "maximum_linear_memory_pages": receipt["maximum_linear_memory_pages"],
            "linear_memory_page_bytes": receipt["linear_memory_page_bytes"],
            "ic_instructions": None,
            "ic_cycles": None,
            "wasm_sha256": receipt["wasm_sha256"],
            "source_manifest_sha256": source_hash,
            "raw_receipt": str(path.relative_to(args.evidence)),
            "passed": True,
        })
    rows.sort(key=lambda row: (row["case"], row["sample"]))
    args.out.write_text("".join(json.dumps(row, sort_keys=True) + "\n" for row in rows))
    print(json.dumps({"rows": len(rows), "out": str(args.out), "fuel_unit": "wasmtime_fuel"}))


if __name__ == "__main__":
    main()
