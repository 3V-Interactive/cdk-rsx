#!/usr/bin/env python3
"""Summarize matched runtime policies; never combine overlapping reserve counters."""
import hashlib
import json
import os
from pathlib import Path
import statistics
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = Path(os.environ.get("RSX_GROWTH_QUALIFICATION_OUT",
                         ROOT / "research/artifacts/2026-10-17-round8/growth-qualification")).resolve()
CONFIGS = ("none", "100k", "1m")
PLACEMENTS = ("retained", "stable")
SIZES = (100, 10_000, 100_000)
OPERATIONS = ("lookup_hit", "lookup_miss", "put_new", "overwrite", "clear_step1024", "put_directed_split")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def publish(path, value):
    with path.open("x") as stream:
        if isinstance(value, str):
            stream.write(value)
        else:
            json.dump(value, stream, indent=2)
            stream.write("\n")


def memory_columns(memory):
    stats = memory["state"]["stats"]
    return {name: stats[name] for name in (
        "allocated_blocks", "allocated_bytes", "private_slots", "private_slot_bytes",
        "allocation_groups", "group_reserved_bytes", "pool_reserved_bytes",
        "retained_logical_bytes", "stable_logical_bytes")} | {
            name: memory[name] for name in ("wasm_capacity_bytes", "stable_capacity_bytes")}


def row(title, values):
    return "| " + " | ".join([title, *map(str, values)]) + " |"


