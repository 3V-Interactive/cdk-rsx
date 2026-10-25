#!/usr/bin/env python3
"""Render measured four-way results; accepts plain or deterministic-gzip JSON."""
import gzip
import json
import os
import statistics
import sys
from pathlib import Path

NAMES = {
    "rsx-retained": "RSX retained",
    "rsx-stable": "RSX stable",
    "rsx-heap": "RSX heap",
    "upstream-stable": "Upstream stable",
    "upstream-heap": "Upstream heap (aux.)",
}


def read(path):
    if path.exists():
        return json.loads(path.read_text())
    return json.loads(gzip.decompress(Path(str(path) + ".gz").read_bytes()))


def stats(values):
    values = [int(v) for v in values]
    return {"mean": statistics.mean(values), "min": min(values),
            "max": max(values), "samples": len(values)}


def fmt(value):
    return f"{value:,.1f}" if value != int(value) else f"{value:,}"


def main():
    archive = Path(sys.argv[1]).resolve()
    output = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else archive / "report.md"
    assert not output.exists(), "Refusing to overwrite an existing report"
    data = read(archive / "results.json")
    assert data["status"] == "passed"
    artifacts = read(archive / "artifacts.json")
    cohorts = {(c["size"], c["control"]): c for c in data["cohorts"]}
    controls = [k for k in NAMES if any(name == k for _, name in cohorts)]
    summary = {"sizes": data["sizes"], "trials": data["trials"],
               "cohorts": [], "diagnostics": [], "upgrades": []}
    lines = ["# Map comparison: retained, stable, heap and upstream IC CDK", ""]

    def paragraph(text):
        lines.extend([text, ""])

    def table(headers, rows):
        lines.append("| " + " | ".join(headers) + " |")
        lines.append("| " + " | ".join("---" for _ in headers) + " |")
        lines.extend("| " + " | ".join(map(str, row)) + " |" for row in rows)
        lines.append("")

    def link(path):
        return os.path.relpath(path, output.parent)

    artifact_targets = {a["target"].removesuffix("-unknown-unknown") for name, a in artifacts.items() if name.startswith("rsx-")}
    assert artifact_targets == {"wasm64"}
    rsx_target = "wasm64"
    paragraph("Measured with PocketIC 16, pinned nightly-2026-10-15, u64 keys and "
              "u64 values. Exact SDK, fixture and runner inputs are pinned in the "
              "source inventories. The upstream control uses unmodified ic-cdk 0.20.3 and "
              "ic-stable-structures 0.7.2. The auxiliary upstream heap isolates "
              "some runtime/target differences. It is not an additional persistence system.")
    paragraph("Collections are populated in earlier committed updates, in the same "
              "shuffled order and batches of at most 1,024. Each isolated sample or "
              "sequence restores populated state and executes one untimed no-op update; "
              "the cycle baseline follows it. No warmups intervene within 32 separate "
              "measured calls. Read benchmarks execute as updates. A first hit means "
              "the first collection lookup of that measured message, not a proven "
              "cold replica or physical-RAM measurement.")
    paragraph("Normal rows use the shared benchmark `Request { kind, operation, "
              "keys: Vec<u64>, repeat }` API. Body instructions start after argument "
              "handling; whole-call cycles include the endpoint transport and runtime. "
              "These are not universal costs for a scalar `get(u64)` endpoint. RSX "
              f"is {rsx_target}; upstream is wasm32 because its released stable-memory "
              "implementation selects the IC backend on wasm32. In this pinned IC "
              "configuration wasm64 variable instruction pricing is twice wasm32; "
              "do not divide whole-call costs by two, since fixed fees also contribute.")
    paragraph(f"Ordinary cases have {data['trials']} replay trials per size/control. "
              "All 32 calls contribute to sequence means. Population is one recorded "
              "construction per size/control. Tables show arithmetic means; exact "
              "samples, ranges and receipts remain in the evidence.")

    for size in sorted(data["sizes"], reverse=True):
        paragraph(f"## {size:,} entries: ordinary operation-body instructions")
        cases = list(dict.fromkeys(s["case"] for s in cohorts[size, controls[0]]["samples"]))
        records = {}
        for control in controls:
            cohort = cohorts[size, control]
            record = {"control": control, "size": size, "cases": {}, "sequences": {}}
            for case in cases:
                samples = [s for s in cohort["samples"] if s["case"] == case]
                record["cases"][case] = {
                    "body": stats(s["sample"]["body"] for s in samples),
                    "hot": stats(s["sample"]["hot"] for s in samples),
                    "cycles": stats(s["observed_cycle_debit"] for s in samples),
                    "operations": samples[0]["sample"]["outcome"]["operations"],
                }
            for sequence in dict.fromkeys(s["case"] for s in cohort["consecutive_samples"]):
                calls = [call for s in cohort["consecutive_samples"] if s["case"] == sequence
                         for call in s["calls"]]
                record["sequences"][sequence] = {
                    "body": stats(c["sample"]["body"] for c in calls),
                    "cycles": stats(c["observed_cycle_debit"] for c in calls),
                }
            record["population"] = {k: v for k, v in cohort["population"].items()
                                    if k in ("body", "hot", "observed_cycle_debit")}
            record["memory"] = {"empty": cohort["empty_memory"], "populated": cohort["populated_memory"]}
            records[control] = record
            summary["cohorts"].append(record)
        headers = ["Operation (total per call)"] + [NAMES[c] for c in controls]
        for metric, title in [("body", None), ("cycles", f"## {size:,} entries: whole-call cycles")]:
            if title:
                paragraph(title)
            table(headers, [[case] + [fmt(records[c]["cases"][case][metric]["mean"])
                                     for c in controls] for case in cases])
        paragraph("`point-get-32` loops through ordinary point lookups in one scope; "
                  "`GetBatch` and warm cases use the admitted reader where available. "
                  "Warm-case body/cycle totals include their preparatory lookup pass. "
                  "`scan` consumes every value; it is linear full-map iteration. "
                  "`insert-one` adds an interior gap key to the populated map; "
                  "`insert-128` adds 128 new upper-range keys. `replace-one` writes "
                  "the existing deterministic value to an existing key.")
        paragraph(f"## {size:,} entries: 32 separate calls, mean per call")
        sequence_rows = []
        for sequence in records[controls[0]]["sequences"]:
            for metric in ("body", "cycles"):
                sequence_rows.append([sequence, metric] + [
                    fmt(records[c]["sequences"][sequence][metric]["mean"]) for c in controls])
        table(["Trace", "Metric"] + [NAMES[c] for c in controls], sequence_rows)
        paragraph(f"## {size:,} entries: warmed inner lookup, instructions per lookup")
        table(["Loop"] + [NAMES[c] for c in controls], [
            [case] + [fmt(records[c]["cases"][case]["hot"]["mean"] /
                          records[c]["cases"][case]["operations"]) for c in controls]
            for case in cases if case.startswith("warm-")])

    paragraph("## Population and memory")
    rows = []
    for record in summary["cohorts"]:
        p = record["population"]
        rows.append([NAMES[record["control"]], fmt(record["size"]), fmt(p["body"]),
                     fmt(int(p["observed_cycle_debit"])), fmt(p["body"] / record["size"])])
    table(["Control", "Records", "Population body instructions", "Population cycles",
           "Body instructions/record"], rows)
    rows = []
    for record in summary["cohorts"]:
        name = record["control"]
        artifact = artifacts[(name if name.startswith("rsx") else "upstream") + "-v1"]
        empty, populated = record["memory"]["empty"], record["memory"]["populated"]
        rows.append([NAMES[name], fmt(record["size"]), fmt(artifact["bytes"]),
                     fmt(int(populated["main_bytes"])), fmt(int(populated["stable_bytes"])),
                     fmt(int(populated["main_bytes"]) - int(empty["main_bytes"])),
                     fmt(int(populated["stable_bytes"]) - int(empty["stable_bytes"]))])
    table(["Control", "Records", "Wasm bytes", "Main capacity bytes", "Stable capacity bytes",
           "Main growth from empty", "Stable growth from empty"], rows)
    paragraph("Capacity is committed Wasm/stable memory, not live payload bytes, "
              "physical host RAM or migration peak. RSX reserves its runtime zone "
              "below the retained arena; the recorded artifact profile identifies its "
              "runtime capacity. Architectural main-memory limits are 6 GiB "
              "for wasm64 and 4 GiB for wasm32; the configured default limit is "
              "recorded separately in lifecycle receipts. Stable memory's platform "
              "ceiling is 500 GiB. The auxiliary upstream heap artifact also creates "
              "an empty stable map at initialization; its stable-capacity counter "
              "does not measure heap allocations.")

    paragraph("## Fixed-stack transport diagnostic: 32 separate calls")
    paragraph("These deliberately bypass the ordinary argument decoder/executor "
              "using a fixed 15-byte request and 33-byte reply. They isolate a "
              "different entry path and must not replace normal endpoint results "
              "or be treated as a bound on scalar public-call cost.")
    diagnostic_rows = []
    upgrade_rows = []
    for supplemental in data["supplemental"]:
        name = supplemental["control"]
        raw = supplemental["raw"]
        for pattern in ("same", "near", "far"):
            calls = [c for s in raw["sequences"] if s["pattern"] == pattern for c in s["calls"]]
            row = {"control": name, "trace": pattern, "size": raw["size"],
                   "body": stats(c["body"] for c in calls),
                   "cycles": stats(c["observed_cycle_debit"] for c in calls)}
            summary["diagnostics"].append(row)
            diagnostic_rows.append([NAMES[name], pattern, fmt(row["body"]["mean"]),
                                    fmt(row["cycles"]["mean"])])
        upgrade = supplemental["upgrades"]
        for transition in ("V1-to-identical-V1", "V1-to-business-V2", "V2-to-identical-V2"):
            runs = [r for t in upgrade["trials"] for r in t["upgrades"] if r["transition"] == transition]
            row = {"control": name, "transition": transition, "size": upgrade["size"],
                   "durable": upgrade["durable"],
                   "cycles": stats(r["observed_upgrade_cycle_debit"] for r in runs),
                   "first_body": stats(r["first_lookup"]["sample"]["body"] for r in runs),
                   "first_cycles": stats(r["first_lookup"]["observed_cycle_debit"] for r in runs)}
            summary["upgrades"].append(row)
            upgrade_rows.append([NAMES[name], transition, fmt(row["cycles"]["mean"]),
                                 fmt(row["first_body"]["mean"]), fmt(row["first_cycles"]["mean"]),
                                 "preserved hit" if row["durable"] else "empty-map miss; data reset"])
    table(["Control", "Trace", "Mean body instructions", "Mean whole-call cycles"], diagnostic_rows)
    paragraph("## Actual upgrades and the first post-upgrade lookup")
    paragraph("Each upgrade starts with the requested population plus two latest-value "
              "sentinels. Heap is repopulated before every repeated upgrade. RSX uses "
              "KEEP; upstream uses ordinary upgrade and reopens its stable-map header. "
              "The first measured lookup checks a newly saved sentinel after only the "
              "required no-op, before verification touches the data. Durable controls "
              "must then pass full population, latest-value and fresh insert/delete "
              "checks. Heap reset is expected, not durable preservation. These are "
              "compatible-code upgrades, not value-schema rebuilds. Full upgrade "
              "cycles include module deployment traffic, compilation accounting and "
              "lifecycle execution. Repeated-Wasm compilation discounts can depend "
              "on prior execution history; identical bytes alone do not establish "
              "an identical compilation charge. Hook intervals in "
              "raw receipts do not represent the full upgrade instruction count.")
    table(["Control", "Upgrade", "Upgrade cycles", "First lookup body instructions",
           "First lookup cycles", "Result"], upgrade_rows)
    upgrades = {(u["control"], u["transition"]): u for u in summary["upgrades"]}
    repeated_full_charge = any(
        upgrades[c, "V2-to-identical-V2"]["cycles"]["mean"] ==
        upgrades[c, "V1-to-business-V2"]["cycles"]["mean"]
        for c in controls if c.endswith("heap"))
    if repeated_full_charge:
        paragraph("Some heap controls' repeated V2 upgrades have the same observed debit "
                  "as their first V2 upgrade. This alone does not identify the compilation "
                  "charge or prove a checkpoint occurred; code-history and round timing "
                  "require a separate source-backed audit. Do not attribute this equality "
                  "to memory preservation.")
    evidence = archive / ("results.json" if (archive / "results.json").exists() else "results.json.gz")
    paragraph(f"Evidence: [all samples]({link(evidence)}), "
              f"[derived summary]({link(archive / 'summary.json')}), "
              f"[artifact identities]({link(archive / 'artifacts.json')}), "
              f"[build lineage]({link(archive / 'build-lineage.json')}). "
              "Historical results from the earlier multi-collection fixture are not "
              "mixed into these matched tables.")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines))
    (archive / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(output)


if __name__ == "__main__":
    main()
