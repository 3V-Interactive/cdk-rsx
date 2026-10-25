#!/usr/bin/env python3
"""Render mutation gates and the rank diagnostic against the accepted Deque Wasms."""
import collections
import argparse
import hashlib
import importlib.util
import json
import statistics
from pathlib import Path

ROOT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("tables", ROOT / "render-tables.py")
tables = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tables)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--gates", type=Path, default=ROOT / "mutation-gates/results.json")
    parser.add_argument("--ranks", type=Path, default=ROOT / "cold-sequence-reads/active-results.json")
    parser.add_argument("--collections", type=Path, default=ROOT / "collections.json")
    parser.add_argument("--after-label", default="final")
    parser.add_argument("--rank-phase", default="pilot")
    parser.add_argument("--out", type=Path, default=ROOT / "gate-and-rank-tables.md")
    parser.add_argument("--json", type=Path, default=ROOT / "gate-and-rank-comparison.json")
    args = parser.parse_args()
    gates_path, ranks_path, collections_path = args.gates, args.ranks, args.collections
    gates = json.loads(gates_path.read_text())
    ranks = json.loads(ranks_path.read_text())
    final = json.loads(collections_path.read_text())
    assert gates["status"] == ranks["status"] == final["status"] == "complete"
    assert gates["trials"] == final["trials"] == 3
    assert ranks["trials"] == 1
    selected_ranks = [row for row in ranks["samples"] if row["phase"] in ("baseline", args.rank_phase)]
    assert len(selected_ranks) == 128
    final_artifacts = final["artifacts"]
    for item in ranks["artifacts"]:
        if item["phase"] == args.rank_phase:
            expected = final_artifacts["deque-" + item["placement"]]
            assert item["sha256"] == expected["sha256"], (item, expected)

    pieces = ["# Allocation-boundary and read-position diagnostics"]
    discovered = len(gates["cases"]) - 2
    discovered_word = {6: "Six", 8: "Eight"}.get(discovered, str(discovered))
    if "discovery_horizon" in gates:
        discovery_description = f"bounded {gates['discovery_horizon']}-step search"
    else:
        probe_counts = {
            (item["kind"], item["pop"]): {len(other["probes"]) for other in gates["discovery"] if (other["kind"], other["pop"]) == (item["kind"], item["pop"])}
            for item in gates["discovery"]
        }
        assert all(len(counts) == 1 for counts in probe_counts.values())
        map_probes = next(iter(probe_counts["Map", False]))
        push_probes = next(iter(probe_counts["QueueDeque", False]))
        pop_probes = next(iter(probe_counts["QueueDeque", True]))
        discovery_description = f"bounded search ({map_probes} Map insertion probes, {push_probes} sequence-push probes and {pop_probes} pop probes per binary; the {gates['max_sequence_push_discovery_horizon']:,}-push ceiling was not reached)"
    measured_sequence = [row for row in gates["samples"] if row["label"].startswith(args.after_label + "-") and row["case"].startswith("sequence-")]
    grew = any(row["counter_deltas"]["allocated_block_bytes"] > 0 for row in measured_sequence)
    if grew:
        growth_note = "The final sequence cases include positive net physical allocated-space growth. Net counters identify committed space changes, not the number of allocator actions or private structural events. Native pool tests separately qualify allocator correctness."
        capacity_grew = any(int(row["after"][key]) > int(row["before"][key]) for row in measured_sequence for key in ("wasm_capacity_bytes", "stable_capacity_bytes"))
        if not capacity_grew:
            growth_note += " No measured sequence case increased IC memory capacity; this does not qualify an IC `memory.grow` worst case."
    else:
        growth_note = "The bounded sequence discovery found only unchanged net live allocation in the final Store. It did not observe new pool backing or high-water growth, so these single-operation cases do not qualify a fresh slab allocation or an IC `memory.grow` worst case. Large builds cross allocation boundaries in aggregate; native pool tests separately qualify allocator correctness."
    pieces += ["## Same logical mutation gates on both Stores", f"{discovered_word} cases are the union of logical prefixes discovered within the {discovery_description} across the compared binaries; two additional cases explicitly test rotation and reuse after draining. Every binary replays every case. Body values are medians of three restored trials. Byte changes are net physical allocated-space changes, not allocator traffic or proof of a private B-tree split. A zero change may include slot allocation/reuse or equal allocation/free totals. Queue shares the Deque FIFO engine; roots contain both the Map and sequence.", growth_note]
    groups = collections.defaultdict(list)
    for sample in gates["samples"]:
        groups[sample["label"], sample["case"]].append(sample)
    assert all(sorted(row["trial"] for row in group) == [1, 2, 3] for group in groups.values())
    rows, data = [], []
    for case in gates["cases"]:
        record = [case["kind"], case["name"]]
        counts = set()
        for placement in ("retained", "stable"):
            before = groups["baseline-" + placement, case["name"]]
            after = groups[args.after_label + "-" + placement, case["name"]]
            counts.update((row["before"]["state"]["len"], row["after"]["state"]["len"]) for row in before + after)
            a, b = [statistics.median(row["sample"]["body"] for row in values) for values in (before, after)]
            record.append(tables.change(a, b))
            deltas = [statistics.median(row["counter_deltas"]["allocated_block_bytes"] for row in values) for values in (before, after)]
            record.append(f"{deltas[0]:+,} / {deltas[1]:+,}")
            data.append({"case":case, "placement":placement, "body_before":a, "body_after":b, "body_change_percent":(b/a-1)*100, "net_physical_allocated_bytes_before":deltas[0], "net_physical_allocated_bytes_after":deltas[1]})
        assert len(counts) == 1, (case, counts)
        start, end = counts.pop()
        record.insert(2, f"{start:,} → {end:,}")
        rows.append(record)
    pieces.append(tables.table(["Structure", "Logical case", "Length before → after", "Retained body before → after", "Retained net bytes: before / after", "Stable body before → after", "Stable net bytes: before / after"], rows))

    pieces += ["## Single indexed reads across 16 positions", "This is a separate exploratory distribution: one call per position, restored from the same populated snapshot, with no per-index warmup. It does not establish repeat-trial variance or cold CPU/OS caches. Original phase labels are preserved in the raw data; the selected candidate Wasm hashes are checked against the accepted final collection cohort. Each complete returned value and unchanged length/allocation are verified. Means and absolute medians describe distributions; median paired changes describe matched locations and can hide redistribution when used alone."]
    rows = []
    rank_data = []
    for size in (10000, 100000):
        for placement in ("retained", "stable"):
            index = {(s["phase"],s["index"]):s for s in ranks["samples"] if s["size"] == size and s["placement"] == placement}
            points = sorted(i for phase,i in index if phase == "baseline")
            assert len(points) == 16
            a = [index["baseline",i]["instructions"] for i in points]
            b = [index[args.rank_phase,i]["instructions"] for i in points]
            for i in points:
                assert index["baseline",i]["request_candid_sha256"] == index[args.rank_phase,i]["request_candid_sha256"]
            changes = [(new/old-1)*100 for old,new in zip(a,b)]
            worst = max(range(16),key=lambda n:changes[n])
            rows.append([placement,tables.number(size),tables.change(statistics.mean(a),statistics.mean(b),1),f"{statistics.median(a):,.1f} → {statistics.median(b):,.1f}",f"{statistics.median(changes):+.2f}%",f"{min(changes):+.2f}% … {max(changes):+.2f}%",f"{points[worst]:,}: {a[worst]:,} → {b[worst]:,}"])
            rank_data.append({"placement":placement,"size":size,"before_mean":statistics.mean(a),"after_mean":statistics.mean(b),"before_median":statistics.median(a),"after_median":statistics.median(b),"median_paired_percent_change":statistics.median(changes),"minimum_paired_percent_change":min(changes),"maximum_paired_percent_change":max(changes),"points":[{"index":i,"body_before":old,"body_after":new,"change_percent":c} for i,old,new,c in zip(points,a,b,changes)]})
    pieces.append(tables.table(["Placement", "Size", "Mean body before → after", "Median body before → after", "Median paired change", "Paired change range", "Worst sampled index: before → after"], rows))
    output, summary = args.out, args.json
    assert not output.exists(), output
    assert not summary.exists(), summary
    output.write_text("\n\n".join(pieces)+"\n")
    summary.write_text(json.dumps({"inputs":{str(path):hashlib.sha256(path.read_bytes()).hexdigest() for path in (gates_path,ranks_path,collections_path)},"gates":data,"rank_distribution":rank_data},indent=2)+"\n")
    print(output)


if __name__ == "__main__":
    main()
