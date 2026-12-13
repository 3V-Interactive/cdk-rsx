#!/usr/bin/env python3
"""One fixed-arrival native leanVM pool trial. Run in a fresh Linux memory cgroup."""

import argparse
from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
from hashlib import sha256
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time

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


def placement():
    cpus = sorted(os.sched_getaffinity(0))
    cores = set()
    for cpu in cpus:
        topology = Path(f"/sys/devices/system/cpu/cpu{cpu}/topology")
        cores.add((topology / "thread_siblings_list").read_text().strip())
    if len(cpus) not in (8, 16, 32) or len(cores) != len(cpus):
        raise ValueError("pin to exactly 8, 16 or 32 distinct physical cores with taskset")
    return [cpus[i:i + 8] for i in range(0, len(cpus), 8)]


def memory_group(budget_mib):
    path = next(line[3:] for line in Path("/proc/self/cgroup").read_text().splitlines()
                if line.startswith("0::"))
    group = Path("/sys/fs/cgroup") / path.lstrip("/")
    if (group / "memory.max").read_text().strip() != str(budget_mib * 2**20):
        raise ValueError("launch in a fresh scope with matching MemoryMax")
    return group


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
    line = worker.stderr.readline(2048).decode("ascii").split()
    values = dict(token.split("=", 1) for token in line if "=" in token)
    return {name: int(values[name]) for name in names}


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
                         "claim_bytes", "proof_bytes"))
    if (phases.pop("n") != len(records) // SCHEMES[scheme][1] or phases.pop("children") != 0
            or phases["claim_bytes"] != len(reply[0]) or phases["proof_bytes"] != len(reply[1])):
        raise ValueError("timing record does not match the proof")
    return start_us, finish_us, phases, reply


def drive(workers, plan, batches, report, executor):
    # No producer backpressure. A bounded list represents all offers, even
    # when no process is free. Only real, independently checked replies can
    # enter the ordered sink, which consumes and hashes the complete bytes.
    idle = list(range(len(workers)))
    busy, buffered = {}, {}
    dispatch = 0
    rows = report["rows"]
    epoch = now()
    sample_at = epoch
    while len(rows) < len(plan):
        current = now()
        while (report["offered"] < len(plan)
               and plan[report["offered"]][0] <= current - epoch):
            report["offered"] += 1
        if current >= sample_at:
            rss, _, _ = stats(workers)
            report["peak_rss_kib"] = max(report["peak_rss_kib"], rss)
            sample_at = current + 10_000
        if current - epoch > 600_000_000:
            raise TimeoutError("trial did not drain within ten minutes")
        wake = sample_at
        while idle and dispatch < report["offered"]:
            _, size = plan[dispatch]
            if size == 500 and "pre_burst_rss_kib" not in report:
                report["pre_burst_rss_kib"] = stats(workers)[0]
            slot = idle.pop(0)
            choices = batches[size]
            records = choices[dispatch % len(choices)]
            future = executor.submit(execute, workers[slot], report["scheme"], records, epoch)
            busy[future] = dispatch, slot, records
            dispatch += 1
        if idle and dispatch < len(plan):
            wake = min(wake, epoch + plan[dispatch][0])
        timeout = max(0, wake - now()) / 1e6
        if not busy:
            time.sleep(timeout)
            continue
        done, _ = wait(busy, timeout=timeout, return_when=FIRST_COMPLETED)
        for future in done:
            index, slot, records = busy.pop(future)
            idle.append(slot)
            buffered[index] = slot, records, future.result()
        while len(rows) in buffered:
            index = len(rows)
            arrival, size = plan[index]
            slot, records, (begin, end, phases, (claims, proof)) = buffered.pop(index)
            hashes = dict(raw_sha256=digest(records), claims_sha256=digest(claims),
                          proof_sha256=digest(proof))
            delivery = now() - epoch
            rows.append(dict(index=index, size=size, slot=slot, arrival_us=arrival,
                             queue_us=begin - arrival, service_us=end - begin, hold_us=delivery - end,
                             delivered_us=delivery, latency_us=delivery - arrival, **phases, **hashes))


def run(args, groups, plan, batches, report):
    workers = []
    with ThreadPoolExecutor(max_workers=len(groups)) as executor:
        try:
            before = now()
            for cpus in groups:
                workers.append(start(args, cpus))
            report["setup"] = [ready(w, cpus, args.policy == "compact")
                               for w, cpus in zip(workers, groups, strict=True)]
            report["cold_us"] = now() - before
            rss, cpu, faults = stats(workers)
            report.update(ready_rss_kib=rss, peak_rss_kib=rss, setup_cpu_s=cpu)
            drive(workers, plan, batches, report, executor)
            drained, end_cpu, end_faults = stats(workers)
            time.sleep(0.2)
            idle, _, _ = stats(workers)
            report.update(drain_rss_kib=drained, idle_rss_kib=idle,
                          peak_rss_kib=max(drained, idle, report["peak_rss_kib"]),
                          work_cpu_s=round(end_cpu - cpu, 3), work_minflt=end_faults - faults)
            release = now()
            for worker in workers:
                worker.stdin.close()
            for worker in workers:
                if worker.wait(timeout=30) or worker.stdout.read(1) or worker.stderr.read(1):
                    raise RuntimeError("unexpected output or worker exit")
            report["release_us"] = now() - release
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
    parser.add_argument("--size", choices=("32", "100", "burst"), required=True)
    parser.add_argument("--jobs", required=True, type=int,
                        help="jobs per process, per small-job segment for burst")
    parser.add_argument("--period-ms", required=True, type=int,
                        help="time to offer one job per process, evenly spaced")
    parser.add_argument("--budget-mib", required=True, type=int)
    args = parser.parse_args()
    if not 1 <= args.jobs <= 128 or not 1 <= args.period_ms <= 2000:
        parser.error("expected 1–128 jobs and a 1–2000 ms period")
    if any(k in {"GLIBC_TUNABLES", "LD_PRELOAD"} or k.startswith("MALLOC_") for k in os.environ):
        parser.error("clear inherited allocator settings first")
    groups = placement()
    group = memory_group(args.budget_mib)
    plan, window = schedule(args.size, args.jobs, len(groups), args.period_ms)
    corpus_hash, batches = windows(args.corpus, args.scheme, plan)
    report = dict(scheme=args.scheme, size=args.size, period_ms=args.period_ms, policy=args.policy,
                  cpus=groups, budget_mib=args.budget_mib, window_us=window,
                  worker_sha256=digest(args.fixture.read_bytes()), guest_sha256=digest(args.guest.read_bytes()),
                  corpus_sha256=corpus_hash, load_start=os.getloadavg(), rows=[], planned=len(plan), offered=0,
                  status="failed")
    try:
        run(args, groups, plan, batches, report)
        report["status"] = "ok"
    finally:
        rows = report["rows"]
        usage = resource.getrusage(resource.RUSAGE_CHILDREN)
        report.update(completed=len(rows), unresolved=report["offered"] - len(rows),
                      delivered_in_window=sum(row["delivered_us"] <= window for row in rows),
                      drain_us=max(0, rows[-1]["delivered_us"] - window) if rows else None,
                      load_end=os.getloadavg(), total_child_cpu_s=usage.ru_utime + usage.ru_stime,
                      max_child_rss_kib=usage.ru_maxrss,
                      cgroup_peak_bytes=int((group / "memory.peak").read_text()),
                      after_release_bytes=int((group / "memory.current").read_text()))
        print(json.dumps(report), flush=True)


if __name__ == "__main__":
    main()
