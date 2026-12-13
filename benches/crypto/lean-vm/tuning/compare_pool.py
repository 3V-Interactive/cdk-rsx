#!/usr/bin/env python3
"""Check matched pool trials and write a CSV, one row per policy and trial."""

import argparse
import csv
import json
from hashlib import file_digest, sha256
from math import ceil, isfinite
from pathlib import Path
import re
import sys

from allocators import VECTORS
from pool import SCHEMES, schedule
import pool_rate


PHASES = ("source", "prove", "upstream_verify", "verify")
POLICIES = ("default", "retain", "compact")


def check(report, proofs):
    rows = report["rows"]
    count = len(rows)
    slots = len(report["cpus"])
    if (report["status"] != "ok" or report["unresolved"] or count == 0
            or not report.get("clean_shutdown", True) or report.get("timeouts", 0)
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


IDENTITY = (
    "scheme", "size", "policy", "rate", "groups", "seconds", "period_ms", "window_us",
    "processes", "threads", "cpus", "budget_mib", "swap_max_bytes", "guest_sha256", "bursts",
    "corpus_sha256", "corpus_records", "offset", "next_offset", "warmup",
)
OUTPUT = ("raw_sha256", "claims_sha256", "proof_sha256", "claim_bytes", "proof_bytes",
          "cycles", "memory", "heights")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def unsigned(value):
    return type(value) is int and value >= 0


def is_digest(value):
    return isinstance(value, str) and re.fullmatch("[0-9a-f]{64}", value) is not None


def check_output(row, n, proofs, corpus, seen):
    require(all(is_digest(row[k]) for k in OUTPUT[:3]), "invalid digest")
    require(row["claim_bytes"] == 17 + 72 * n and 512 <= row["proof_bytes"] <= 384 * 1024
            and row["proof_bytes"] % 8 == 0, "invalid response lengths")
    require(row["cycles"] > 0 and row["memory"] > 0 and len(row["heights"]) == 6
            and all(unsigned(h) for h in row["heights"]), "missing execution shape")
    require(all(unsigned(row[k + "_us"]) for k in PHASES)
            and sum(row[k + "_us"] for k in PHASES) <= row["service_us"], "invalid phase accounting")
    key = corpus, row["offset"], n
    output = tuple(row[k] for k in OUTPUT)
    require(proofs.setdefault(key, output) == output, f"input, claims, proof or layout mismatch for {key}")
    require(row["raw_sha256"] not in seen, "repeated input group")
    seen.add(row["raw_sha256"])


def check_rate(r, worker, proofs):
    """Validate one receipt and compare every deterministic output to the same input slice."""
    rows, warm = r["rows"], r["warmup_rows"]
    require(is_digest(worker) and r["worker_sha256"] == worker, "worker pin mismatch")
    require(is_digest(r["guest_sha256"]) and is_digest(r["corpus_sha256"]), "invalid guest or corpus pin")
    require(r["scheme"] in SCHEMES and r["policy"] in POLICIES and r["period_ms"] is None,
            "unexpected scheme, policy or period")
    require(r["status"] == "ok" and r["clean_shutdown"] is True and r["timeouts"] == r["unresolved"] == 0
            and 0 < len(rows) == r["completed"] == r["planned"] == r["offered"], "partial or failed trial")
    require(r["budget_mib"] == 10240 and r["swap_max_bytes"] == 0, "unexpected limits")
    require(all(unsigned(r[key]) for key in (
        "cold_us", "warmup_us", "release_us", "ready_rss_kib", "warmup_rss_kib", "peak_rss_kib",
        "drain_rss_kib", "idle_rss_kib", "cgroup_peak_bytes", "drain_bytes", "idle_bytes",
        "after_release_bytes", "work_minflt",
    )), "invalid setup, memory or release accounting")
    p, t = r["processes"], r["threads"]
    cpus = [cpu for group in r["cpus"] for cpu in group]
    require(p == len(r["cpus"]) == len(r["setup"]) > 0 and 1 <= t <= 32
            and all(len(group) == t for group in r["cpus"]) and all(map(unsigned, cpus))
            and cpus == sorted(set(cpus)), "invalid CPU placement")
    require(unsigned(r["offset"]) and len(warm) == r["warmup"] and (not warm or len(warm) >= p),
            "invalid offset or warmup")
    bursts = r.get("bursts", 1)
    plan, window = pool_rate.schedule(r["size"], r["rate"], p, r["groups"], r["seconds"], bursts)
    require(window == r["window_us"] and len(plan) == len(rows), "wrong schedule length")
    if bursts > 1:
        width = len(plan) // bursts
        require(len(r["burst_samples"]) == bursts, "missing burst observations")
        for i, sample in enumerate(r["burst_samples"], 1):
            require(sample["delivered_us"] == rows[i * width - 1]["delivered_us"]
                    and unsigned(sample["outstanding"]) and sample["outstanding"] <= len(rows) - i * width
                    and unsigned(sample["rss_kib"]) and unsigned(sample["charged_bytes"]),
                    "invalid burst boundary")
    offset, seen = r["offset"], set()
    for i, row in enumerate(warm):
        n = plan[0][1]
        require((row["index"], row["slot"], row["offset"], row["size"]) == (i, i % p, offset, n),
                "incorrect warmup sequence")
        check_output(row, n, proofs, r["corpus_sha256"], seen)
        offset += n

    free = [0] * p
    previous = formed = total = 0
    for i, ((due, n), row) in enumerate(zip(plan, rows, strict=True)):
        require((row["index"], row["arrival_us"], row["size"], row["offset"]) == (i, due, n, offset),
                "changed group sequence")
        check_output(row, n, proofs, r["corpus_sha256"], seen)
        first_due = total * 1_000_000 // r["rate"]
        first, full = row["first_us"], row["formed_us"]
        begin = due + row["queue_us"]
        finish = begin + row["service_us"]
        delivery, slot = row["delivered_us"], row["slot"]
        require(first >= max(formed, first_due) and max(first, due) <= full <= begin
                and row["formation_us"] == full - first and (n != 1 or full == first)
                and max(first - first_due, full - due) <= row["arrival_lag_max_us"] <= full - first_due,
                "invalid measured formation")
        require(unsigned(slot) and slot < p and free[slot] <= begin
                and max(previous, finish) <= delivery and delivery - finish == row["hold_us"]
                and delivery - due == row["latency_us"] and delivery - first == row["first_latency_us"],
                "invalid dispatch or ordered delivery")
        previous, formed, free[slot] = delivery, full, finish
        total += n
        offset += n

    require(offset == r["next_offset"] <= r["corpus_records"] and total == r["arrived"],
            "incomplete signed slice")
    require(r["scheduled_in_window"] == sum(due <= window for due, _ in plan)
            and r["formed_in_window"] == sum(row["formed_us"] <= window for row in rows)
            and r["delivered_in_window"] == sum(row["delivered_us"] <= window for row in rows)
            and r["delivered_sig_in_window"] == sum(row["size"] for row in rows if row["delivered_us"] <= window)
            and r["drain_us"] == max(0, previous - window), "inconsistent cutoff or drain")
    complete = sum(row["size"] for row in rows if row["formed_us"] <= window)
    partial = next((row["size"] for row in rows if row["first_us"] <= window < row["formed_us"]), 0)
    require(complete + bool(partial) <= r["arrived_in_window"] <= complete + max(0, partial - 1),
            "inconsistent record arrivals at cutoff")
    for source, field in (("group_cpu_s", "group_cpu_ms_per_sig"), ("work_cpu_s", "worker_cpu_ms_per_sig")):
        require(isfinite(r[source]) and r[source] >= 0 and r[field] == r[source] * 1000 / total,
                "inconsistent CPU accounting")
    require((r["queue_bins"], r["queue_trend"]) == pool_rate.queue_profile(rows, window),
            "inconsistent queue samples or trend")
    return seen


def recheck_corpus(report, corpora, identities):
    """Replay the signed bytes behind receipts, including setup groups, across trial boundaries."""
    path = corpora.get(report["corpus_sha256"])
    require(path is not None, "missing or changed signed corpus")
    scheme = report["scheme"]
    stride = SCHEMES[scheme][1]
    require(path.stat().st_size == report["corpus_records"] * stride, "changed signed file length")
    with path.open("rb") as source:
        for row in report["warmup_rows"] + report["rows"]:
            source.seek(row["offset"] * stride)
            data = pool_rate.read_exact(source, stride * row["size"])
            require(sha256(data).hexdigest() == row["raw_sha256"], "signed group mismatch")
            pairs = []
            for start in range(0, len(data), stride):
                pair = data[start:start + 72]
                pairs.append(pair)
                identity = pair[:36] + data[start + 72:start + 76] if scheme == "xmss" else pair
                require(identity not in identities, "repeated XMSS leaf or stateless claim across trials")
                identities.add(identity)
            entries = len(pairs).to_bytes(8, "little") + b"".join(sorted(pairs))
            claims = entries + bytes(8) if scheme == "xmss" else bytes(8) + entries
            require(sha256(claims + bytes(1)).hexdigest() == row["claims_sha256"],
                    "claim set differs from signed records")


def paired(arms, disjoint=False, files=()):
    """Match filenames across arms, including the complete set of trials."""
    require(len({label for label, _, _ in arms}) == len(arms), "duplicate arm label")
    require(len({Path(directory).resolve() for _, _, directory in arms}) == len(arms), "duplicate directory")
    corpora = {}
    for path in files:
        with path.open("rb") as source:
            stamp = file_digest(source, "sha256").hexdigest()
        require(stamp not in corpora, "duplicate signed corpus")
        corpora[stamp] = path
    trials, pins, proofs = {}, {}, {}
    guest = None
    for label, worker, directory in arms:
        files = {path.name: path for path in Path(directory).glob("*.json")}
        require(files and (not trials or files.keys() == trials.keys()), f"unmatched trial files in {directory}")
        trials = files
        ranges, inputs, identities_seen = {}, set(), set()
        for name, path in sorted(files.items()):
            try:
                r = json.loads(path.read_text())
                r.setdefault("bursts", 1)
                seen = check_rate(r, worker, proofs)
                if guest is None:
                    guest = r["guest_sha256"]
                require(guest == r["guest_sha256"], "changed guest")
                identities = pins.setdefault(name, {})
                for key in IDENTITY:
                    require(identities.setdefault(key, r[key]) == r[key], f"changed {key}")
                if disjoint:
                    prior = ranges.setdefault(r["corpus_sha256"], [])
                    require(all(b <= r["offset"] or r["next_offset"] <= a for a, b in prior)
                            and inputs.isdisjoint(seen), "overlapping trial inputs")
                    prior.append((r["offset"], r["next_offset"]))
                    inputs.update(seen)
                    if corpora:
                        recheck_corpus(r, corpora, identities_seen)
                yield dict(arm=label, trial=name, worker_sha256=worker, **summary(Path(directory).name, r))
            except (KeyError, TypeError, ValueError, IndexError) as error:
                raise ValueError(f"{path}: {error}") from error


def quantile(rows, phase, percentile):
    values = sorted(row[phase + "_us"] for row in rows)
    return values[ceil(percentile * len(rows) / 100) - 1] / 1000


def summary(directory, report):
    rows = report["rows"]
    window = report["window_us"]
    total = sum(row["size"] for row in rows)
    result = dict(directory=directory, scheme=report["scheme"], cores=sum(map(len, report["cpus"])),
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
    phases = ("queue", *PHASES, "service", "hold", "latency")
    rate_mode = "rate" in report
    if rate_mode:
        phases += ("formation", "first_latency", "arrival_lag_max")
        bins = report["queue_bins"]
        for field in ("processes", "threads", "warmup", "offset", "next_offset", "timeouts",
                      "setup_cpu_s", "warmup_cpu_s", "group_cpu_s", "group_cpu_ms_per_sig",
                      "worker_cpu_ms_per_sig", "arrived_in_window", "scheduled_in_window",
                      "formed_in_window", "delivered_sig_in_window"):
            result[field] = report[field]
        samples = report.get("burst_samples", [])
        clear = [sample for sample in samples if sample["outstanding"] == 0]
        result.update(
            bursts=report.get("bursts", 1) if report["size"] == "burst" else 0,
            clear_burst_boundaries=len(clear),
            burst_rss_change_mib=((clear[-1]["rss_kib"] - clear[0]["rss_kib"]) / 1024
                                  if len(clear) >= 2 else ""),
            offered_sig_s=report["rate"], signatures=total, warmup_ms=report["warmup_us"] / 1000,
            window_ms=window / 1000, cutoff_sig_s=report["delivered_sig_in_window"] * 1e6 / window,
            proof_bytes=sum(row["proof_bytes"] for row in rows),
            claim_bytes=sum(row["claim_bytes"] for row in rows),
            drain_charged_mib=round(report["drain_bytes"] / 2**20, 1),
            idle_charged_mib=round(report["idle_bytes"] / 2**20, 1),
            queue_depth_at_cutoff=bins[-1]["end_depth"], queue_age_at_cutoff_ms=bins[-1]["end_age_us"] / 1000,
            queue_depth_max=max(b["max_depth"] for b in bins),
            queue_age_max_ms=max(b["max_age_us"] for b in bins) / 1000,
            **report["queue_trend"],
        )
    for name in phases:
        for percentile in ((50, 95, 99, 100) if rate_mode else (50, 95)):
            suffix = "max" if percentile == 100 else f"p{percentile}"
            label = "arrival_lag" if name == "arrival_lag_max" else name
            result[f"{label}_{suffix}_ms"] = quantile(rows, name, percentile)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directories", type=Path, nargs="*", help="legacy policy matrices")
    parser.add_argument("--arm", action="append", nargs=3, metavar=("LABEL", "WORKER_SHA256", "DIRECTORY"),
                        help="rate trials, matched by JSON filename across arms")
    parser.add_argument("--disjoint", action="store_true", help="require independent slices within each arm")
    parser.add_argument("--corpus", action="append", type=Path, default=[],
                        help="with --disjoint, replay one or more original signed files and check every leaf")
    args = parser.parse_args()
    if args.corpus and not args.disjoint:
        parser.error("--corpus requires --disjoint")
    if bool(args.arm) == bool(args.directories) or (args.disjoint and not args.arm):
        parser.error("use --arm for rate trials or positional directories for a legacy matrix")
    try:
        if args.arm:
            summaries = list(paired(args.arm, args.disjoint, args.corpus))
        else:
            summaries = [summary(*trial) for trial in matched(args.directories)]
    except (ValueError, KeyError, TypeError, OSError) as error:
        parser.error(str(error))
    writer = csv.DictWriter(sys.stdout, fieldnames=summaries[0].keys())
    writer.writeheader()
    writer.writerows(summaries)


if __name__ == "__main__":
    main()
