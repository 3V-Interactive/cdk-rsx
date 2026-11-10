#!/usr/bin/env python3
"""Audit the typed scenario evidence and report complete endpoint counters."""
import argparse
import collections
import gzip
import hashlib
import json
import os
import pathlib
import statistics

parser = argparse.ArgumentParser()
parser.add_argument("archive", type=pathlib.Path)
parser.add_argument("report", type=pathlib.Path)
parser.add_argument("--source-root", type=pathlib.Path,
                    default=pathlib.Path(__file__).resolve().parents[2])
parser.add_argument("--evidence-root", type=pathlib.Path)
args = parser.parse_args()
ROOT = args.source_root.resolve(strict=True)
evidence_root = (args.evidence_root or ROOT).resolve(strict=True)
archive, report = args.archive.resolve(), args.report.resolve()
assert archive.is_relative_to(evidence_root) and report.is_relative_to(evidence_root)
assert not report.exists(), "Refusing to overwrite a dated report"


def load(path):
    return json.loads(path.read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fmt(value):
    return f"{value:,.0f}" if value == int(value) else f"{value:,.2f}"


def table(headers, rows):
    return "| " + " | ".join(headers) + " |\n|" + "---|" * len(headers) + "\n" + "".join(
        "| " + " | ".join(str(v) for v in row) + " |\n" for row in rows
    )


source = load(archive / "source-before.json")
assert source == load(archive / "source-after-build.json") == load(archive / "source-after-run.json")
assert all((ROOT / path).is_file() and sha(ROOT / path) == digest for path, digest in source.items()), \
    "Source changed; audit historical results at their frozen revision"
raw = (archive / "results.json").read_bytes()
data = json.loads(raw)
assert data["status"] == "passed" and data["trials"] > 0
controls = load(archive / "controls.json")
names = [c["name"] for c in controls]
assert len(names) == len(set(names)) == 4
artifact_rows = []
for control in controls:
    original, observed = (archive / control[key] for key in ("original", "wasm"))
    receipt = load(observed.with_suffix(".instructions.json"))
    assert control["target"] == ("wasm32-unknown-unknown" if control["name"] == "upstream-stable" else "wasm64-unknown-unknown")
    assert control["memory64"] == (control["target"] == "wasm64-unknown-unknown") == receipt["memory64"]
    assert receipt["input_sha256"] == sha(original) and receipt["output_sha256"] == sha(observed)
    assert receipt["original_function_bodies_unchanged"] and receipt["import_data_memory_table_custom_sections_unchanged"]
    assert receipt["redirected_exports"] == ["canister_update transfer", "canister_update checkout", "canister_update preview", "canister_update benchmark_warmup"]
    artifact_rows.append([control["name"], "wasm64" if control["memory64"] else "wasm32", fmt(original.stat().st_size), fmt(observed.stat().st_size)])

cases = ["transfer-success", "transfer-duplicate", "transfer-rejected", "checkout-success", "checkout-duplicate", "checkout-rejected", "preview-available", "preview-missing", "mixed-sequence", "transfer-distributed32", "checkout-distributed32", "preview-distributed32"]
cohorts = {(c["control"], c["size"]): c for c in data["cohorts"]}
assert len(cohorts) == len(data["cohorts"]) and set(cohorts) == {(name, size) for name in names for size in data["sizes"]}
groups = {}
counts = collections.Counter()
for (name, size), cohort in cohorts.items():
    control = next(c for c in controls if c["name"] == name)
    assert cohort["target"] == control["target"] and cohort["memory64"] == control["memory64"]
    assert cohort["population_counts"] == [size, size, max(10, size // 10)]
    if size == 100:
        assert cohort["original_observed_outcome_state_identity"] is True
    grouped = collections.defaultdict(list)
    for sample in cohort["samples"]:
        case = sample["case"]
        assert case in cases and sample["operations"] == (32 if case.endswith("distributed32") else 3 if case == "mixed-sequence" else 1)
        before, after = sample["observer_before"], sample["observer_after"]
        assert len(before) == len(after) == 6
        assert after[1] - before[1] == sample["operations"]
        assert after[0] - before[0] == sample["whole_instructions"] > 0
        assert after[4] - before[4] == 1
        assert after[3] - before[3] == after[5] == sample["noop_instructions"] > 0
        if sample["operations"] == 1:
            assert after[2] == sample["whole_instructions"]
        assert len(sample["outcomes"]) == sample["operations"]
        assert int(sample["total_cycles"]) > 0 and int(sample["noop_cycles"]) > 0
        if case.endswith(("duplicate", "rejected")) or case.startswith("preview-"):
            assert sample["inspection_before"] == sample["inspection_after"]
        grouped[case].append(sample)
        counts["intervals"] += 1
        counts["measured_updates"] += sample["operations"]
    assert set(grouped) == set(cases)
    for case, samples in grouped.items():
        assert sorted(s["trial"] for s in samples) == list(range(1, data["trials"] + 1))
        groups[name, size, case] = samples

for size in data["sizes"]:
    for case in cases:
        def business_trace(name):
            return [(s["actions"], s["outcomes"], s["inspection_before"], s["inspection_after"])
                    for s in sorted(groups[name, size, case], key=lambda s: s["trial"])]
        assert all(business_trace(name) == business_trace(names[0]) for name in names[1:]), \
            f"Business outcomes or state differ across controls: {size} {case}"


def mean(name, size, case, key):
    return statistics.mean(int(s[key]) for s in groups[name, size, case])


relative = pathlib.Path(os.path.relpath(archive, report.parent)).as_posix()
measurement_guide = pathlib.Path(os.path.relpath(ROOT / "benches/measurement.md", report.parent)).as_posix()
lines = ["# Typed application endpoint instructions", "",
    "Compiled targets: " + "; ".join(f"{c['name']} `{c['target']}`" for c in controls) + ". Targets are checked against the observed artifact's parsed memory type, not inferred from its label.", "",
    "Primary values are direct IC metered instruction totals after the original synchronous generated endpoint returns: decoding, business validation, collection work, reply and cleanup. The observer adds a small overhead/prepaid block tail; scheduler-only round overhead is outside the counter. These are not body timers or cycle conversions.", "",
    f"Controls use identical typed transfer, checkout and preview methods and shared business rules. Sizes: {', '.join(fmt(n) for n in data['sizes'])}; {data['trials']} trial(s) per case. Each value below is the mean across those trials. A single trial supplies no repeatability evidence; raw per-trial totals and summary min/max are retained.", "",
    "One no-op precedes each measured interval and is never subtracted. The mixed trace contains three separate updates with no intervening observer/state query. Each distributed row contains 32 different endpoint inputs; fixed cases contain one call. Additional trials repeat the same 32-input trace for reproducibility, not new independent inputs. Success, duplicate and rejection paths are separate workloads; rejected calls still count as calls.", ""]
summary = []
for size in data["sizes"]:
    lines += [f"## {size:,} accounts + {size:,} inventory + {max(10, size // 10):,} receipts", "",
        table(["Distributed workload: mean instructions per endpoint"] + names, [[case] + [fmt(mean(name, size, case, "whole_instructions") / 32) for name in names] for case in cases if case.endswith("distributed32")]),
        "One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.", "",
        table(["Scenario (total per interval)"] + names, [[case] + [fmt(mean(name, size, case, "whole_instructions")) for name in names] for case in cases]),
        "The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.", "",
        table(["Mixed trace, instructions per call"] + names, [["Three-call mean"] + [fmt(mean(name, size, "mixed-sequence", "whole_instructions") / 3) for name in names]]), "",
        "### Separate cycle debits", "",
        table(["Scenario (total cycles)"] + names, [[case] + [fmt(mean(name, size, case, "total_cycles")) for name in names] for case in cases]), ""]
    for name in names:
        for case in cases:
            samples = groups[name, size, case]
            totals = [s["whole_instructions"] for s in samples]
            summary.append({"control": name, "size": size, "case": case, "calls": samples[0]["operations"], "trials": len(samples), "whole_mean": statistics.mean(totals), "whole_per_call_mean": statistics.mean(totals)/samples[0]["operations"], "whole_min": min(totals), "whole_max": max(totals), "noop_mean": statistics.mean(s["noop_instructions"] for s in samples)})

memory_rows = []
for size in data["sizes"]:
    for name in names:
        cohort = cohorts[name, size]
        memory = cohort["memory"]
        memory_rows.append([name, fmt(size), "/".join(fmt(n) for n in cohort["population_counts"]), fmt(int(memory["main_bytes"])), fmt(int(memory["stable_bytes"])), fmt(int(memory["configured_wasm_memory_limit_bytes"]))])
lines += ["## Memory, Wasm and no-op controls", "",
    table(["Control", "Size", "Accounts/inventory/receipts", "Main capacity bytes", "Stable capacity bytes", "Configured main limit bytes"], memory_rows), "",
    "Memory figures are committed IC capacities after population, not live payload bytes, host RAM, intra-call peaks or allocator headroom. RSX retained collections use Store-owned native memory; RSX stable uses stable collection storage; RSX heap uses ordinary BTreeMaps in its runtime arena. Upstream uses three stable BTreeMaps through its memory manager. Ordinary heap does not share the durable controls' upgrade guarantee; upgrades are not measured here.", "",
    table(["Control", "Target", "Original Wasm bytes", "Observed Wasm bytes"], artifact_rows), "",
    table(["No-op before transfer-success, instructions"] + names, [[fmt(size)] + [fmt(mean(name, size, "transfer-success", "noop_instructions")) for name in names] for size in data["sizes"]]), "",
    "## Evidence", "",
    f"Audited {counts['intervals']:,} observer intervals and {counts['measured_updates']:,} actual measured updates. Exact observer call/sum deltas passed; duplicate, rejection and preview inspections preserve state. Business outcomes and inspected state match across controls. The runner checks every reply and expected post-state. Original Wasm body/import/data/layout preservation and exact input/output hashes passed for all four controls. No body-timer parity is claimed: these endpoints have no internal profiling timer.", "",
    ("The size-100 controls also passed all twelve scenarios against both original and observed artifacts: actions, outcomes, inspected state and memory matched exactly." if 100 in data["sizes"] else "This focused run omits size 100, so it does not include the original-versus-observed behavioral smoke check."), "",
    f"[Raw results]({relative}/results.json.gz), [summary/min/max]({relative}/summary.json), [audit]({relative}/audit.json), [artifact identities]({relative}/artifacts.json), and [measurement guide]({measurement_guide}). Source fingerprints match before build, after build and after execution. Re-audit historical results using their frozen source revision.", ""]
report.write_text("\n".join(lines))
(archive / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
(archive / "results.json.gz").write_bytes(gzip.compress(raw, compresslevel=9, mtime=0))
(archive / "audit.json").write_text(json.dumps({"status": "passed", "sources": len(source), "artifacts": len(controls), "cohorts": len(cohorts), "counts": dict(counts), "raw_sha256": hashlib.sha256(raw).hexdigest(), "current_sources_exact": True, "observer_deltas_exact": True}, indent=2) + "\n")
print(report)
