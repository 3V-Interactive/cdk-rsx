#!/usr/bin/env python3
"""Summarize complete independently audited lanes against one fresh control."""
import argparse
import hashlib
import json
from pathlib import Path


def load(path):
    return json.loads(path.read_text())


def receipt(path):
    data = path.read_bytes()
    return dict(path=str(path), bytes=len(data), sha256=hashlib.sha256(data).hexdigest())


def percent(value, base):
    return 100 * (value - base) / base


def latency(values):
    return {key: values[key] for key in ("p50", "p95", "maximum")}


def row(name, audit_path):
    audit = load(audit_path)
    if audit["status"] != "PASS":
        raise ValueError(f"Raw audit did not pass: {audit_path}")
    result_path = Path(audit["result"])
    result = load(result_path)
    run = result["runs"][0]
    artifact = Path(result["manifest"]["artifactDirectory"])
    totals = audit["totals"]["replicated"]
    return dict(
        lane=name,
        raw_audit=receipt(audit_path),
        result=receipt(result_path),
        installed_wasm=receipt(artifact / "reactor_cell.wasm"),
        raw_wasm=receipt(artifact / "reactor_cell.raw.wasm"),
        complete_replicated=totals,
        other_instructions=totals["instructions"] - totals["pageAccessInstructions"],
        complete_cycles=audit["cycle_balance"],
        cycle_ledger=audit["cycle_ledger"],
        cycle_residual=audit["cycle_residual"],
        request_bytes=audit["request_bytes"],
        request_calls=audit["request_calls"],
        reply_bytes=audit["actual_reply_bytes"],
        exact_work=audit["exact_work"],
        root_latency_millis=audit["root_latency_millis"],
        workflow_latency_millis=audit["workflow_latency_millis"],
        queue_latency_millis=run["queueDelayMillis"],
        model_millis=run["completedWithMaintenance"]["simulatedMillis"],
        grown_memory_after_drain={
            key: sum(int(cell["memory_metrics"][key])
                     for cell in audit["resources_after_drain"]["rows"])
            for key in ("wasm_memory_size", "stable_memory_size")
        },
        runtime_configurations=audit["runtime_configurations"],
        charge_rule_digests=audit["charge_rule_digests"],
        benchmark_configuration=result["manifest"]["configuration"],
        implementation=result["manifest"]["implementation"],
    )


