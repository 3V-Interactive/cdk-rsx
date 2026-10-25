#!/usr/bin/env python3
"""Compare the bulk-construction candidate with its unchanged canonical baseline."""
from pathlib import Path
import argparse
import hashlib
import json
import sys
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parents[3]
REPORTING = ROOT / "research/experiments/2026-10-17-round8/reporting"
sys.path.insert(0, str(REPORTING))
from matched import calculate, csv_bytes, fixture_sources, memory_comparison, record, require
from suite_adapter import load_selected

KINDS = ("map", "set", "deque", "history-ring", "append-log", "node-store",
         "rtree", "cell", "blob", "radix-map", "hash-map", "hash-set", "bloom-filter")
PROFILE = [(k, p, n) for k in KINDS for p in ("retained", "stable")
           for n in (100, 10000, 100000)]


def flags(path):
    with tarfile.open(path.resolve().parent.parent / "source-inputs.tar.gz", "r:gz") as archive:
        source = archive.extractfile("inputs/_parent/ver1/.cargo/config.toml")
        require(source is not None, "missing archived canonical compiler flags")
        return tomllib.loads(source.read().decode())["target"]["wasm64-unknown-unknown"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline", required=True, type=Path)
    parser.add_argument("--candidate", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    old_raw, old, old_inventory, old_evidence = load_selected(args.baseline, PROFILE, 3)
    new_raw, new, new_inventory, new_evidence = load_selected(args.candidate, PROFILE, 3)
    require(old_inventory == new_inventory and old.keys() == new.keys(), "catalog differs")
    for field in ("metric", "memory_metric", "fixture", "workload"):
        require(old_raw[field] == new_raw[field], "measurement contract differs: " + field)
    for field in ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain"):
        require(old_raw["provenance"][field] == new_raw["provenance"][field],
                "runtime/compiler control differs: " + field)
    require(fixture_sources(old_raw["provenance"]["source_manifest"]) ==
            fixture_sources(new_raw["provenance"]["source_manifest"]),
            "benchmark fixture/runner/protocol/catalog/tooling/lockfile differs")
    require(flags(args.baseline) == flags(args.candidate), "canonical Wasm flags differ")
    summary, tables = calculate(new, old)
    require(summary["cases"] == 2940 and summary["samples"] == 8820, "incomplete full matrix")
    steps, memory_changes = [], []
    memory_counts = {}
    for key, samples in sorted(new.items()):
        before = old[key]
        count = len(samples[0]["steps"])
        require(all(len(s["steps"]) == count for s in before + samples), "step count differs")
        for index in range(count):
            row = dict(zip(("kind", "placement", "size", "operation"), key), step=index)
            for metric in ("instructions", "loop_instructions"):
                a = [s["steps"][index][metric] for s in before]
                b = [s["steps"][index][metric] for s in samples]
                av, bv = sorted(a)[1], sorted(b)[1]
                row.update({"old_" + metric: av, "new_" + metric: bv,
                            "delta_" + metric: bv - av,
                            "percent_" + metric: 100 * (bv - av) / av if av else None,
                            "old_" + metric + "_spread": max(a) - min(a),
                            "new_" + metric + "_spread": max(b) - min(b)})
            steps.append(row)
            for when in ("before", "after"):
                for item in memory_comparison(key, [s["steps"][index] for s in before],
                                              [s["steps"][index] for s in samples], when):
                    memory_counts[item["change"]] = memory_counts.get(item["change"], 0) + 1
                    if item["change"] not in ("unchanged", "unavailable"):
                        memory_changes.append(dict(item, step=index))
    tables["steps.csv"] = steps
    tables["step-memory-changes.csv"] = memory_changes
    summary.update(status="complete", baseline=record(args.baseline), candidate=record(args.candidate),
                   baseline_commit="1eadee26811bbee62521ae24abee52154adda695", scope="Full13 families,100/10000/100000,both placements,3 trials",
                   per_message_steps=len(steps), step_memory=memory_counts,
                   runtime_controls={f: new_raw["provenance"][f] for f in
                       ("runner_sha256", "pocketic_sha256", "pocketic_version", "toolchain")},
                   canonical_wasm_flags=flags(args.candidate),
                   baseline_exact_instruction_repetition=all(len({s[m] for s in values}) == 1
                       for values in old.values() for m in ("instructions", "loop_instructions")),
                   baseline_exact_memory_repetition=all(all(s[f] == values[0][f] for s in values)
                       for values in old.values() for f in ("memory_before", "memory_after")),
                   baseline_exact_step_repetition=all(all(s["steps"] == values[0]["steps"] for s in values)
                       for values in old.values()),
                   baseline_evidence=[record(p) for p in old_evidence],
                   candidate_evidence=[record(p) for p in new_evidence],
                   comparator_inputs=[record(Path(__file__)), record(REPORTING/"matched.py"),
                                      record(REPORTING/"suite_adapter.py")],
                   tables={},
                   memory_scope="Committed message boundaries; no intra-call peak or dirty-page measurement")
    for key in ("baseline_exact_instruction_repetition", "baseline_exact_memory_repetition",
                "baseline_exact_step_repetition", "exact_instruction_repetition",
                "exact_memory_repetition", "exact_step_repetition"):
        require(summary[key], "nonexact repetition: " + key)
    a, b = old_raw["provenance"]["source_manifest"], new_raw["provenance"]["source_manifest"]
    summary["changed_source_inputs"] = [dict(path=p, old_sha256=a.get(p), new_sha256=b.get(p))
        for p in sorted(a.keys() | b.keys()) if a.get(p) != b.get(p)]
    output = args.output.resolve()
    require(output.is_relative_to(ROOT) and not output.exists(), "output must be a new repository directory")
    output.mkdir(parents=True)
    # Complete measured memory remains in the canonical raw/CSV suite. Avoid
    # duplicating every unchanged operation-memory row in this comparison.
    for name in ("instructions.csv", "regressions.csv", "memory-changes.csv",
                 "population-memory.csv", "steps.csv", "step-memory-changes.csv"):
        rows = tables[name]
        if rows:
            encoded = csv_bytes(rows, list(rows[0]))
        else:
            template = tables["instructions.csv"][0] if name == "regressions.csv" else dict(
                tables["operation-memory.csv"][0], **({"step": 0} if name.startswith("step-") else {}))
            encoded = csv_bytes([], list(template))
        (output / name).write_bytes(encoded)
        summary["tables"][name] = dict(rows=len(rows), sha256=hashlib.sha256(encoded).hexdigest())
    (output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps({k: summary[k] for k in ("cases", "samples", "counts", "body_or_inner_regressions", "memory")}))


if __name__ == "__main__":
    main()
