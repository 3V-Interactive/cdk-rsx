#!/usr/bin/env python3
"""Verify paired observations, publish flat CSV and exact exclusive phase totals."""
import csv
import json
from pathlib import Path
import statistics
import sys

evidence=Path(sys.argv[1]).resolve()
workers={}
rows=[]
phase_rows=[]
for placement in ("retained","stable"):
    for mode in ("control","profile","trace"):
        worker=json.loads((evidence/f"{mode}-{placement}.json").read_text())
        assert worker["status"]=="complete"
        expected_cases=47 if mode=="trace" else 54
        assert len(worker["samples"])==expected_cases*worker["trials"]
        workers[mode,placement]=worker
        for row in worker["samples"]:
            sample=row["sample"]
            assert row["verified"] and not sample["profile_overflow"] and sample["profile_unfinished_depth"]==0
            if mode!="control":
                operation=next(p for p in sample["operation_phases"] if p["name"]=="Operation")
                assert sum(p["exclusive"] for p in sample["operation_phases"])==operation["inclusive"]
            rows.append(dict(mode=mode,placement=placement,case=row["case"],trial=row["trial"],**{k:sample[k] for k in ("body","operation","warm_read","operations","profile_total","profile_spans","profile_max_depth","profile_buffer_address","profile_buffer_bytes")}))
            for ledger in ("phases","operation_phases"):
                for phase in sample[ledger]:
                    phase_rows.append(dict(mode=mode,placement=placement,case=row["case"],trial=row["trial"],ledger=ledger,**phase))

for placement in ("retained","stable"):
    control,profile=workers["control",placement],workers["profile",placement]
    assert control["population_memory"]==profile["population_memory"]
    assert control["selected_shapes"]==profile["selected_shapes"]
    assert len(control["samples"])==len(profile["samples"])
    for a,b in zip(control["samples"],profile["samples"]):
        for field in ("trial","case","request","memory_after","verified_keys"):
            assert a[field]==b[field],field
        for field in ("operations","checksum","hits","profile_buffer_address","profile_buffer_bytes"):
            assert a["sample"][field]==b["sample"][field],field
    for mode in ("control","profile"):
        groups={}
        for row in workers[mode,placement]["samples"]:
            previous=groups.setdefault(row["case"],row["sample"])
            assert previous==row["sample"],f"nonrepeatable {mode} {placement} {row['case']}"

for name,data in (("measurements.csv",rows),("phase-attribution.csv",phase_rows)):
    with (evidence/name).open("w",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=data[0].keys());writer.writeheader();writer.writerows(data)

groups={}
for row in rows:
    groups.setdefault((row["mode"],row["placement"],row["case"]),[]).append(row)
summaries=[]
for (mode,placement,case),observations in sorted(groups.items()):
    summaries.append(dict(mode=mode,placement=placement,case=case,trials=len(observations),**{field:statistics.median(r[field] for r in observations) for field in ("body","operation","warm_read","operations")}))
audit={"status":"passed","samples":len(rows),"paired_samples":648,"trace_samples":94,"paired_memory_and_output_parity":True,"paired_trials_exactly_repeatable":True,"operation_ledger_reconciles":True,"summaries":summaries}
(evidence/"summary.json").write_text(json.dumps(audit,indent=2)+"\n")
print(f"PASS: {len(rows)} verified samples, paired logical parity, exact trial repeats, operation ledgers reconcile")