def compare(control, candidate, comparison_path):
    comparison = load(comparison_path)
    if (comparison["control_artifact_sha256"] != control["installed_wasm"]["sha256"]
            or comparison["candidate_artifact_sha256"] != candidate["installed_wasm"]["sha256"]):
        raise ValueError(f"Mismatched compiled comparison: {comparison_path}")
    checks = dict(
        raw_and_callback_audits_pass=(comparison["status"] == "PASS"),
        exact_work_matches=(candidate["exact_work"] == control["exact_work"]),
        benchmark_configuration_matches=(candidate["benchmark_configuration"]
                                         == control["benchmark_configuration"]),
        implementation_matches=(candidate["implementation"] == control["implementation"]),
        captured_configuration_matches=(candidate["runtime_configurations"]
                                        == control["runtime_configurations"]),
        charge_rules_match=(candidate["charge_rule_digests"] == control["charge_rule_digests"]),
        cycles_reconcile=(candidate["cycle_residual"] == 0),
        errors_zero=(candidate["complete_replicated"]["errors"] == 0),
        instructions_lower=(candidate["complete_replicated"]["instructions"]
                            < control["complete_replicated"]["instructions"]),
        cycles_lower=(candidate["complete_cycles"] < control["complete_cycles"]),
        model_time_no_regression=(candidate["model_millis"] <= control["model_millis"]),
        grown_memory_no_regression=all(candidate["grown_memory_after_drain"][key]
                                       <= control["grown_memory_after_drain"][key]
                                       for key in control["grown_memory_after_drain"]),
        installed_growth_within_two_percent=(candidate["installed_wasm"]["bytes"]
                                             <= control["installed_wasm"]["bytes"] * 1.02),
        raw_growth_within_two_percent=(candidate["raw_wasm"]["bytes"]
                                       <= control["raw_wasm"]["bytes"] * 1.02),
    )
    for key in ("root_latency_millis", "workflow_latency_millis", "queue_latency_millis"):
        checks[key + "_no_regression"] = all(
            value <= control[key][metric] for metric, value in latency(candidate[key]).items())
        checks[key + "_sample_population_matches"] = all(
            candidate[key].get(metric) == control[key].get(metric)
            for metric in ("samples", "total", "retainedExecutions", "totalExecutions"))
    delta_i = candidate["complete_replicated"]["instructions"] - control["complete_replicated"]["instructions"]
    delta_bytes = sum(candidate["request_bytes"].values()) - sum(control["request_bytes"].values())
    same_fixed_components = (
        candidate["complete_replicated"]["executions"] == control["complete_replicated"]["executions"]
        and candidate["request_calls"] == control["request_calls"]
        and candidate["reply_bytes"] == control["reply_bytes"]
        and candidate["cycle_ledger"].get("ic.cycles.ingress.v1")
        == control["cycle_ledger"].get("ic.cycles.ingress.v1"))
    delta_cycles = candidate["complete_cycles"] - control["complete_cycles"]
    checks["variable_cycle_identity_matches_when_applicable"] = (
        not same_fixed_components or delta_cycles == 2 * delta_i + 1000 * delta_bytes)
    return dict(
        comparison=receipt(comparison_path),
        checks=checks,
        failed_checks=[key for key, value in checks.items() if not value],
        performance_gate="PASS" if all(checks.values()) else "REJECT_OR_REVIEW",
        qualification_limit="A performance gate does not replace source, native, lifecycle, callback or compiled-catalog review.",
        instruction_change_percent=percent(candidate["complete_replicated"]["instructions"],
                                           control["complete_replicated"]["instructions"]),
        cycle_change_percent=percent(candidate["complete_cycles"], control["complete_cycles"]),
        fixed_cycle_components_unchanged=same_fixed_components,
        variable_cycle_identity_expected=(2 * delta_i + 1000 * delta_bytes
                                          if same_fixed_components else None),
        measured_cycle_delta=delta_cycles,
        variable_cycle_identity_residual=(delta_cycles - 2 * delta_i - 1000 * delta_bytes
                                          if same_fixed_components else None),
        full_comparison=comparison,
    )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--control", type=Path, required=True)
    parser.add_argument("--candidate", action="append", default=[], metavar="NAME=AUDIT=COMPARISON")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--table", type=Path, required=True)
    args = parser.parse_args()
    control = row("control", args.control)
    candidates = []
    for spec in args.candidate:
        name, audit_path, comparison_path = spec.split("=", 2)
        candidate = row(name, Path(audit_path))
        candidate["selection"] = compare(control, candidate, Path(comparison_path))
        candidates.append(candidate)
    record = dict(scope="Complete replicated population and ordinary maintenance tail; discarded queries remain in the underlying raw audits. Simulated IC time, not mainnet throughput.",
                  control=control, candidates=candidates)
    args.output.write_text(json.dumps(record, indent=2) + "\n")
    lines = ["# Round 4 independent result table", "",
             "All deltas and selection checks use the fresh Round 4 control. Full precision, exact work and individual checks are retained in the adjacent selection JSON.", "",
             "| Lane | Complete I | Included page I | Other I | Cycles | Peer bytes / calls | Model ms | Grown heap B | Installed / raw B |",
             "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
    for value in [control, *candidates]:
        number = lambda n: f"{n:,}"
        totals = value["complete_replicated"]
        peer_bytes = value["request_bytes"].get("reactor_receive", 0)
        peer_calls = value["request_calls"].get("reactor_receive", 0)
        fields = [value["lane"], number(totals["instructions"]), number(totals["pageAccessInstructions"]),
                  number(value["other_instructions"]), number(value["complete_cycles"]),
                  f"{number(peer_bytes)} / {number(peer_calls)}", number(value["model_millis"]),
                  number(value["grown_memory_after_drain"]["wasm_memory_size"]),
                  f"{number(value['installed_wasm']['bytes'])} / {number(value['raw_wasm']['bytes'])}"]
        lines.append("| " + " | ".join(fields) + " |")
    lines += ["", "| Lane | Root p50 / p95 / max ms | Workflow p50 / p95 / max ms | Queue p50 / p95 / max ms | Performance gate |",
              "| --- | ---: | ---: | ---: | --- |"]
    for value in [control, *candidates]:
        cells = [value["lane"]]
        for key in ("root_latency_millis", "workflow_latency_millis", "queue_latency_millis"):
            cells.append(" / ".join(f"{n:,}" for n in latency(value[key]).values()))
        cells.append(value.get("selection", {}).get("performance_gate", "reference"))
        lines.append("| " + " | ".join(cells) + " |")
    lines += ["", "Source, native, compiled catalog and actual IC lifecycle/callback gates remain separate. A passing performance gate alone does not select an implementation.", ""]
    args.table.write_text("\n".join(lines))
    print(json.dumps(dict(output=str(args.output), table=str(args.table),
                          lanes=[dict(lane=value["lane"], gate=value["selection"]["performance_gate"],
                                      failed_checks=value["selection"]["failed_checks"])
                                 for value in candidates])))


if __name__ == "__main__":
    main()