def main():
    assert OUT.is_relative_to(ROOT / "research/artifacts")
    assert sys.argv[1:] in ([], ["--large"])
    stage = "large" if sys.argv[1:] else "core"
    execution_path = OUT / f"{stage}-execution.json"
    execution = json.loads(execution_path.read_text())
    assert execution["status"] == "complete" and len(execution["workers"]) == 6
    workers = {entry["label"]: entry for entry in execution["workers"]}
    cases, receipts = {}, {}
    expected_count = 9 if stage == "large" else 54
    provenance = None
    for placement in PLACEMENTS:
        for config in CONFIGS:
            label = f"{stage}-{config}-{placement}"
            path = OUT / f"{label}.json"
            report = json.loads(path.read_text())
            assert report["status"] == "complete"
            assert (report["stage"], report["config"], report["placement"]) == (stage, config, placement)
            assert report["expected_len_init"] == {"none": None, "100k": 100_000, "1m": 1_000_000}[config]
            assert report["core_timing_count"] == expected_count
            assert report["interleaved_observation_count"] == (0 if stage == "large" else 11)
            assert report["provenance_checked_before_execution_and_report"] is True
            assert workers[label]["report_sha256"] == digest(path)
            assert workers[label]["status"] == "complete" and workers[label]["temporary_removed"]
            if provenance is None:
                provenance = report["provenance"]
            assert report["provenance"] == provenance, "all configs must share exact compiled inputs and artifacts"
            cases[placement, config] = report
            receipts[path.name] = digest(path)

    for manifest in ("sources", "artifacts"):
        assert json.loads((OUT / f"{manifest}.json").read_text()) == provenance[manifest]
        for relative, expected in provenance[manifest].items():
            assert digest(ROOT / relative) == expected, relative

    sizes = (1_000_000,) if stage == "large" else SIZES
    operations = OPERATIONS[:3] if stage == "large" else OPERATIONS
    timing_rows = []
    for placement in PLACEMENTS:
        for entries in sizes:
            for operation in operations:
                medians, samples = {}, {}
                for config in CONFIGS:
                    report = cases[placement, config]
                    container = report["directed"] if operation == "put_directed_split" else report["ordinary"]
                    selected = [sample for sample in container["timings"]
                                if (sample["operation"], sample["entries"]) == (operation, entries)]
                    assert sorted(sample["trial"] for sample in selected) == [1, 2, 3]
                    samples[config] = [sample["instructions"] for sample in selected]
                    medians[config] = statistics.median(samples[config])
                    assert all(value > 0 for value in samples[config])
                timing_rows.append({"placement": placement, "entries": entries, "operation": operation,
                                    "samples": samples, "median_instructions": medians,
                                    "change_percent": {config: 100 * (medians[config] / medians["none"] - 1)
                                                       for config in CONFIGS[1:]}})

    memory_rows, population_rows, interleaved_rows, lifecycle = [], [], [], []
    for placement in PLACEMENTS:
        for config in CONFIGS:
            report = cases[placement, config]
            for scenario in ("ordinary",) if stage == "large" else ("ordinary", "directed", "interleaved"):
                data = report[scenario]
                for checkpoint in data["checkpoints"]:
                    memory_rows.append({"placement": placement, "config": config, "scenario": scenario,
                                        "entries": checkpoint["entries"], **memory_columns(checkpoint["memory"])})
                    population_rows.append({"placement": placement, "config": config, "scenario": scenario,
                                            "entries": checkpoint["entries"],
                                            "instructions": checkpoint["population_instructions"]})
                assert sum(sample["instructions"] for sample in data["population"]) == data["checkpoints"][-1]["population_instructions"]
            if stage == "core":
                inter = report["interleaved"]
                assert inter["maps"] == 8 and inter["total_entries"] == 100_000 and inter["entries_per_map"] == 12_500
                assert inter["checkpoints"][-1]["map_lengths"] == [12_500] * 8
                assert sorted(sample["kind"] for sample in inter["point_samples"]) == list(range(2, 10))
                assert sorted(sample["trial"] for sample in inter["batch_samples"]) == [1, 2, 3]
                interleaved_rows.append({"placement": placement, "config": config,
                    "population_instructions": inter["checkpoints"][-1]["population_instructions"],
                    "point_instructions_by_map": [sample["instructions"] for sample in inter["point_samples"]],
                    "get32_samples": [sample["instructions"] for sample in inter["batch_samples"]],
                    "get32_median_instructions": statistics.median(sample["instructions"] for sample in inter["batch_samples"])})
                growth = report["directed"]["growth_rollback_keep"]
                assert growth["refill_proof"]["pool_reserved_growth_asserted"] is True
                assert growth["refill_proof"]["accounting"] == "embedded"
                assert growth["refill_proof"]["group_reserved_zero_asserted"] is True
                assert growth["refill_proof"]["hinted_extent_bytes"] == (None if config == "none" else 65_536)
                assert report["ordinary"]["lifecycle"]["setter_changes_no_allocation"] is True
                lifecycle.append({"placement": placement, "config": config,
                    "ordinary": report["ordinary"]["lifecycle"], "directed": growth,
                    "beyond_estimate": report["ordinary"]["beyond_estimate"]})

    # Different saved estimates must not reserve backing eagerly. Compare actual
    # bytes/capacities rather than application policy values or overlapping totals.
    for placement in PLACEMENTS:
        for scenario in ("ordinary",) if stage == "large" else ("ordinary", "interleaved"):
            for entries in (0, 1, 100):
                early = [next(item for item in memory_rows if (item["placement"], item["scenario"], item["entries"], item["config"])
                              == (placement, scenario, entries, config)) for config in CONFIGS]
                comparable = [{key: value for key, value in item.items() if key != "config"} for item in early]
                assert comparable[0] == comparable[1] == comparable[2], f"eager allocation difference: {placement}/{scenario}/{entries}"

    summary = {"status": "complete", "stage": stage, "execution_sha256": digest(execution_path),
        "reports": receipts, "timed_observations": expected_count * 6,
        "interleaved_observations": 0 if stage == "large" else 66,
        "same_artifacts_across_runtime_configs": True, "empty_sparse_allocation_equal": True,
        "accounting": "embedded candidate: pool reserve includes materialized slabs and spare fragments exactly once; group reserve remains zero",
        "timings": timing_rows, "population": population_rows, "memory": memory_rows,
        "interleaved": interleaved_rows, "lifecycle": lifecycle}
    publish(OUT / f"{stage}-summary.json", summary)
    lines = [f"# Growth hints: {stage} companion", "", "All configurations use the same two Wasms. Negative changes mean fewer instructions.", "",
        "Counters cover one ordinary root scope including finalization. These ascending, nonce-varied query workloads are a separate comparison from the shuffled ordinary benchmark suite.", "",
        "| Placement / entries / operation | Default | 100k hint | 1m hint | 100k change | 1m change |",
        "|---|---:|---:|---:|---:|---:|"]
    for item in timing_rows:
        lines.append(row(f"{item['placement']} / {item['entries']:,} / {item['operation']}",
            [*(f"{item['median_instructions'][config]:,.0f}" for config in CONFIGS),
             *(f"{item['change_percent'][config]:+.2f}%" for config in CONFIGS[1:])]))
    lines += ["", "Memory is committed state for all ten attached maps, including inactive empty siblings. Pool reserve includes materialized slabs and spare fragments exactly once; group reserve is zero. Wasm/stable capacities are IC backing capacities, not peak execution memory.", "",
        "| Placement / scenario / entries / hint | Allocated bytes | Pool reserve | Group reserve | Wasm capacity | Stable capacity |",
        "|---|---:|---:|---:|---:|---:|"]
    for item in memory_rows:
        lines.append(row(f"{item['placement']} / {item['scenario']} / {item['entries']:,} / {item['config']}",
                         [f"{item[name]:,}" for name in ("allocated_bytes", "pool_reserved_bytes", "group_reserved_bytes", "wasm_capacity_bytes", "stable_capacity_bytes")]))
    lines += ["", "| Placement / scenario / entries / hint | Cumulative population instructions |", "|---|---:|"]
    for item in population_rows:
        if item["entries"] in (*SIZES, 1_000_000):
            lines.append(row(f"{item['placement']} / {item['scenario']} / {item['entries']:,} / {item['config']}", [f"{item['instructions']:,}"]))
    if interleaved_rows:
        lines += ["", "Interleaving uses eight maps and 100,000 total records (12,500 each). Point samples remain separate per map in JSON; get32 is the median of three calls.", "",
                  "| Placement / hint | Population instructions | get32 instructions |", "|---|---:|---:|"]
        for item in interleaved_rows:
            lines.append(row(f"{item['placement']} / {item['config']}", [f"{item['population_instructions']:,}", f"{item['get32_median_instructions']:,.0f}"]))
    lines += ["", f"Verified {expected_count * 6} {'core' if stage == 'core' else 'large-map'} timing observations" + (" and 66 interleaved observations." if stage == "core" else "."),
              "Empty, one-entry and 100-entry allocations/capacities match across estimates.",
              ("Lifecycle receipts distinguish exact stable-image rollback from retained logical values, counters and capacities. KEEP reopens the same compiled contract; it is not a typed conversion or historical-format migration." if stage == "core" else
               "This separate large-map stage measures population, committed memory, hit/miss queries and one new insertion. Lifecycle and interleaved evidence belongs to the core stage."), ""]
    publish(OUT / f"{stage}-summary.md", "\n".join(lines))


if __name__ == "__main__":
    main()
