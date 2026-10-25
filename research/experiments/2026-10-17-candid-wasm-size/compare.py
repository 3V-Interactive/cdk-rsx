#!/usr/bin/env python3
"""Compare matched feature-off sizes and separately instrumented codec runs."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import statistics

# The host runner changed one explanatory string; no canister counter or call
# protocol changed. Keep the original receipts intact and accept only this exact
# source pair when comparing against the earlier measurements.
CACHE_POLICY_ERRATUM = {
    "before_runner_sha256": "c392ba66a980a32e2dc8e2a933c228303a917bc1e7cdbb184e9406b9ff56c983",
    "after_runner_sha256": "35b58e8c377a2104ae389855a2a081e8906e66dc76c6c92de88cac2cdec5d1d2",
    "correction": "IDLBuilder clears ENV and DOC_ENV on every encode; preceding decode does not warm that encoder graph. Other type/name maps and allocator state can persist.",
}
OLD_CACHE_POLICY = "fresh installation per method and payload; first update then repeated updates with identical bytes; decode warms this echo schema before encode even on the first update"
NEW_CACHE_POLICY = "fresh installation per method and payload; first update then repeated updates with identical bytes; IDLBuilder clears its type environment before each encode; other thread-local type/name state and allocator state can persist across updates"


def read(directory, name):
    return json.loads((directory / name).read_text())


def stats(values):
    return {"samples": len(values), "median": statistics.median(values),
            "min": min(values), "max": max(values)}


def change(before, after):
    return {"baseline": before, "candidate": after,
            "change_percent": 100 * (after / before - 1)}


def size(directory):
    measured = read(directory, "size.json")["prepared"]
    wasm = (directory / "prepared.wasm").read_bytes()
    assert hashlib.sha256(wasm).hexdigest() == measured["sha256"]
    assert read(directory, "install.json")["installed"]
    return {**{key: measured[key] for key in
               ("bytes", "replica_code_body_bytes", "methods", "sha256")},
            "gzip_bytes": len(gzip.compress(wasm, compresslevel=9, mtime=0))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline_size", "candidate_size", "baseline_instructions", "candidate_instructions"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    before_size, after_size = size(args.baseline_size), size(args.candidate_size)
    assert before_size["methods"] == after_size["methods"] == 128
    before = read(args.baseline_instructions, "instructions.json")
    after = read(args.candidate_instructions, "instructions.json")
    before_source = read(args.baseline_instructions, "source-receipt.json")
    after_source = read(args.candidate_instructions, "source-receipt.json")
    for field in ("compiler", "release_profile", "rustflags", "endpoints", "schema", "features", "sdk_sources_sha256"):
        assert before_source[field] == after_source[field], f"unmatched build input: {field}"
    runner_erratum_applies = False
    for name, digest in before_source["source_hashes"].items():
        if ("/canister/" in name and "/tests/" not in name) or name.endswith("runner/src/bin/instructions.rs"):
            if (name.endswith("runner/src/bin/instructions.rs")
                    and digest == CACHE_POLICY_ERRATUM["before_runner_sha256"]
                    and after_source["source_hashes"][name] == CACHE_POLICY_ERRATUM["after_runner_sha256"]):
                runner_erratum_applies = True
                continue
            assert digest == after_source["source_hashes"][name], f"unmatched fixture: {name}"
    for key in ("pocket_ic", "warmed_samples_per_case", "service_did_sha256"):
        assert before[key] == after[key], f"unmatched {key}"
    for key in before["instrumentation"].keys() | after["instrumentation"].keys():
        if (key == "cache_policy" and runner_erratum_applies
                and before["instrumentation"][key] == OLD_CACHE_POLICY
                and after["instrumentation"][key] == NEW_CACHE_POLICY):
            continue  # Explanatory correction above, not a measurement setting.
        assert before["instrumentation"][key] == after["instrumentation"][key], f"unmatched instrumentation: {key}"
    for directory, report in ((args.baseline_instructions, before), (args.candidate_instructions, after)):
        assert hashlib.sha256((directory / "prepared.wasm").read_bytes()).hexdigest() == report["prepared_wasm_sha256"]
    key = lambda row: (row["method"], row["case"])
    baseline_cases = {key(row): row for row in before["cases"]}
    candidate_cases = {key(row): row for row in after["cases"]}
    assert len(baseline_cases) == len(before["cases"]), "duplicate baseline case"
    assert len(candidate_cases) == len(after["cases"]), "duplicate candidate case"
    assert baseline_cases.keys() == candidate_cases.keys()
    assert len(baseline_cases) == 9, "require three methods and three payloads"
    rows = []
    for pair, left in baseline_cases.items():
        right = candidate_cases[pair]
        for field in ("request_bytes", "request_sha256", "fresh_install", "module_hash_verified"):
            assert left[field] == right[field], f"unmatched {pair}: {field}"
        assert left["fresh_install"] and left["module_hash_verified"]
        assert len(left["samples"]) == len(right["samples"]) == before["warmed_samples_per_case"] + 1
        assert before["warmed_samples_per_case"] >= 3
        for i, (a, b) in enumerate(zip(left["samples"], right["samples"])):
            for field in ("phase", "sequence", "argument_bytes", "reply_bytes", "reply_sha256"):
                assert a[field] == b[field], f"unmatched {pair}/{i}: {field}"
            assert a["sequence"] == i + 1 and a["exact_roundtrip"] and b["exact_roundtrip"]
            assert a["phase"] == ("first_update" if i == 0 else "warmed_update")
        row = {"method": pair[0], "case": pair[1], "request_bytes": left["request_bytes"]}
        for codec in ("decode", "encode"):
            field = codec + "_instructions"
            row[codec] = {
                "first_update": change(left["samples"][0][field], right["samples"][0][field]),
                "warmed_baseline": stats([s[field] for s in left["samples"][1:]]),
                "warmed_candidate": stats([s[field] for s in right["samples"][1:]]),
                "paired_updates": [change(a[field], b[field]) for a, b in zip(left["samples"], right["samples"])],
            }
            row[codec]["warmed_median_change_percent"] = 100 * (
                row[codec]["warmed_candidate"]["median"] / row[codec]["warmed_baseline"]["median"] - 1)
        rows.append(row)
    report = {
        "pocket_ic": before["pocket_ic"],
        "size_artifacts": {"baseline": before_size, "candidate": after_size},
        "size": {field: change(before_size[field], after_size[field]) for field in
                 ("bytes", "replica_code_body_bytes", "gzip_bytes")},
        "instruction_artifact_sha256": {"baseline": before["prepared_wasm_sha256"], "candidate": after["prepared_wasm_sha256"]},
        "instruction_units": "raw ic0.performance_counter(0) deltas; instrumentation not subtracted",
        "cache_policy_erratum": {"applied": runner_erratum_applies, **CACHE_POLICY_ERRATUM},
        "counter_controls": {label: sorted({s["counter_read_instructions"] for c in data["cases"] for s in c["samples"]})
                             for label, data in (("baseline", before), ("candidate", after))},
        "cases": rows,
    }
    args.out.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report["size"], indent=2))
    for row in rows:
        print(f"{row['method']}/{row['case']}: warm decode {row['decode']['warmed_median_change_percent']:+.2f}%, "
              f"encode {row['encode']['warmed_median_change_percent']:+.2f}%")


if __name__ == "__main__":
    main()
