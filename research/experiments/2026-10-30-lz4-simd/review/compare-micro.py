#!/usr/bin/env python3
"""Compare independently audited rows without mixing body and whole costs."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("control", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    control = json.loads(args.control.read_text())
    candidate = json.loads(args.candidate.read_text())
    assert control["status"] == candidate["status"] == "PASS"
    assert control["server_sha256"] == candidate["server_sha256"]
    for key in ["compiler", "features", "configuration_digests", "charge_rule_digests"]:
        assert control[key] == candidate[key], key
    for key in ["correctness_cases", "accepted_cases", "rejected_cases", "independently_decoded_wasm_blocks"]:
        assert control[key] == candidate[key], key
    assert len(control["rows"]) == len(candidate["rows"])
    rows = []
    for a, b in zip(control["rows"], candidate["rows"]):
        assert a["row"] == b["row"]
        assert len(a["samples"]) == len(b["samples"])
        samples = []
        for x, y in zip(a["samples"], b["samples"]):
            assert x["sample"] == y["sample"]
            delta = {key: y[key] - x[key] for key in ["body_instructions", "prelude_instructions",
                "check_instructions", "whole_instructions", "whole_page_instructions", "whole_cycle_debit", "written"]}
            samples.append({"sample": x["sample"], "control": x, "candidate": y, "delta": delta,
                            "body_change_percent": 100 * delta["body_instructions"] / x["body_instructions"],
                            "whole_change_percent": 100 * delta["whole_instructions"] / x["whole_instructions"],
                            "exact_sample_output_match": x["output_sha256"] == y["output_sha256"]})
        rows.append({"row": a["row"], "samples": samples,
                     "footprint_staged_match": a["footprint_staged"] == b["footprint_staged"],
                     "footprint_after_match": a["footprint_after"] == b["footprint_after"],
                     "footprint_cleared_match": a["footprint_cleared"] == b["footprint_cleared"]})
    size_delta = candidate["installed_wasm_bytes"] - control["installed_wasm_bytes"]
    output = {"status": "PASS", "control_audit": str(args.control), "candidate_audit": str(args.candidate),
              "control_artifact": control["artifact_sha256"], "candidate_artifact": candidate["artifact_sha256"],
              "control_commit": control["artifact_commit"], "candidate_commit": candidate["artifact_commit"],
              "installed_wasm_bytes": {"control": control["installed_wasm_bytes"], "candidate": candidate["installed_wasm_bytes"],
                                       "delta": size_delta, "change_percent": 100 * size_delta / control["installed_wasm_bytes"]},
              "all_sample_outputs_match": all(s["exact_sample_output_match"] for r in rows for s in r["samples"]),
              "all_footprints_match": all(r[k] for r in rows for k in ["footprint_staged_match", "footprint_after_match", "footprint_cleared_match"]),
              "rows": rows,
              "scope": "Paired identical declared row populations. Raw Counter0 body, postcheck, whole update and whole page costs are separate. Compression postcheck executes the candidate local decoder, so its delta cannot be attributed to compression. No matrix-sum extrapolation to Heavy16."}
    args.output.write_text(json.dumps(output, indent=2) + "\n")
    print(json.dumps({key: output[key] for key in ["status", "candidate_artifact", "installed_wasm_bytes", "all_sample_outputs_match", "all_footprints_match"]}))
    for row in rows:
        sample = row["samples"][0]
        print(json.dumps({"name": row["row"]["name"], "direction": row["row"]["direction"],
            "body_percent": sample["body_change_percent"], "whole_percent": sample["whole_change_percent"],
            "body_delta": sample["delta"]["body_instructions"], "check_delta": sample["delta"]["check_instructions"],
            "page_delta": sample["delta"]["whole_page_instructions"]}))


if __name__ == "__main__":
    main()
