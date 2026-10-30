#!/usr/bin/env python3
"""Read only the explicitly indexed Heavy16 shards; retain an independent ledger."""
import argparse
import base64
import collections
import gzip
import hashlib
import json
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def count_ranges(ranges):
    return sum(int(end) - int(start) for start, end in ranges)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("result", type=Path)
    parser.add_argument("artifact", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result_bytes = args.result.read_bytes()
    result = json.loads(result_bytes)
    run = result["runs"][0]
    trace = run["nativeMemoryTrace"]["completedWithMaintenance"]
    artifact = json.loads(args.artifact.read_bytes())
    failures = []
    files = [shard for cell in trace["files"] for shard in cell["shards"]]
    if len(files) > 4096:
        raise ValueError("unexpectedly large indexed trace")
    functions = collections.defaultdict(collections.Counter)
    page_histograms = collections.defaultdict(collections.Counter)
    totals = {key: collections.Counter() for key in ("replicated", "discarded")}
    cycle_ledger = collections.Counter()
    cycle_events = collections.Counter()
    request_bytes = collections.Counter()
    request_calls = collections.Counter()
    reply_bytes = collections.Counter()
    configurations = {}
    seen_execution = set()
    seen_runtime = set()
    seen_outputs = []
    charge_rule_digests = set()
    rows = 0
    for shard in files:
        path = Path(shard["path"])
        compressed = path.read_bytes()
        raw = gzip.decompress(compressed)
        if sha(compressed) != shard["gzipSha256"] or sha(raw) != shard["rawSha256"]:
            failures.append("shard checksum: " + str(path))
        data = json.loads(raw)
        if data["server_binary_hash"] != result["manifest"]["pocketIcSha256"]:
            failures.append("server hash: " + str(path))
        for key in ("truncated", "dropped_instructions_incomplete", "runtime_costs_truncated",
                    "runtime_cost_totals_incomplete"):
            if data.get(key):
                failures.append(key + ": " + str(path))
        # The trace serializes u64 counts as decimal strings, including "0".
        for key in ("dropped_executions", "dropped_instructions"):
            if int(data.get(key, 0)):
                failures.append(key + ": " + str(path))
        charge_rule_digests.add(sha(json.dumps(data["charge_rules"], sort_keys=True,
                                             separators=(",", ":")).encode()))
        for subnet, config in data["runtime_configurations"].items():
            if subnet in configurations and configurations[subnet] != config:
                failures.append("configuration changed: " + subnet)
            configurations[subnet] = config
        for entry in data["executions"]:
            sequence = entry["sequence_number"]
            if sequence in seen_execution:
                failures.append("duplicate execution: " + sequence)
            seen_execution.add(sequence)
            rows += 1
            api = entry["api_type"]
            replicated = api not in ("non replicated query", "inspect message", "composite query", "composite query callback")
            bucket = "replicated" if replicated else "discarded"
            accessed = count_ranges(entry["accessed_pages"])
            dirtied = count_ranges(entry["dirty_pages"])
            values = dict(executions=1, instructions=int(entry["instructions"]),
                          pageAccessInstructions=int(entry["page_access_instructions"]),
                          access64=accessed, dirty64=dirtied,
                          errors=int(entry["outcome"] in ("error", "trap")))
            totals[bucket].update(values)
            if values["pageAccessInstructions"] != 80000 * (accessed + dirtied):
                failures.append("page geometry: " + sequence)
            if entry.get("module_hash") != artifact["wasmSha256"]:
                failures.append("module hash: " + sequence)
            if entry.get("detail_truncated") or entry.get("attempt", {}).get("slice_details_truncated"):
                failures.append("entry detail truncated: " + sequence)
            if replicated:
                functions[entry["function"]].update(values)
                page_histograms[entry["function"]][(accessed, dirtied)] += 1
        for cost in data["runtime_costs"]:
            sequence = cost["sequence_number"]
            if sequence in seen_runtime:
                failures.append("duplicate runtime cost: " + sequence)
            seen_runtime.add(sequence)
            if cost["unit"] != "cycles":
                continue
            key = cost["rule_id"]
            kind = cost["kind"]
            signed = -1 if kind == "refund" else 1
            cycle_ledger[key] += signed * int(cost["amount"])
            cycle_events[key + ":" + kind] += 1
            if key == "ic.cycles.transmission.v1" and kind == "debit":
                method = cost["details"].get("method", "unknown")
                request_bytes[method] += int(cost["payload_bytes"])
                request_calls[method] += 1
            if key == "ic.cycles.response_transmission.v1" and kind == "refund":
                reply_bytes["all"] += int(cost["payload_bytes"])
    for key, actual in totals.items():
        if dict(actual) != trace[key]:
            failures.append("aggregate differs: " + key)
    for output in artifact["outputs"]:
        path = args.artifact.parent / Path(output["path"]).name
        contents = path.read_bytes()
        if sha(contents) != output["sha256"] or len(contents) != output["bytes"]:
            failures.append("artifact output: " + str(path))
        seen_outputs.append(path.name)
    archive = json.loads(gzip.decompress((args.artifact.parent / "reactor_cell.source-archive.json.gz").read_bytes()))
    prefix = archive["recorded_build_root"].rstrip("/") + "/"
    source_receipts = {item["path"].removeprefix(prefix): (item["bytes"], item["sha256"])
                       for item in artifact["sources"]}
    archive_receipts = {item["path"]: (item["bytes"], item["sha256"])
                        for item in archive["files"]}
    if (len(source_receipts) != len(artifact["sources"])
            or len(archive_receipts) != len(archive["files"])
            or source_receipts != archive_receipts):
        failures.append("archived source receipts differ from manifest")
    for item in archive["files"]:
        contents = base64.b64decode(item["contents_base64"])
        if len(contents) != item["bytes"] or sha(contents) != item["sha256"]:
            failures.append("source archive: " + item["path"])
    cycles = int(run["completedWithMaintenance"]["cyclesCharged"])
    if sum(cycle_ledger.values()) != cycles:
        failures.append("cycle balance residual")
    for values in functions.values():
        values["otherInstructionsBySubtraction"] = values["instructions"] - values["pageAccessInstructions"]
    output = dict(status="PASS" if not failures else "FAIL", failures=failures,
                  result=str(args.result), result_sha256=sha(result_bytes),
                  artifact_sha256=artifact["wasmSha256"],
                  server_sha256=result["manifest"]["pocketIcSha256"],
                  indexed_shards=len(files), checked_execution_rows=rows,
                  source_archive_files=len(archive["files"]), checked_outputs=seen_outputs,
                  archived_sources_match_manifest=source_receipts == archive_receipts,
                  charge_rule_digests=sorted(charge_rule_digests), totals=totals,
                  functions=functions,
                  page_histograms={fn: [{"access64": a, "dirty64": d, "executions": n}
                                        for (a, d), n in hist.most_common()]
                                   for fn, hist in page_histograms.items()},
                  cycle_ledger=cycle_ledger, cycle_events=cycle_events,
                  cycle_balance=cycles, cycle_residual=sum(cycle_ledger.values()) - cycles,
                  request_bytes=request_bytes, request_calls=request_calls,
                  actual_reply_bytes=reply_bytes,
                  runtime_configurations=configurations,
                  exact_work={key: run[key] for key in ("ingressSubmitted", "ingressRejected",
                      "rootWorkflows", "childWorkflows", "totalWorkflows", "workflowSteps",
                      "taskAttempts", "processedEndpointMessages", "dispatches", "wireItems",
                      "reofferedFrames", "verifiedCanonicalBlocks", "traps")},
                  root_latency_millis=run["rootLatencyMillis"],
                  workflow_latency_millis=run["latencyMillis"],
                  resources_after_drain=run["resourcesAfterDrain"])
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(output, indent=2) + "\n")
    print(json.dumps({key: output[key] for key in ("status", "indexed_shards",
        "checked_execution_rows", "source_archive_files", "totals", "cycle_ledger",
        "cycle_residual", "request_bytes", "request_calls", "actual_reply_bytes")} |
        {"failure_count": len(failures), "first_failures": failures[:10]}))


if __name__ == "__main__":
    main()
