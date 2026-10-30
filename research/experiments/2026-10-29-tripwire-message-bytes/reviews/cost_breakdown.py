#!/usr/bin/env python3
"""Read-only cost reconciliation for one complete Heavy16 trace capture.

The captured runtime rules, not current IC source, define the measured prices.
Only the requested JSON report is written. No build, canister or server is run.
"""

import argparse
import collections
import gzip
import hashlib
import json
from pathlib import Path


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def read_json(path):
    return json.loads(path.read_text())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result_paths = [
        p for p in args.results.glob("heavy*.json")
        if p.name != "heavy16-audit.json"
    ]
    assert len(result_paths) == 1, result_paths
    result_path = result_paths[0]
    result = read_json(result_path)
    assert len(result["runs"]) == 1
    run = result["runs"][0]
    audit_path = args.results / "heavy16-audit.json"
    audit = read_json(audit_path)
    assert audit["status"] == "PASS", audit["status"]
    index_paths = list(args.results.glob("memory-trace/*/completed/index.json"))
    assert len(index_paths) == 1, index_paths
    index_path = index_paths[0]
    index = read_json(index_path)
    server_hash = result["manifest"]["pocketIcSha256"]
    assert index["identity"]["serverBinaryHash"] == server_hash

    signed_cycles = collections.Counter()
    cycle_events = collections.Counter()
    requests = collections.defaultdict(collections.Counter)
    kinds = collections.Counter()
    seen = set()
    configurations = {}
    rules = {}
    shard_count = 0
    compressed_bytes = 0
    actual_reply_bytes = 0
    actual_reply_events = 0
    ingress_events = 0
    request_bytes = 0
    request_events = 0
    execution_prepayments = 0
    execution_refunds = 0
    recording_disabled_empty_shards = 0

    for cell in index["files"]:
        for shard in cell["shards"]:
            path = Path(shard["path"])
            compressed = path.read_bytes()
            assert sha256(compressed) == shard["gzipSha256"], path
            raw = gzip.decompress(compressed)
            assert sha256(raw) == shard["rawSha256"], path
            trace = json.loads(raw)
            assert trace["server_binary_hash"] == server_hash, path
            assert not trace["runtime_costs_truncated"], path
            assert not trace["runtime_cost_totals_incomplete"], path
            if not trace["runtime_costs_recording"]:
                # Final read-only inspection shards are exported after cost
                # recording stops. They must contain no new cost events.
                assert not trace["runtime_costs"], path
                assert shard["lastRuntimeCostSequence"] is None, path
                recording_disabled_empty_shards += 1
            for identity, configuration in trace["runtime_configurations"].items():
                if identity in configurations:
                    assert configurations[identity] == configuration, path
                configurations[identity] = configuration
            for name in [
                "ic.cycles.execution.v1", "ic.cycles.ingress.v1",
                "ic.cycles.transmission.v1", "ic.cycles.response_transmission.v1",
            ]:
                rule = trace["charge_rules"][name]
                if name in rules:
                    assert rules[name] == rule, path
                rules[name] = rule
            for event in trace["runtime_costs"]:
                identity = (event["canister_id"], event["sequence_number"])
                assert identity not in seen, (path, identity)
                seen.add(identity)
                rule = event["rule_id"]
                kind = event["kind"]
                kinds[(event["unit"], kind)] += 1
                if event["unit"] != "cycles":
                    continue
                assert kind in ["debit", "prepayment", "refund"], event
                amount = int(event["amount"])
                signed_cycles[rule] += amount if kind != "refund" else -amount
                cycle_events[(rule, kind)] += 1
                if rule == "ic.cycles.ingress.v1":
                    assert kind == "debit", event
                    ingress_events += 1
                if rule == "ic.cycles.execution.v1":
                    execution_prepayments += kind == "prepayment"
                    execution_refunds += kind == "refund"
                if rule == "ic.cycles.transmission.v1":
                    assert kind == "debit", event
                    count = int(event["payload_bytes"])
                    method = event["details"]["method"]
                    requests[method]["calls"] += 1
                    requests[method]["charged_bytes_including_method"] += count
                    requests[method]["argument_bytes"] += count - len(method.encode("utf-8"))
                    requests[method]["cycles"] += amount
                    request_events += 1
                    request_bytes += count
                if rule == "ic.cycles.response_transmission.v1" and kind == "refund":
                    actual_reply_events += 1
                    actual_reply_bytes += int(event["payload_bytes"])
            shard_count += 1
            compressed_bytes += len(compressed)

    # This experiment's captured prices have no subnet scaling or free schedule.
    distinct_configurations = list({
        json.dumps(c, sort_keys=True): c for c in configurations.values()
    }.values())
    assert len(distinct_configurations) == 1
    configuration = distinct_configurations[0]
    assert configuration["cost_schedule"] == "Normal"
    assert configuration["subnet_size"] == configuration["reference_subnet_size"] == "13"
    instruction_rate = int(configuration["cycles.ten_update_instructions_execution_fee_wasm64"]) // 10
    fixed_execution_fee = int(configuration["cycles.update_message_execution_fee"])
    call_fee = int(configuration["cycles.xnet_call_fee"])
    byte_fee = int(configuration["cycles.xnet_byte_transmission_fee"])
    ingress_base_fee = int(configuration["cycles.ingress_message_reception_fee"])
    ingress_byte_fee = int(configuration["cycles.ingress_byte_reception_fee"])

    complete = index["replicated"]
    assert complete == audit["complete"]["replicated"]
    instruction_cycles = complete["instructions"] * instruction_rate
    # Response execution allowances add a prepayment/refund pair per call.
    # They are reservations, so the fixed fee uses actual finished entries.
    fixed_execution_cycles = complete["executions"] * fixed_execution_fee
    assert execution_prepayments == execution_refunds
    assert signed_cycles["ic.cycles.execution.v1"] == instruction_cycles + fixed_execution_cycles
    assert signed_cycles["ic.cycles.transmission.v1"] == request_events * call_fee + request_bytes * byte_fee
    assert signed_cycles["ic.cycles.response_transmission.v1"] == actual_reply_bytes * byte_fee
    assert actual_reply_events == request_events
    ingress_variable_cycles = signed_cycles["ic.cycles.ingress.v1"] - ingress_events * ingress_base_fee
    assert ingress_variable_cycles % ingress_byte_fee == 0
    total_cycles = sum(signed_cycles.values())
    charged_cycles = run["completedWithMaintenance"]["cyclesCharged"]
    assert charged_cycles == audit["complete_cycles"]
    residual = charged_cycles - total_cycles
    assert residual == 0, residual

    report = {
        "format": "tripwire-compact-cost-review-v1",
        "scope": "Complete primary plus normal maintenance; captured canister cycle events. Discarded queries and scheduler capacity costs are separate.",
        "receipts": {
            "result": {"path": str(result_path), "sha256": sha256(result_path.read_bytes())},
            "audit": {"path": str(audit_path), "sha256": sha256(audit_path.read_bytes())},
            "index": {"path": str(index_path), "sha256": sha256(index_path.read_bytes())},
            "server_binary_sha256": server_hash,
            "wasm_sha256": result["manifest"]["wasmSha256"],
            "factory_source_commit": audit["source_commit"],
            "source_closure_sha256": audit["source_closure_sha256"],
            "artifact_sha256": audit["artifact_sha256"],
        },
        "capture": {
            "verified_shards": shard_count,
            "verified_compressed_bytes": compressed_bytes,
            "runtime_cost_events": len(seen),
            "recording_disabled_empty_shards": recording_disabled_empty_shards,
            "execution_prepayment_events": execution_prepayments,
            "execution_refund_events": execution_refunds,
            "runtime_cost_events_by_unit_kind": {f"{u}:{k}": n for (u, k), n in sorted(kinds.items())},
        },
        "captured_pricing": {
            "configuration": {k: v for k, v in configuration.items() if k.startswith("cycles.") or k in ["cost_schedule", "subnet_size", "reference_subnet_size"]},
            "rules": {name: {"formula": rule["formula"], "source": [{"file": s["file"], "line": s["line"], "sha256": s["sha256"]} for s in rule["source"]]} for name, rule in rules.items()},
        },
        "cycles": {
            "execution": signed_cycles["ic.cycles.execution.v1"],
            "instruction_component": instruction_cycles,
            "fixed_execution_component": fixed_execution_cycles,
            "ingress": signed_cycles["ic.cycles.ingress.v1"],
            "request_transmission": signed_cycles["ic.cycles.transmission.v1"],
            "call_base_component": request_events * call_fee,
            "request_byte_component": request_bytes * byte_fee,
            "settled_reply_transmission": signed_cycles["ic.cycles.response_transmission.v1"],
            "other_by_rule": {r: n for r, n in signed_cycles.items() if r not in rules},
            "sum_captured": total_cycles,
            "balance_charged": charged_cycles,
            "residual": residual,
        },
        "traffic": {
            "request_calls_including_self": request_events,
            "request_charged_bytes_including_methods": request_bytes,
            "request_methods": dict(sorted(requests.items())),
            "settled_reply_calls": actual_reply_events,
            "settled_reply_bytes": actual_reply_bytes,
            "ingress_messages": ingress_events,
            "ingress_signed_envelope_bytes_inferred_from_exact_fee": ingress_variable_cycles // ingress_byte_fee,
        },
        "instructions": {
            **complete,
            "other_instructions_by_subtraction": complete["instructions"] - complete["pageAccessInstructions"],
            "discarded": index["discarded"],
            "primary_functions": audit["functions"],
        },
        "work": audit["exact_work"],
        "complete_model_millis": audit["complete_millis"],
        "workflow_latency_millis": audit["workflow_latency_millis"],
        "root_latency_millis": audit["root_latency_millis"],
        "queue_delay_millis": audit["queue_delay_millis"],
        "memory_after_drain": audit["memory_after_drain"],
        "physical_peer_calls": audit["physical_calls"],
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"output": str(args.output), "verified_shards": shard_count, "cycles": report["cycles"], "traffic": report["traffic"]}, indent=2))


if __name__ == "__main__":
    main()
