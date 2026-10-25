#!/usr/bin/env python3
"""Compare the current allocator geometries on identical synthetic heap traces."""

import argparse
from collections import defaultdict
from datetime import datetime, timezone
from dataclasses import asdict
from hashlib import sha256
from importlib import import_module
import csv
import io
import json
from pathlib import Path
import platform
import subprocess
import sys
from time import perf_counter

from model import ModelError, Parameters, percentile, replay
from policies import POLICIES

FAMILIES = {"rrt": "workloads", "ledger": "ledger"}
COMPARISON_POLICIES = ("dense", "segmented", "hybrid")
IDENTITY_FIELDS = ("trace_digest", "logical_final_state_digest", "events",
                   "measured_events", "work", "measured_work")


def source_receipt(extra_sources=()):
    directory = Path(__file__).resolve().parent
    paths = [*directory.glob("*.py"), *(Path(p).resolve() for p in extra_sources)]
    hashes = {str(path.relative_to(directory.parent)) if path.is_relative_to(directory.parent)
              else str(path): sha256(path.read_bytes()).hexdigest()
              for path in sorted(set(paths))}
    try:
        commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=directory, text=True).strip()
    except (OSError, subprocess.CalledProcessError):
        commit = None
    return {"git_commit": commit, "python": sys.version,
            "platform": platform.platform(), "source_sha256": hashes}


def workload_module(family):
    return import_module(FAMILIES[family])


def distribution(records):
    fields = {
        "charge": [r["modeled_heap_page_charge"] for r in records],
        "access64": [r["pages"]["65536"]["access"] for r in records],
        "dirty64": [r["pages"]["65536"]["dirty"] for r in records],
    }
    return {"executions": len(records), **{
        field: {"total": sum(values), "mean": sum(values) / len(values) if values else 0,
                "p50": percentile(values, .50), "p95": percentile(values, .95),
                "max": max(values, default=0)}
        for field, values in fields.items()}}


def execution_statistics(records):
    phases = defaultdict(list)
    for record in records:
        phases[record["phase"]].append(record)
    return {"all": distribution(records),
            "phases": {phase: distribution(rows) for phase, rows in sorted(phases.items())}}


def run_comparison(family, scenario, config, seed, policies, parameters, *,
                   capture_executions=False, label=None):
    """Materialize one trace and assert complete logical equivalence across policies.

    A replay rejection is retained and makes the comparison incomplete. It never
    receives a zero charge or an apparently favorable relative score.
    """
    module = workload_module(family)
    trace = list(module.events(config, seed))
    expected = module.expected_work(config)
    scope = module.describe(config) if family == "ledger" else {
        "kind": "RRT-shaped synthetic workflow/transport/reducer trace",
        "physical_boundaries": "fixed offered work; no instruction-budget feedback",
        "setup": "unmeasured population; retained and transient arenas remain separate",
    }
    group, identity = [], None
    for policy in policies:
        started = perf_counter()
        row = {"family": family, "scenario": scenario, "case": label or scenario,
               "config": config, "seed": seed, "policy": policy,
               "workload_scope": scope, "expected_work": expected}
        try:
            result = replay(trace, policy, parameters, capture_executions=True)
        except ModelError as error:
            row.update(status="replay_error", error=str(error), parameters=asdict(parameters))
        else:
            observed = {name: result["work"].get(name, 0) for name in expected}
            if observed != expected:
                raise RuntimeError(f"independent work mismatch: {family}/{scenario}, seed={seed}, {policy}: "
                                   f"expected={expected}, observed={observed}")
            current = {key: result[key] for key in IDENTITY_FIELDS}
            if identity is None:
                identity = current
            elif current != identity:
                raise RuntimeError(f"policy logical mismatch: {family}/{scenario}, seed={seed}, {policy}")
            statistics = execution_statistics(result["executions"])
            if statistics["all"]["charge"]["total"] != result["summary"]["modeled_heap_page_charge"]:
                raise RuntimeError("execution statistics disagree with the replay total")
            if not capture_executions:
                result["executions"] = []
            row.update(result)
            row.update(status="ok", execution_statistics=statistics)
        row["seconds"] = perf_counter() - started
        group.append(row)
        if row["status"] == "ok":
            summary = row["summary"]
            print(f"{family}/{label or scenario} seed={seed} offset={parameters.arena_offset} {policy}: "
                  f"charge={summary['modeled_heap_page_charge']} "
                  f"reserved={summary['memory']['reserved_capacity_bytes']} {row['seconds']:.3f}s", flush=True)
        else:
            print(f"{family}/{label or scenario} {policy}: REPLAY ERROR: {row['error']}", flush=True)

    for row in group:
        for reference in ("dense", "segmented"):
            control = next((r for r in group if r["policy"] == reference and r["status"] == "ok"), None)
            denominator = control["summary"]["modeled_heap_page_charge"] if control else None
            row[f"relative_page_charge_to_{reference}"] = (
                row["summary"]["modeled_heap_page_charge"] / denominator
                if row["status"] == "ok" and denominator else None)
    comparison = {"family": family, "scenario": scenario, "case": label or scenario,
                  "seed": seed, "arena_offset": parameters.arena_offset,
                  "policies": list(policies), "expected_work": expected,
                  "successful_policies": [r["policy"] for r in group if r["status"] == "ok"],
                  "complete": all(r["status"] == "ok" for r in group),
                  "equivalent_successes": identity is not None,
                  "identity": identity}
    return group, comparison


