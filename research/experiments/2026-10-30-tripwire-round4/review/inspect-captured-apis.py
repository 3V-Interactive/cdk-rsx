#!/usr/bin/env python3
"""Report API-detail availability without inventing counts from aggregate fees."""
import argparse
import collections
import gzip
import hashlib
import json
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("result", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result_bytes = args.result.read_bytes()
    result = json.loads(result_bytes)
    trace = result["runs"][0]["nativeMemoryTrace"]["completedWithMaintenance"]
    fields = collections.Counter()
    rules = collections.Counter()
    units = collections.Counter()
    profile_fields = collections.Counter()
    profiled = 0
    rows = 0
    shards = 0
    api_records = []
    for cell in trace["files"]:
        for shard in cell["shards"]:
            compressed = Path(shard["path"]).read_bytes()
            raw = gzip.decompress(compressed)
            if sha(compressed) != shard["gzipSha256"] or sha(raw) != shard["rawSha256"]:
                raise ValueError("Indexed shard checksum mismatch: " + shard["path"])
            data = json.loads(raw)
            shards += 1
            for entry in data["executions"]:
                rows += 1
                fields.update(entry.keys())
                profile = entry.get("instruction_profile")
                if profile is not None:
                    profiled += 1
                    profile_fields.update(profile.keys())
                    api_records.append(dict(sequence_number=entry["sequence_number"],
                                            api_calls=profile.get("api_calls")))
            for cost in data["runtime_costs"]:
                rules[cost["rule_id"]] += 1
                units[cost["unit"]] += 1
    output = dict(
        scope="Read only every explicitly indexed complete trace shard; availability is independent of the ordinary raw-ledger audit.",
        result=str(args.result), result_sha256=sha(result_bytes),
        indexed_shards=shards, checked_execution_rows=rows,
        execution_field_occurrences=fields,
        instruction_profile_records=profiled,
        instruction_profile_field_occurrences=profile_fields,
        runtime_rule_occurrences=rules, runtime_unit_occurrences=units,
        captured_profile_api_records=api_records,
        named_api_totals=None,
        conclusion=("No per-name System API counters or instruction profiles were captured. time, performance_counter and call_data_append invocation/cost totals are unavailable, not zero. No counts are inferred from tariff or aggregate instruction deltas."
                    if not profiled else "Instruction profiles exist; inspect the exact captured API records before deriving totals."),
    )
    args.output.write_text(json.dumps(output, indent=2) + "\n")
    print(json.dumps(dict(output=str(args.output), indexed_shards=shards,
                          checked_execution_rows=rows, instruction_profile_records=profiled,
                          runtime_rule_ids=list(rules), conclusion=output["conclusion"])))


if __name__ == "__main__":
    main()
