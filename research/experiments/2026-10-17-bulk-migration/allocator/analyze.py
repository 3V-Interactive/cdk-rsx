#!/usr/bin/env python3
"""Compare native backing-access counts; these are not IC instruction counts."""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent
LINE = re.compile(
    r"^group_trim placement=(\w+) case=(\w+) trial=(\d+) budget=(\d+) "
    r"trimmed=(\d+) reserved_before=(\d+) reserved_after=(\d+) "
    r"retained=Counts \{ (.*?) \} stable=Counts \{ (.*?) \}$"
)


def read(name):
    path = ROOT / "evidence" / name
    rows = {}
    for line in path.read_text().splitlines():
        match = LINE.fullmatch(line)
        if match is None:
            continue
        placement, case, trial, budget, trimmed, before, after, retained, stable = match.groups()
        key = placement, case, int(trial)
        assert key not in rows, key
        rows[key] = {
            "placement": placement,
            "case": case,
            "trial": int(trial),
            "budget": int(budget),
            "trimmed": int(trimmed),
            "reserved_before": int(before),
            "reserved_after": int(after),
            "retained": dict((k, int(v)) for k, v in re.findall(r"(\w+): (\d+)", retained)),
            "stable": dict((k, int(v)) for k, v in re.findall(r"(\w+): (\d+)", stable)),
        }
    assert len(rows) == 54, (name, len(rows))
    return rows


baseline = read("baseline-group-tests.log")
candidate = read("candidate-focused-tests.log")
assert baseline.keys() == candidate.keys()
cohorts = []
for key in sorted(baseline):
    old, new = baseline[key], candidate[key]
    for field in ("budget", "trimmed", "reserved_before", "reserved_after"):
        assert old[field] == new[field], (key, field)
    for backing in ("retained", "stable"):
        for field in old[backing]:
            if field in ("reads", "read_bytes"):
                assert new[backing][field] <= old[backing][field], (key, backing, field)
            else:
                assert new[backing][field] == old[backing][field], (key, backing, field)
    if key[2] == 0:
        for trial in (1, 2):
            for run in (baseline, candidate):
                repeated = run[key[0], key[1], trial].copy()
                repeated["trial"] = 0
                assert repeated == run[key], key
        before = sum(old[backing]["reads"] for backing in ("retained", "stable"))
        after = sum(new[backing]["reads"] for backing in ("retained", "stable"))
        cohorts.append({
            "placement": key[0], "case": key[1], "trimmed": old["trimmed"],
            "reads_before": before, "reads_after": after,
            "read_reduction_percent": 100 * (before - after) / before,
            "baseline": old, "candidate": new,
        })

paths = [
    ROOT / "evidence" / name for name in (
        "baseline-group-tests.log", "candidate-focused-tests.log", "candidate-storage-unit.log"
    )
]
summary = {
    "metric": "native Memory backing read/write/lend/grow calls and byte counts, complete trim write scope",
    "baseline_commit": "1eadee26811bbee62521ae24abee52154adda695",
    "candidate_commit": "2de2dea16735e58bab11b83f5da28dfdb8bbb27f",
    "cohorts": len(cohorts), "trials_per_cohort": 3,
    "matched_trials": len(baseline),
    "all_repetitions_exact": True,
    "all_trim_counts_and_reservations_equal": True,
    "all_write_lend_grow_counts_and_bytes_equal": True,
    "regressed_read_calls_or_bytes": 0,
    "evidence_sha256": {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in paths},
    "results": cohorts,
}
(ROOT / "evidence" / "native-comparison.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps({k: v for k, v in summary.items() if k != "results"}, indent=2))
for row in cohorts:
    print(f"{row['placement']:8s} {row['case']:13s} fragments={row['trimmed']:3d} reads={row['reads_before']:4d}->{row['reads_after']:4d} ({row['read_reduction_percent']:.2f}% fewer)")
