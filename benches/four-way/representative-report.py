"""Independent trace/input/observer audit and explicit whole-vs-body summaries."""
import hashlib
import math
import statistics

SEEDS = ["243f6a8885a308d3", "13198a2e03707344", "a4093822299f31d0"]
CASES = ["seeded-hits", "seeded-misses", "seeded-replacements", "seeded-insertions"]
MASK = (1 << 64) - 1


def digest(keys):
    return hashlib.sha256(b"".join(k.to_bytes(8, "little") for k in keys)).hexdigest()


def ranks(size, seed):
    state = int(seed, 16)
    values = list(range(size))
    out = []
    while len(out) < 1024:
        for i in range(size - 1, 0, -1):
            state = (state + 0x9e3779b97f4a7c15) & MASK
            n = state
            n = ((n ^ (n >> 30)) * 0xbf58476d1ce4e5b9) & MASK
            n = ((n ^ (n >> 27)) * 0x94d049bb133111eb) & MASK
            n ^= n >> 31
            j = n % (i + 1)
            values[i], values[j] = values[j], values[i]
        out.extend(values[:1024 - len(out)])
    return out


def audit_and_report(cohorts, controls, labels):
    sizes = sorted({size for _, size in cohorts})
    expected = {(size, seed): ranks(size, seed) for size in sizes for seed in SEEDS}
    grouped = {}
    total_calls = 0
    for (control, size), cohort in cohorts.items():
        data = cohort["representative_traces"]
        assert data["status"] == "passed" and data["seeds"] == SEEDS
        assert data["population_count"] == size and data["requested_samples_per_trace"] == 1024
        traces = {(t["case"], t["seed"]): t for t in data["traces"]}
        assert len(traces) == len(data["traces"]) == 12
        for case in CASES:
            for seed in SEEDS:
                t = traces[case, seed]
                n = min(size, 1024) if case == "seeded-insertions" else 1024
                keys = [2 * rank + int(case in ("seeded-misses", "seeded-insertions")) for rank in expected[size, seed][:n]]
                assert [c["key"] for c in t["calls"]] == keys
                assert [c["call"] for c in t["calls"]] == list(range(1, n + 1))
                assert t["key_sha256_le_u64"] == digest(keys)
                assert t["sample_count"] == n and t["unique_keys"] == len(set(keys)) == min(size, n)
                assert t["upper_edge_keys"] == sum(k > 2 * (size - 1) for k in keys)
                assert t["initial_entries"] == t["memory_before"]["state"]["length"] == size
                assert t["final_entries"] == t["memory_after"]["state"]["length"] == size + (n if case == "seeded-insertions" else 0)
                if case in ("seeded-hits", "seeded-misses"):
                    assert t["memory_before"] == t["memory_after"]
                for call in t["calls"]:
                    found = int(case != "seeded-misses")
                    assert call["sample"]["outcome"] == {"operations": 1, "found": found, "checksum": ((call["key"] * 17 + 23) & MASK) if found else 0}
                    # Even Get measures the empty conditional/counter interval;
                    # a nonzero duration does not mean warmup lookups executed.
                    assert 0 <= call["sample"]["warmup"] <= call["sample"]["body"]
                    assert 0 <= call["sample"]["hot"] <= call["sample"]["body"]
                o = t["whole_instructions"]
                a, b = o["before"], o["after"]
                assert b[1] - a[1] == o["measure_calls"] == n
                assert b[0] - a[0] == o["measure_total"] > 0
                assert b[2] == o["measure_last"] > 0
                assert b[4] - a[4] == o["noop_calls"] == 1
                assert b[3] - a[3] == b[5] == o["noop_total"] > 0
                assert o["measure_total"] >= sum(c["sample"]["body"] for c in t["calls"])
                assert int(t["cycle_balance_before"]) - int(t["cycle_balance_after"]) == int(t["observed_cycle_debit"]) > 0
                grouped[control, size, case, seed] = t
                total_calls += n
    for size in sizes:
        assert len({cohorts[c, size]["representative_traces"]["population_key_sha256_le_u64"] for c in controls}) == 1

    def fmt(n):
        return f"{n:,.2f}" if n != int(n) else f"{n:,}"

    def table(headers, rows):
        return "| " + " | ".join(headers) + " |\n|" + "---|" * len(headers) + "\n" + "".join("| " + " | ".join(map(str, row)) + " |\n" for row in rows)

    summaries = []
    lines = ["## Representative input traces: primary whole-endpoint averages", "",
        "Each cell is the summed complete generated-endpoint instructions divided by the actual number of separate calls, across three different seeded traces. These are input-coverage samples, not three repeat trials of one key. Every trace starts from the same committed population, receives one separate no-op, then runs without queries, snapshots, status calls or warmups between updates.", "",
        "Hits, misses and same-value replacements use 1,024 calls per seed. New insertions use min(population, 1,024) distinct absent odd keys spread across the existing even-key ranks, including at most one key just above the maximum. At size 100 this is 99 interior insertions plus one upper-edge insertion, ending at 200 entries; at size 100,000 the trace ends at 101,024. Small maps cycle shuffled permutations for reads/replacements, so 1,024 calls do not imply 1,024 unique keys.", "",
        "Replacement writes the existing deterministic value again; this is not a changed-value update. Three trace seeds share one fixed population insertion history. They do not establish all workload distributions or population histories. The endpoint remains the normal vector-bearing Request API, not a scalar get endpoint.", ""]
    for size in sizes:
        rows = []
        body_rows = []
        for case in CASES:
            averages = []
            for control, label in zip(controls, labels):
                traces = [grouped[control, size, case, seed] for seed in SEEDS]
                count = sum(t["sample_count"] for t in traces)
                total = sum(t["whole_instructions"]["measure_total"] for t in traces)
                bodies = sorted(c["sample"]["body"] for t in traces for c in t["calls"])
                summary = {"control": control, "size": size, "case": case, "seeds": SEEDS, "calls": count,
                    "calls_per_seed": [t["sample_count"] for t in traces], "unique_keys_per_seed": [t["unique_keys"] for t in traces],
                    "key_digests": [t["key_sha256_le_u64"] for t in traces], "initial_entries": size,
                    "final_entries_per_seed": [t["final_entries"] for t in traces], "upper_edge_keys_per_seed": [t["upper_edge_keys"] for t in traces],
                    "whole_instructions_total": total, "whole_instructions_per_call": total / count,
                    "whole_per_call_by_seed": [t["whole_instructions"]["measure_total"] / t["sample_count"] for t in traces],
                    "body_mean": statistics.mean(bodies), "body_median": statistics.median(bodies),
                    "body_p95_nearest_rank": bodies[math.ceil(len(bodies) * .95) - 1], "body_max": max(bodies),
                    "cycles_total": str(sum(int(t["observed_cycle_debit"]) for t in traces))}
                summaries.append(summary)
                averages.append(fmt(total / count))
                body_rows.append([label, case, fmt(summary["body_mean"]), fmt(summary["body_median"]), fmt(summary["body_p95_nearest_rank"]), fmt(summary["body_max"])])
            calls_per_seed = min(size, 1024) if case == "seeded-insertions" else 1024
            rows.append([f"{case} ({calls_per_seed:,} calls/seed)"] + averages)
        lines += [f"### {size:,} initial entries: instructions per complete call", "", table(["Trace"] + labels, rows), "",
            "Body-only distribution below is profiling evidence. Whole-endpoint median/p95/max are **unavailable**: the observer records totals outside the trace, without querying between calls or adding a guest-memory log. Whole averages above include runtime/transport costs that these body percentiles omit.", "",
            table(["Control", "Trace", "Body mean", "Body median", "Body p95", "Body max"], body_rows), ""]
    lines += [f"All {total_calls:,} representative calls passed exact per-call outcomes and final cardinality checks. The runner then verified every original row and every selected key. Seeds, ordered little-endian-u64 key digests, initial/final population, memory and raw component samples are retained. These new workloads run only in the observer phase; original function bytes are preserved, but no duplicate uninstrumented trace or body-parity claim is made for them.", ""]
    return "\n".join(lines), summaries, {"seeds": SEEDS, "traces": len(grouped), "measured_calls": total_calls, "matched_seeded_inputs": True, "exact_observer_deltas": True, "whole_percentiles_available": False}