def numeric_fields(value, prefix):
    result = {}
    for name, item in sorted(value.items()):
        key = f"{prefix}_{name}"
        if isinstance(item, dict):
            result.update(numeric_fields(item, key))
        elif type(item) in (int, float, bool):
            result[key] = item
    return result


def flat_row(row):
    flat = {name: row[name] for name in ("family", "scenario", "case", "seed", "policy", "status")}
    flat.update(arena_offset=row["parameters"]["arena_offset"],
                python_seconds=round(row["seconds"], 6),
                relative_page_charge_to_dense=row["relative_page_charge_to_dense"],
                relative_page_charge_to_segmented=row["relative_page_charge_to_segmented"])
    flat.update({f"config_{name}": value for name, value in sorted(row["config"].items())
                 if type(value) in (str, int, float, bool)})
    flat.update(numeric_fields(row["workload_scope"], "scope"))
    if row["status"] != "ok":
        return {**flat, "error": row["error"]}
    flat.update({name: row[name] for name in ("trace_digest", "logical_final_state_digest", "payload_placement_digest")})
    summary = row["summary"]
    flat.update(modeled_heap_page_charge=summary["modeled_heap_page_charge"],
                measured_executions=summary["executions"], setup_executions=summary["setup_executions"])
    flat.update(numeric_fields(row["execution_statistics"]["all"], "execution"))
    flat.update(numeric_fields(summary["pages"], "pages"))
    flat.update(numeric_fields(summary["memory"], "memory"))
    flat.update(numeric_fields(summary["counters"], "allocator"))
    flat.update(numeric_fields(summary["setup_counters"], "setup"))
    flat.update(numeric_fields(row["measured_work"], "work"))
    return flat


def write_packet(out, *, study, runs, equivalence, receipt, command, seconds,
                 extra_sources=(), metadata=None):
    end = source_receipt(extra_sources)
    if end["source_sha256"] != receipt["source_sha256"]:
        raise RuntimeError("simulator source changed during qualification; retry with frozen sources")
    passed = bool(equivalence) and all(c["complete"] and c["equivalent_successes"] for c in equivalence)
    packet = {"study": study, "format_version": 1,
              "created_utc": datetime.now(timezone.utc).isoformat(),
              "receipt": receipt, "source_unchanged": True, "command": command,
              "seconds": seconds, "passed": passed,
              "metric": "synthetic heap access+dirty page surcharge; not total instructions or throughput",
              "metadata": metadata or {}, "equivalence": equivalence, "runs": runs}
    out = Path(out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.with_suffix(".json").write_text(json.dumps(packet, separators=(",", ":"), sort_keys=True) + "\n")
    rows = [flat_row(row) for row in runs]
    fields = list(dict.fromkeys(key for row in rows for key in row))
    buffer = io.StringIO()
    writer = csv.DictWriter(buffer, fieldnames=fields)
    writer.writeheader()
    writer.writerows(rows)
    out.with_suffix(".csv").write_text(buffer.getvalue())
    print(f"wrote {len(runs)} replays; passed={passed}; {out}.json/.csv", flush=True)
    return passed


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--family", choices=FAMILIES, default="rrt")
    parser.add_argument("--scenarios", nargs="+", help="Names from the selected family's --list output")
    parser.add_argument("--seeds", nargs="+", type=int, default=[1])
    parser.add_argument("--policies", nargs="+", choices=COMPARISON_POLICIES, default=list(COMPARISON_POLICIES))
    parser.add_argument("--arena-offsets", nargs="+", type=int, default=[4096])
    parser.add_argument("--initialization", choices=("all", "none"), default="all",
                        help="Initialize logical payloads, or pay only explicit payload writes and allocator metadata")
    parser.add_argument("--set", action="append", default=[], metavar="KEY=JSON",
                        help="Common workload configuration override")
    parser.add_argument("--out", type=Path, help="Output prefix for JSON/CSV evidence")
    parser.add_argument("--label", default="compact metadata and allocator geometry")
    parser.add_argument("--keep-executions", action="store_true", help="Retain measured execution rows, in addition to distributions")
    parser.add_argument("--list", action="store_true")
    args = parser.parse_args(argv)
    module = workload_module(args.family)
    available = module.scenarios()
    if args.list:
        print(json.dumps({"family": args.family, "scenarios": available,
                          "policies": {name: POLICIES[name].description for name in COMPARISON_POLICIES}}, indent=2))
        return 0
    if not args.out:
        parser.error("--out is required unless --list is used")
    selected = args.scenarios or list(available)
    unknown = set(selected) - set(available)
    if unknown:
        parser.error(f"unknown {args.family} scenarios: {sorted(unknown)}")
    overrides = {}
    for expression in args.set:
        name, separator, value = expression.partition("=")
        if not name or not separator:
            parser.error("--set requires KEY=JSON")
        try:
            overrides[name] = json.loads(value)
        except json.JSONDecodeError as error:
            parser.error(f"invalid --set JSON: {error}")
    started, receipt = perf_counter(), source_receipt()
    runs, equivalence = [], []
    for scenario in selected:
        config = {**available[scenario], **overrides}
        for seed in args.seeds:
            for offset in args.arena_offsets:
                rows, comparison = run_comparison(args.family, scenario, config, seed, args.policies,
                    Parameters(arena_offset=offset, initialization=args.initialization), capture_executions=args.keep_executions)
                runs.extend(rows)
                equivalence.append(comparison)
    passed = write_packet(args.out, study=args.label, runs=runs, equivalence=equivalence,
        receipt=receipt, command=[sys.executable, *sys.argv], seconds=perf_counter() - started)
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
