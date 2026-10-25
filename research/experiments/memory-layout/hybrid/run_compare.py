#!/usr/bin/env python3
"""Focused, matched qualification of the common-kernel allocator geometries."""

import argparse
from pathlib import Path
import sys
from time import perf_counter

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "sim"))

from model import Parameters
from run import (COMPARISON_POLICIES, run_comparison, source_receipt,
                 workload_module, write_packet)


def case(family, scenario, label, *, seed=1, offset=4096, overrides=None, capture=False):
    config = {**workload_module(family).scenarios()[scenario], **(overrides or {})}
    return {"family": family, "scenario": scenario, "label": label, "seed": seed,
            "offset": offset, "config": config, "capture": capture}


def current_cases():
    cases = []
    for scenario in ("workflow-turns", "transport-acks", "mixed-batched"):
        for offset in (0, 4096, 61440):
            cases.append(case("rrt", scenario, f"{scenario}-offset-{offset // 1024}k",
                              offset=offset, overrides={"cleanup_batch": 32},
                              capture=scenario == "mixed-batched" and offset == 4096))
    cases.append(case("rrt", "mixed-batched", "mixed-batched-seed-7", seed=7,
                      overrides={"cleanup_batch": 32}))
    return cases


def smoke_cases():
    return [case("rrt", "mixed-batched", "rrt-smoke", capture=True,
                 overrides={"canisters": 2, "workflows": 8, "active_limit": 4,
                            "reducer_records": 32, "local_steps": 2,
                            "steps_per_turn": 16, "cleanup_batch": 32}),
            case("ledger", "ledger-smoke", "ledger-16m-smoke", capture=True,
                 overrides={"commits": 8, "batch_size": 4})]


def ledger_cases():
    cases = []
    for gib in (2, 4):
        for pattern in ("uniform", "hot"):
            for batch in (1, 32):
                scenario = f"ledger-{gib}g-{pattern}-batch{batch}"
                cases.append(case("ledger", scenario, scenario,
                                  capture=gib == 4 and pattern == "hot" and batch == 32))
    scenario = "ledger-2g-uniform-batch32"
    for offset in (0, 61440):
        cases.append(case("ledger", scenario, f"{scenario}-offset-{offset // 1024}k", offset=offset))
    scenario = "ledger-4g-hot-batch32"
    cases.append(case("ledger", scenario, f"{scenario}-seed-7", seed=7))
    return cases


def growth_cases():
    cases = []
    for scenario, pattern in (("ledger-growth", "uniform"), ("ledger-churn", "hot")):
        item = case("ledger", scenario, f"{scenario}-4g-{pattern}", capture=True,
                    overrides={"target_bytes": 4 * 1024**3, "branch_fill": 1,
                               "key_pattern": pattern})
        item["required_work_minimum"] = {"ledger_inserts": 64, "ledger_leaf_splits": 1,
                                         "ledger_internal_splits": 1}
        if scenario == "ledger-churn":
            item["required_work_minimum"]["ledger_deletes"] = 64
        cases.append(item)
    return cases


def overlay_cases():
    return [case("ledger", f"ledger-mixed-{gib}g", f"ledger-overlay-{gib}g-uniform-batch32",
                 overrides={"key_pattern": "uniform"}, capture=True) for gib in (2, 4)]


STAGES = {"smoke": smoke_cases, "current": current_cases, "ledger": ledger_cases,
          "growth": growth_cases, "overlay": overlay_cases}


def all_cases():
    return [item for stage in ("current", "ledger", "growth", "overlay") for item in STAGES[stage]()]


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage", choices=(*STAGES, "all"), default="smoke")
    parser.add_argument("--out", type=Path, help="Evidence prefix; defaults to hybrid/STAGE")
    parser.add_argument("--keep-executions", action="store_true", help="Retain all measured execution rows")
    args = parser.parse_args(argv)
    cases = all_cases() if args.stage == "all" else STAGES[args.stage]()
    extra_sources = [Path(__file__)]
    started, receipt = perf_counter(), source_receipt(extra_sources)
    runs, equivalence = [], []
    for item in cases:
        rows, comparison = run_comparison(item["family"], item["scenario"], item["config"],
            item["seed"], COMPARISON_POLICIES, Parameters(arena_offset=item["offset"]),
            label=item["label"], capture_executions=args.keep_executions or item["capture"])
        for row in rows:
            if row["status"] != "ok":
                continue
            for name, minimum in item.get("required_work_minimum", {}).items():
                observed = row["work"].get(name, 0)
                if observed < minimum:
                    raise RuntimeError(f"degenerate qualification case {item['label']}: "
                                       f"{name}={observed}, expected at least {minimum}")
        runs.extend(rows)
        equivalence.append(comparison)
    passed = write_packet(args.out or HERE / args.stage,
        study="compact metadata, shared small segments and dense tree pools",
        runs=runs, equivalence=equivalence, receipt=receipt,
        command=[sys.executable, *sys.argv], seconds=perf_counter() - started,
        extra_sources=extra_sources, metadata={"stage": args.stage, "case_plan": cases,
            "controls": "dense/segmented/hybrid use the same compact metadata kernel",
            "selection": "per-case charge/memory/tail comparisons; no weighted family aggregate"})
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
