#!/usr/bin/env python3
"""Derive bounded cost views from the independently rehashed selected control."""
from pathlib import Path
import hashlib
import importlib.util
import json
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
AUDIT = HERE / "control-raw-audit.json"
EXPLAIN = ROOT / "playground/tripwire-heavy16-20261029/profiling/pocket-ic-explain-frozen6a.json"
x = json.loads(AUDIT.read_text())
assert x["status"] == "PASS" and x["cycle_residual"] == 0
result = json.loads(Path(x["result"]).read_text())
artifact = Path(result["manifest"]["artifactDirectory"])
config, = x["runtime_configurations"].values()
assert config["cost_schedule"] == "Normal"
assert config["subnet_size"] == config["reference_subnet_size"] == "13"
assert config["cycles.ten_update_instructions_execution_fee_wasm64"] == "20"
assert config["cycles.update_message_execution_fee"] == "5000000"
assert config["cycles.xnet_call_fee"] == "260000"
assert config["cycles.xnet_byte_transmission_fee"] == "1000"
explain = json.loads(EXPLAIN.read_text())
assert explain["server_binary_sha256"] == x["server_sha256"]
append = explain["system_api_costs"]["call_data_append"]
assert append["configured_overhead"] == "500"
assert append["variable_model"] == "Configured base + 50 * input bytes."

spec = importlib.util.spec_from_file_location("comparison", HERE / "compare-heavy.py")
comparison = importlib.util.module_from_spec(spec)
spec.loader.exec_module(comparison)
roles, callback_origins = comparison.role_map(artifact)
replicated = x["totals"]["replicated"]
instructions = replicated["instructions"]
pages = replicated["pageAccessInstructions"]
other = instructions - pages
functions = {}
for name, values in x["functions"].items():
    functions[roles.get(name, name)] = {
        **values,
        "percent_complete_instructions": 100 * values["instructions"] / instructions,
        "percent_non_page_remainder": 100 * values["otherInstructionsBySubtraction"] / other,
        "mean_instructions_per_finished_entry": values["instructions"] / values["executions"],
    }
assert not [name for name in functions if name.startswith("callback")]

calls = sum(x["request_calls"].values())
request_bytes = sum(x["request_bytes"].values())
argument_bytes = sum(size - len(method.encode()) * x["request_calls"][method]
                     for method, size in x["request_bytes"].items())
execution_instruction_cycles = 2 * instructions
execution_base_cycles = 5_000_000 * replicated["executions"]
transmission_call_cycles = 260_000 * calls
transmission_byte_cycles = 1_000 * request_bytes
assert execution_instruction_cycles + execution_base_cycles == x["cycle_ledger"]["ic.cycles.execution.v1"]
assert transmission_call_cycles + transmission_byte_cycles == x["cycle_ledger"]["ic.cycles.transmission.v1"]
assert sum(x["cycle_ledger"].values()) == x["cycle_balance"]

outputs = {}
for name in ["reactor_cell.raw.wasm", "reactor_cell.wasm"]:
    data = (artifact / name).read_bytes()
    outputs[name] = {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
assert outputs["reactor_cell.wasm"]["sha256"] == x["artifact_sha256"]
headers = subprocess.check_output(["wasm-objdump", "-h", str(artifact / "reactor_cell.wasm")], text=True)
(HERE / "control-wabt-sections.txt").write_text(headers)
summary = {
    "scope": "Selected control; independent reread of indexed frozen evidence. No live instance, build or benchmark was run.",
    "artifact_directory": str(artifact),
    "factory_head_at_review": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
    "sdk_head_at_review": subprocess.check_output(["git", "-C", "cdk-rsx", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
    "audit_sha256": hashlib.sha256(AUDIT.read_bytes()).hexdigest(),
    "frozen_explain_sha256": hashlib.sha256(EXPLAIN.read_bytes()).hexdigest(),
    "server_sha256": x["server_sha256"],
    "outputs": outputs,
    "replicated": {**replicated, "otherInstructionsBySubtraction": other,
                   "percent_included_page_instructions": 100 * pages / instructions},
    "functions": functions,
    "callback_origins": callback_origins,
    "exclusive_cycle_components": {
        "replicated_instruction_cycles": execution_instruction_cycles,
        "replicated_execution_bases": execution_base_cycles,
        "ingress": x["cycle_ledger"]["ic.cycles.ingress.v1"],
        "request_call_bases": transmission_call_cycles,
        "request_bytes": transmission_byte_cycles,
        "settled_response_bytes": x["cycle_ledger"]["ic.cycles.response_transmission.v1"],
        "total": x["cycle_balance"],
    },
    "same_traffic_append_model": {
        "request_calls": calls, "request_bytes_including_methods": request_bytes,
        "argument_bytes_excluding_methods": argument_bytes,
        "variable_instructions_for_these_argument_bytes": 50 * argument_bytes,
        "base_instructions_if_one_nonempty_append_per_request": 500 * calls,
        "extra_base_instructions_per_extra_nonempty_append": 500,
        "qualification": "Derived from frozen API tariff and captured transmitted arguments; not an observed per-API instruction profile or a removable budget. Splitting the same bytes preserves their 50I/byte tariff.",
    },
    "interpretation": [
        "Page instructions are included in complete instructions and their cycle conversion; never add them again.",
        "The non-page remainder includes static Wasm, dynamic bulk work, system APIs and runtime; it is not isolated CPU or serialization work.",
        "Each physical message/callback starts a new 64KiB first-access/first-dirty epoch; DTS continuation slices preserve their epoch.",
        "Discarded query entries stay outside replicated instruction/cycle totals.",
        "Current factory/SDK heads identify this review context and do not rename the measured artifact's archived source identities.",
    ],
}
(HERE / "control-cost-buckets.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps({"status": "PASS", "replicated": summary["replicated"],
                  "exclusive_cycle_components": summary["exclusive_cycle_components"],
                  "outputs": outputs}))
