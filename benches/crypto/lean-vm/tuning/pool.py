#!/usr/bin/env python3
"""One fixed-arrival native leanVM pool trial. Run in a fresh Linux memory cgroup."""

import argparse
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
from contextlib import ExitStack
from hashlib import sha256
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time

import pool_rate

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "fixture"))
from worker import SCHEMES, prove, worker_environment


def now():
    return time.monotonic_ns() // 1000


def digest(data):
    return sha256(data).hexdigest()


def schedule(size, jobs, processes, period_ms):
    """Absolute offsets from readiness. Delays never move subsequent offers."""
    n = jobs * processes
    sizes = [32] * n + [500] * processes + [32] * n if size == "burst" else [int(size)] * n
    offsets = [i * period_ms * 1000 // processes for i in range(len(sizes) + 1)]
    return list(zip(offsets[:-1], sizes, strict=True)), offsets[-1]


def windows(corpus, scheme, plan):
    stride = SCHEMES[scheme][1]
    with corpus.open("rb") as source:
        data = source.read(500 * stride + 1)
    if len(data) != 500 * stride:
        raise ValueError("need exactly 500 signed records")
    batches = {}
    for _, size in plan:
        if size not in batches:
            width = size * stride
            batches[size] = [data[i * width:(i + 1) * width] for i in range(min(3, 500 // size))]
    return digest(data), batches


def placement(processes=None, threads=None):
    cpus = sorted(os.sched_getaffinity(0))
    cores = set()
    for cpu in cpus:
        topology = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology")
        cores.add((topology / "thread_siblings_list").read_text().strip())
    if processes is not None:
        if (processes < 1 or not 1 <= threads <= 32 or processes * threads != len(cpus)
                or len(cpus) != len(cores)):
            raise ValueError("pin one distinct physical core per thread across all processes")
        return [cpus[i:i + threads] for i in range(0, len(cpus), threads)]
    if len(cpus) not in (8, 16, 32) or len(cores) != len(cpus):
        raise ValueError("pin to exactly 8, 16 or 32 distinct physical cores with taskset")
    return [cpus[i:i + 8] for i in range(0, len(cpus), 8)]


def memory_group(budget_mib, fixed_rate=False):
    path = next(line[3:] for line in Path("/proc/self/cgroup").read_text().splitlines()
                if line.startswith("0::"))
    group = Path("/sys/fs/cgroup") / path.lstrip("/")
    if (group / "memory.max").read_text().strip() != str(budget_mib * 2**20):
        raise ValueError("launch in a fresh scope with matching MemoryMax")
    if fixed_rate and (budget_mib != 10240 or (group / "memory.swap.max").read_text().strip() != "0"):
        raise ValueError("rate trials require 10 GiB MemoryMax and MemorySwapMax=0")
    return group


def group_cpu(group):
    return int(dict(line.split() for line in (group / "cpu.stat").read_text().splitlines())["usage_usec"])


def stats(workers):
    rss, cpu, faults = 0, 0, 0
    for worker in workers:
        # /proc/pid/stat after the command. minflt, utime+stime and rss
        # are fields 10, 14+15 and 24. All include all process threads.
        fields = Path(f"/proc/{worker.pid}/stat").read_text().rsplit(")", 1)[1].split()
        rss += int(fields[21])
        cpu += int(fields[11]) + int(fields[12])
        faults += int(fields[7])
    return rss * os.sysconf("SC_PAGE_SIZE") // 1024, cpu / os.sysconf("SC_CLK_TCK"), faults


def timing(worker, *names):
    text, _, heights = worker.stderr.readline(2048).decode("ascii").partition(" heights=")
    line = text.split()
    values = dict(token.split("=", 1) for token in line if "=" in token)
    result = {name: int(values[name]) for name in names}
    if "cycles" in names:
        result["heights"] = json.loads(heights)
    return result


def start(args, cpus):
    command = ["taskset", "-c", ",".join(map(str, cpus)), args.fixture.resolve(),
               "--prover", "fast", "--guest", args.guest]
    if args.policy == "compact":
        command.append("--low-memory")
    command.extend(["--worker-indexed", str(len(cpus))])
    return subprocess.Popen(command, env=worker_environment(args.policy == "retain"),
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def ready(worker, cpus, compact):
    banner = f"prover=experimental workers={len(cpus)} low_memory={str(compact).lower()}\n"
    if worker.stderr.readline(256) != banner.encode():
        raise ValueError("unexpected worker configuration")
    info = timing(worker, "guest_us")
    info.update(timing(worker, "prepare_us", "setup_us"))
    tasks = Path(f"/proc/{worker.pid}/task")
    if any(os.sched_getaffinity(int(t.name)) != set(cpus) for t in tasks.iterdir()):
        raise ValueError("worker affinity mismatch")
    return info


def execute(worker, scheme, records, epoch):
    start_us = now() - epoch
    reply = prove(worker, scheme, records)
    finish_us = now() - epoch
    if reply is None:
        raise ValueError("rejected input")
    phases = timing(worker, "source_us")
    phases.update(timing(worker, "n", "children", "prove_us", "upstream_verify_us", "verify_us",
                         "claim_bytes", "proof_bytes", "cycles", "memory"))
    if (phases.pop("n") != len(records) // SCHEMES[scheme][1] or phases.pop("children") != 0
            or phases["claim_bytes"] != len(reply[0]) or phases["proof_bytes"] != len(reply[1])):
        raise ValueError("timing record does not match the proof")
    return start_us, finish_us, phases, reply


def checked_bytes(records, reply):
    claims, proof = reply
    return dict(raw_sha256=digest(records), claims_sha256=digest(claims), proof_sha256=digest(proof))


def warmup(workers, arrivals, report, executor):
    # Round-robin waves ensure every process receives cold work.
    start_us = now()
    size = arrivals.warm_size
    for base in range(0, report["warmup"], len(workers)):
        wave = []
        for slot, worker in enumerate(workers[:report["warmup"] - base]):
            records = pool_rate.read_exact(arrivals.source, size * arrivals.stride)
            future = executor.submit(execute, worker, report["scheme"], records, start_us)
            wave.append((future, records))
        for slot, (future, records) in enumerate(wave):
            begin, end, phases, reply = future.result(timeout=600)
            index = base + slot
            report["warmup_rows"].append(dict(index=index, size=size, slot=slot, service_us=end - begin,
                                              offset=report["offset"] + index * size,
                                              **phases, **checked_bytes(records, reply)))
    report["warmup_us"] = now() - start_us


def drive(workers, plan, batches, report, executor, group=None):
    # No producer backpressure. A bounded list represents all offers, even
    # when no process is free. Only real, independently checked replies can
    # enter the ordered sink, which consumes and hashes the complete bytes.
    idle = list(range(len(workers)))
    busy, buffered = {}, {}
    dispatch = 0
    rows = report["rows"]
    metered = isinstance(batches, pool_rate.Arrivals)
    deadline = 600_000_000 + (max(report["window_us"], plan[-1][0]) if metered else 0)
    burst_width = len(plan) // report["bursts"] if report.get("bursts", 1) > 1 else 0
    epoch = now()
    sample_at = epoch
    while len(rows) < len(plan):
        current = now()
        next_us = None
        if metered:
            next_us = batches.advance(current - epoch, lambda: now() - epoch)
        else:
            while (report["offered"] < len(plan)
                   and plan[report["offered"]][0] <= current - epoch):
                report["offered"] += 1
        if current >= sample_at:
            rss, _, _ = stats(workers)
            report["peak_rss_kib"] = max(report["peak_rss_kib"], rss)
            sample_at = current + 10_000
        if current - epoch > deadline:
            raise TimeoutError("trial did not drain within ten minutes")
        wake = sample_at
        while idle and dispatch < report["offered"]:
            _, size = plan[dispatch]
            if size == 500 and "pre_burst_rss_kib" not in report:
                report["pre_burst_rss_kib"] = stats(workers)[0]
            slot = idle.pop(0)
            if metered:
                records = batches.records(dispatch)
            else:
                choices = batches[size]
                records = choices[dispatch % len(choices)]
            future = executor.submit(execute, workers[slot], report["scheme"], records, epoch)
            busy[future] = dispatch, slot, records
            dispatch += 1
        if next_us is not None:
            wake = min(wake, epoch + next_us)
        elif not metered and idle and dispatch < len(plan):
            wake = min(wake, epoch + plan[dispatch][0])
        timeout = max(0, wake - now()) / 1e6
        if not busy:
            time.sleep(timeout)
            continue
        done, _ = wait(busy, timeout=timeout, return_when=FIRST_COMPLETED)
        for future in done:
            index, slot, records = busy.pop(future)
            idle.append(slot)
            begin, end, phases, reply = future.result()
            hashes = checked_bytes(records, reply)
            if metered:
                offer = batches.ready[index]
                if offer["raw_sha256"] != hashes["raw_sha256"]:
                    raise ValueError("signed records changed between arrival and dispatch")
                hashes.update(offer)
            # Retain only checked receipts when an earlier proof is still running.
            buffered[index] = slot, begin, end, phases, hashes
        while len(rows) in buffered:
            index = len(rows)
            arrival, size = plan[index]
            slot, begin, end, phases, hashes = buffered.pop(index)
            delivery = now() - epoch
            if metered:
                hashes["first_latency_us"] = delivery - hashes["first_us"]
            rows.append(dict(index=index, size=size, slot=slot, arrival_us=arrival,
                             queue_us=begin - arrival, service_us=end - begin, hold_us=delivery - end,
                             delivered_us=delivery, latency_us=delivery - arrival, **phases, **hashes))
            if burst_width and len(rows) % burst_width == 0:
                # A continuous schedule can put the next pulse in service before
                # this one drains. Only a clear boundary is an idle observation.
                rss = stats(workers)[0]
                report["peak_rss_kib"] = max(report["peak_rss_kib"], rss)
                report["burst_samples"].append(dict(delivered_us=delivery, rss_kib=rss,
                                                    charged_bytes=int((group / "memory.current").read_text()),
                                                    outstanding=dispatch - len(rows)))


def run(args, groups, plan, batches, report, group):
    workers = []
    with ThreadPoolExecutor(max_workers=len(groups)) as executor:
        try:
            before = now()
            for cpus in groups:
                workers.append(start(args, cpus))
            report["setup"] = [executor.submit(ready, w, cpus, args.policy == "compact").result(timeout=120)
                               for w, cpus in zip(workers, groups, strict=True)]
            report["cold_us"] = now() - before
            rss, cpu, faults = stats(workers)
            report.update(ready_rss_kib=rss, peak_rss_kib=rss, setup_cpu_s=cpu)
            if args.rate is not None:
                warmup(workers, batches, report, executor)
                rss, cpu, faults = stats(workers)
                report.update(warmup_rss_kib=rss, warmup_cpu_s=cpu - report["setup_cpu_s"],
                              peak_rss_kib=max(rss, report["peak_rss_kib"]))
                cpu_before = group_cpu(group)
            drive(workers, plan, batches, report, executor, group)
            if args.rate is not None:
                report["group_cpu_s"] = (group_cpu(group) - cpu_before) / 1e6
                report["drain_bytes"] = int((group / "memory.current").read_text())
            drained, end_cpu, end_faults = stats(workers)
            time.sleep(0.2)
            idle, _, _ = stats(workers)
            report.update(drain_rss_kib=drained, idle_rss_kib=idle,
                          peak_rss_kib=max(drained, idle, report["peak_rss_kib"]),
                          work_cpu_s=round(end_cpu - cpu, 3), work_minflt=end_faults - faults)
            report["idle_bytes"] = int((group / "memory.current").read_text())
            release = now()
            for worker in workers:
                worker.stdin.close()
            for worker in workers:
                if worker.wait(timeout=30) or worker.stdout.read(1) or worker.stderr.read(1):
                    raise RuntimeError("unexpected output or worker exit")
            report.update(release_us=now() - release, clean_shutdown=True)
        finally:
            # Close only our own subprocesses, including on partial or timed-out jobs.
            for worker in workers:
                if worker.poll() is None:
                    worker.kill()
                worker.wait()
                worker.stdout.close()
                worker.stderr.close()
                worker.stdin.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("fixture", "guest", "corpus"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--scheme", choices=SCHEMES, default="xmss")
    parser.add_argument("--policy", choices=("default", "retain", "compact"), required=True)
    parser.add_argument("--size", required=True, help="1 through 500, or burst")
    parser.add_argument("--jobs", type=int, help="legacy jobs per process per small segment")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--period-ms", type=int, help="legacy period to offer one job per process")
    mode.add_argument("--rate", type=int, help="aggregate signed records per second")
    duration = parser.add_mutually_exclusive_group()
    duration.add_argument("--seconds", type=int, help="fixed cutoff, finish the last group in full")
    duration.add_argument("--groups", type=int, help="total jobs, or jobs per small segment for burst")
    parser.add_argument("--bursts", type=int, help="repeat the complete burst sequence on the same workers")
    parser.add_argument("--processes", type=int)
    parser.add_argument("--threads", type=int, help="physical cores per process")
    parser.add_argument("--warmup", type=int, help="total pre-trial groups, default one per process")
    parser.add_argument("--offset", type=int, default=0, help="first corpus record, including warmup")
    parser.add_argument("--budget-mib", required=True, type=int)
    args = parser.parse_args()
    if any(k in {"GLIBC_TUNABLES", "LD_PRELOAD"} or k.startswith("MALLOC_") for k in os.environ):
        parser.error("clear inherited allocator settings first")
    with ExitStack() as stack:
        report = dict(scheme=args.scheme, size=args.size, period_ms=args.period_ms, policy=args.policy,
                      budget_mib=args.budget_mib, worker_sha256=digest(args.fixture.read_bytes()),
                      guest_sha256=digest(args.guest.read_bytes()), rows=[], offered=0,
                      status="failed", clean_shutdown=False, timeouts=0)
        if args.rate is None:
            if (args.size not in ("32", "100", "burst") or not args.jobs or not 1 <= args.jobs <= 128
                    or not 1 <= args.period_ms <= 2000 or args.offset
                    or any(v is not None for v in (args.groups, args.seconds, args.processes,
                                                   args.threads, args.warmup, args.bursts))):
                parser.error("legacy mode needs size 32, 100 or burst, 1–128 jobs and a 1–2000 ms period")
            groups = placement()
            plan, window = schedule(args.size, args.jobs, len(groups), args.period_ms)
            report["corpus_sha256"], batches = windows(args.corpus, args.scheme, plan)
            group = memory_group(args.budget_mib)
        else:
            if args.jobs is not None or not args.processes or not args.threads or args.offset < 0:
                parser.error("rate mode needs --processes, --threads, a nonnegative offset and no --jobs")
            groups = placement(args.processes, args.threads)
            group = memory_group(args.budget_mib, fixed_rate=True)
            warm = args.processes if args.warmup is None else args.warmup
            if warm != 0 and warm < args.processes:
                parser.error("warm all processes or explicitly set --warmup 0")
            bursts = 1 if args.bursts is None else args.bursts
            plan, window = pool_rate.schedule(args.size, args.rate, args.processes, args.groups, args.seconds, bursts)
            if bursts > 1:
                report.update(bursts=bursts, burst_samples=[])
            report.update(rate=args.rate, processes=args.processes, threads=args.threads, groups=args.groups,
                          seconds=args.seconds, warmup=warm, offset=args.offset, swap_max_bytes=0)
            source = stack.enter_context(args.corpus.open("rb"))
            batches = pool_rate.Arrivals(source, SCHEMES[args.scheme][1], plan, report)
        report.update(cpus=groups, window_us=window, load_start=os.getloadavg(), planned=len(plan))
        try:
            run(args, groups, plan, batches, report, group)
            report["status"] = "ok"
        except (TimeoutError, subprocess.TimeoutExpired):
            report["timeouts"] += 1
            raise
        finally:
            rows = report["rows"]
            usage = resource.getrusage(resource.RUSAGE_CHILDREN)
            report.update(completed=len(rows), unresolved=len(plan) - len(rows),
                          delivered_in_window=sum(row["delivered_us"] <= window for row in rows),
                          drain_us=max(0, rows[-1]["delivered_us"] - window) if rows else None,
                          load_end=os.getloadavg(), total_child_cpu_s=usage.ru_utime + usage.ru_stime,
                          max_child_rss_kib=usage.ru_maxrss,
                          cgroup_peak_bytes=int((group / "memory.peak").read_text()),
                          after_release_bytes=int((group / "memory.current").read_text()))
            if args.rate is not None and report["status"] == "ok":
                total = sum(row["size"] for row in rows)
                report.update(group_cpu_ms_per_sig=report["group_cpu_s"] * 1000 / total,
                              worker_cpu_ms_per_sig=report["work_cpu_s"] * 1000 / total,
                              scheduled_in_window=sum(due <= window for due, _ in plan),
                              formed_in_window=sum(row["formed_us"] <= window for row in rows),
                              delivered_sig_in_window=sum(row["size"] for row in rows
                                                          if row["delivered_us"] <= window))
                report["queue_bins"], report["queue_trend"] = pool_rate.queue_profile(rows, window)
            print(json.dumps(report), flush=True)


if __name__ == "__main__":
    main()
