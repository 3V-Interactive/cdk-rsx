#!/usr/bin/env python3
"""Compare independently audited Heavy runs, preserving unknown callback roles."""
import argparse
import json
import re
import subprocess
from pathlib import Path


def role_map(directory):
    module = Path(directory) / "reactor_cell.wasm"
    dump = subprocess.check_output(["wasm-objdump", "-x", str(module)], text=True)
    mapped = {}
    origins = {}
    for table, function, symbol in re.findall(r"elem\[(\d+)\] = ref.func:(\d+) <(.*)>", dump):
        if "7cdk_rsx4call8callback" in symbol and "16BufferedResponse" in symbol and "15cdk_rsx_reactor" in symbol:
            role = "transport_reply"
        elif "timer_scope_callback" in symbol:
            role = "timer_reply"
        else:
            continue
        assert role not in origins, (role, origins)
        mapped[f"callback (table index {table})"] = role
        origins[role] = dict(table_index=int(table), function_index=int(function), exact_symbol=symbol)
    return mapped, origins


def load(path):
    audit = json.loads(path.read_text())
    assert audit["status"] == "PASS", path
    result = json.loads(Path(audit["result"]).read_text())
    run = result["runs"][0]
    directory = Path(result["manifest"]["artifactDirectory"])
    roles, origins = role_map(directory)
    functions = {roles.get(fn, fn): values for fn, values in audit["functions"].items()}
    unknown_callbacks = [fn for fn in audit["functions"] if fn.startswith("callback") and fn not in roles]
    memory = {key: sum(int(row["memory_metrics"][key]) for row in audit["resources_after_drain"]["rows"])
              for key in ("wasm_memory_size", "stable_memory_size")}
    return audit, run, directory, functions, origins, unknown_callbacks, memory


def differences(a, b):
    return {key: dict(control=a.get(key), candidate=b.get(key))
            for key in a.keys() | b.keys() if a.get(key) != b.get(key)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("control", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    a, arun, adir, afns, aorigins, aunknown, amemory = load(args.control)
    b, brun, bdir, bfns, borigins, bunknown, bmemory = load(args.candidate)
    delta = {key: b["totals"]["replicated"][key] - a["totals"]["replicated"][key]
             for key in a["totals"]["replicated"]}
    delta["otherInstructionsBySubtraction"] = delta["instructions"] - delta["pageAccessInstructions"]
    function_deltas = {fn: {key: bfns.get(fn, {}).get(key, 0) - afns.get(fn, {}).get(key, 0)
                           for key in afns.get(fn, {}).keys() | bfns.get(fn, {}).keys()}
                       for fn in afns.keys() | bfns.keys()}
    work_diff = differences(a["exact_work"], b["exact_work"])
    cycle_delta = {rule: b["cycle_ledger"].get(rule, 0) - a["cycle_ledger"].get(rule, 0)
                   for rule in a["cycle_ledger"].keys() | b["cycle_ledger"].keys()}
    size_a = (adir / "reactor_cell.wasm").stat().st_size
    size_b = (bdir / "reactor_cell.wasm").stat().st_size
    output = dict(status="PASS" if not work_diff and not aunknown and not bunknown else "REVIEW",
                  control_artifact_sha256=a["artifact_sha256"], candidate_artifact_sha256=b["artifact_sha256"],
                  control_audit=str(args.control), candidate_audit=str(args.candidate),
                  work_differences=work_diff, complete_replicated_delta=delta,
                  instruction_change_percent=100 * delta["instructions"] / a["totals"]["replicated"]["instructions"],
                  complete_cycles_delta=b["cycle_balance"] - a["cycle_balance"],
                  cycle_change_percent=100 * (b["cycle_balance"] - a["cycle_balance"]) / a["cycle_balance"],
                  cycle_ledger_delta=cycle_delta,
                  known_callback_origins=dict(control=aorigins, candidate=borigins),
                  unknown_callbacks=dict(control=aunknown, candidate=bunknown),
                  function_deltas=function_deltas,
                  request_bytes=dict(control=a["request_bytes"], candidate=b["request_bytes"]),
                  request_calls=dict(control=a["request_calls"], candidate=b["request_calls"]),
                  reply_bytes=dict(control=a["actual_reply_bytes"], candidate=b["actual_reply_bytes"]),
                  root_latency=dict(control=a["root_latency_millis"], candidate=b["root_latency_millis"]),
                  workflow_latency=dict(control=a["workflow_latency_millis"], candidate=b["workflow_latency_millis"]),
                  model_millis=dict(control=arun["completedWithMaintenance"]["simulatedMillis"],
                                    candidate=brun["completedWithMaintenance"]["simulatedMillis"]),
                  queue_latency=dict(control=arun["queueDelayMillis"], candidate=brun["queueDelayMillis"]),
                  memory_after_drain=dict(control=amemory, candidate=bmemory),
                  installed_wasm_bytes=dict(control=size_a, candidate=size_b),
                  installed_wasm_change_percent=100 * (size_b - size_a) / size_a,
                  captured_configuration_differences=differences(a["runtime_configurations"], b["runtime_configurations"]))
    args.output.write_text(json.dumps(output, indent=2, sort_keys=True) + "\n")
    print(json.dumps({key: output[key] for key in ("status", "work_differences", "complete_replicated_delta",
        "instruction_change_percent", "complete_cycles_delta", "cycle_change_percent", "model_millis",
        "root_latency", "memory_after_drain", "installed_wasm_change_percent")}))


if __name__ == "__main__":
    main()
