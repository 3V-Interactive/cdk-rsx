#!/usr/bin/env python3
"""Check matched pool trials and write a CSV, one row per policy and trial."""

import argparse
import csv
import json
from math import ceil
from pathlib import Path
import sys

from allocators import VECTORS
from pool import schedule


PHASES = ("source", "prove", "upstream_verify", "verify")
POLICIES = ("default", "retain", "compact")


def check(report, proofs):
    rows = report["rows"]
    count = len(rows)
    slots = len(report["cpus"])
    if (report["status"] != "ok" or report["unresolved"] or count == 0
            or not count == report["planned"] == report["offered"] == report["completed"]):
        raise ValueError("partial or failed trial")
    jobs = count // slots
    if report["size"] == "burst":
        jobs = (jobs - 1) // 2
    plan, window = schedule(report["size"], jobs, slots, report["period_ms"])
    if (report["window_us"] != window or report["delivered_in_window"] !=
            sum(row["delivered_us"] <= window for row in rows)):
        raise ValueError("arrival window mismatch")
    previous = 0
    for i, ((arrival, size), row) in enumerate(zip(plan, rows, strict=True)):
        if (i, arrival, size) != (row["index"], row["arrival_us"], row["size"]):
            raise ValueError("mismatched schedule")
        delivery = row["delivered_us"]
        parts = (row["queue_us"], row["service_us"], row["hold_us"])
        if (min(parts) < 0 or delivery < previous or delivery - arrival != row["latency_us"]
                or sum(parts) != row["latency_us"]
                or sum(row[name + "_us"] for name in PHASES) > row["service_us"]):
            raise ValueError("invalid delivery or phase accounting")
        previous = delivery
        key = (report["scheme"], size, 0 if size == 500 else i % 3)
        hashes = (row["raw_sha256"], row["claims_sha256"], row["proof_sha256"])
        if hashes != proofs.setdefault(key, hashes):
            raise ValueError(f"input, claims or proof mismatch for {key}")
        if size == 100 and i % 3 == 0 and hashes != VECTORS[report["scheme"]][3:]:
            raise ValueError("changed N100 reference vector")


def matched(directories):
    trials, proofs, identities = {}, {}, {}
    for directory in directories:
        paths = sorted(directory.glob("*.json"))
        if not paths:
            raise ValueError(f"no trials in {directory}")
        for path in paths:
            report = json.loads(path.read_text())
            check(report, proofs)
            for name in ("worker_sha256", "guest_sha256", "budget_mib", "corpus_sha256", "cpus"):
                scope = {"corpus_sha256": report["scheme"], "cpus": len(report["cpus"])}.get(name)
                if identities.setdefault((name, scope), report[name]) != report[name]:
                    raise ValueError(f"changed {name} in {path}")
            key = directory, report["scheme"], report["size"], report["period_ms"], report["planned"], len(report["cpus"])
            arms = trials.setdefault(key, {})
            if report["policy"] in arms:
                raise ValueError(f"repeated policy in {path}")
            arms[report["policy"]] = report
    for key, arms in trials.items():
        if set(arms) != set(POLICIES):
            raise ValueError(f"incomplete comparison in {key}")
    return [(key[0].name, arms[policy]) for key, arms in trials.items() for policy in POLICIES]


def quantile(rows, phase, percentile):
    values = sorted(row[phase + "_us"] for row in rows)
    return values[ceil(percentile * len(rows) / 100) - 1] / 1000


def summary(directory, report):
    rows = report["rows"]
    window = report["window_us"]
    total = sum(row["size"] for row in rows)
    result = dict(directory=directory, scheme=report["scheme"], cores=8 * len(report["cpus"]),
                  size=report["size"], period_ms=report["period_ms"], policy=report["policy"],
                  offered=report["offered"], in_window=report["delivered_in_window"],
                  completed=report["completed"], unresolved=report["unresolved"],
                  offered_sig_s=round(total * 1e6 / window, 1),
                  delivered_sig_s=round(total * 1e6 / max(window, rows[-1]["delivered_us"]), 1),
                  work_cpu_s=report["work_cpu_s"], minflt=report["work_minflt"])
    for name in ("cold", "drain", "release"):
        result[name + "_ms"] = report[name + "_us"] / 1000
    for name in ("ready", "pre_burst", "peak", "drain", "idle"):
        value = report.get(name + "_rss_kib")
        result[name + "_mib"] = "" if value is None else round(value / 1024, 1)
    for name in ("cgroup_peak", "after_release"):
        result[name + "_mib"] = round(report[name + "_bytes"] / 2**20, 1)
    for name in ("queue", *PHASES, "service", "hold", "latency"):
        for percentile in (50, 95):
            result[f"{name}_p{percentile}_ms"] = quantile(rows, name, percentile)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directories", type=Path, nargs="+")
    summaries = [summary(*trial) for trial in matched(parser.parse_args().directories)]
    writer = csv.DictWriter(sys.stdout, fieldnames=summaries[0].keys())
    writer.writeheader()
    writer.writerows(summaries)


if __name__ == "__main__":
    main()
