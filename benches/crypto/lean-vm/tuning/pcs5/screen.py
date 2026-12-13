#!/usr/bin/env python3
"""Alternate two native workers on identical signed prefixes and compare optional PCS profiles."""

import argparse
from contextlib import ExitStack
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import resource
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "fixture"))
from worker import SCHEMES, prove, worker_environment


def require(condition, message):
    if not condition:
        raise ValueError(message)


def stats(pid):
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    rss = dict(re.findall(r"(VmHWM|VmRSS):\s+(\d+)", Path(f"/proc/{pid}/status").read_text()))
    return int(fields[7]), int(fields[9]), int(rss["VmRSS"]), int(rss["VmHWM"])


def cpu(pid):
    # Linux MAKE_PROCESS_CPUCLOCK(pid, CPUCLOCK_SCHED), nanosecond process CPU.
    return time.clock_gettime_ns((~pid << 3) | 2)


def request(worker, log, scheme, data, count, profile):
    cursor = log.tell()
    minor, major, _, _ = stats(worker.pid)
    start_cpu = cpu(worker.pid)
    start = time.monotonic_ns()
    reply = prove(worker, scheme, data)
    elapsed = time.monotonic_ns() - start
    cpu_ns = cpu(worker.pid) - start_cpu
    mi, ma, rss, hwm = stats(worker.pid)
    require(reply is not None, "valid input rejected")
    claims, proof = reply
    trace = os.pread(log.fileno(), log.tell() - cursor, cursor).decode().splitlines()
    verdict, = [line for line in trace if line.startswith(f"n={count} children=0 ")]
    shape = verdict[verdict.index("cycles="):]
    report = dict(cpu_ns=cpu_ns, elapsed_ns=elapsed, minor=mi-minor, major=ma-major,
                  rss_kib=rss, hwm_kib=hwm, proof_bytes=len(proof), shape=shape,
                  proof_sha256=sha256(proof).hexdigest(), claims_sha256=sha256(claims).hexdigest())
    roots, measures = [], []
    for line in trace:
        if line.startswith("pcs5 shape "):
            root = bytes.fromhex(line.split("root=[")[1].split("]")[0].replace(",", ""))
            require(len(root) == 32, "invalid root length")
            roots.append(root.hex())
            measures[-1].update({k: int(v) for k, v in re.findall(r"(rows|words|live|rate)=(\d+)", line)})
        elif line.startswith("pcs5 "):
            measures.append(dict(stage=line.split()[1], **{
                k: int(v) for k, v in re.findall(r"(\w+)=(\d+)", line)
            }))
    require(bool(measures) == profile, "unexpected profile mode")
    if profile:
        require(len(roots) == sum(m["stage"] in ("base", "ext") for m in measures)
                and len(roots) >= 2 and measures[0]["stage"] == "base"
                and measures[0]["rate"] == 2 and measures[-1]["stage"] == "open",
                "incomplete PCS profile")
        report.update(roots=roots, measures=measures)
    return (claims, proof, shape), roots, report


def run(args, binaries, corpus, expected, profile):
    with ExitStack() as stack:
        workers = []
        for executable in binaries:
            log = stack.enter_context(tempfile.TemporaryFile())
            cmd = [executable.resolve(), "--prover", "fast", "--guest", args.guest]
            if args.low_memory:
                cmd.append("--low-memory")
            worker = stack.enter_context(subprocess.Popen(
                cmd + ["--worker-indexed", str(args.threads)], stdin=subprocess.PIPE,
                stdout=subprocess.PIPE, stderr=log, env=worker_environment(args.retain_heap)))
            workers.append((worker, log))
        stride = SCHEMES[args.scheme][1]
        cases = [(group, n) for group in range(args.sets) for n in args.counts]
        for pair in range(-1, args.pairs):
            order = cases[:1] if pair < 0 else cases
            for index, (group, n) in enumerate(order):
                data = corpus[group * 500 * stride: (group * 500 + n) * stride]
                pair_roots = None
                for arm in ([0, 1] if pair < 0 or (index + pair) % 2 == 0 else [1, 0]):
                    answer, roots, row = request(*workers[arm], args.scheme, data, n, profile)
                    key = (group, n)
                    if profile:
                        require(key in expected, "missing ordinary proof")
                    require(expected.setdefault(key, answer) == answer, f"claims, proof or shape differ at {key}")
                    require(pair_roots is None or pair_roots == roots, f"roots differ at {key}")
                    pair_roots = roots
                    print(json.dumps(dict(profile=profile, arm=arm, pair=pair, group=group, n=n,
                                          raw_sha256=sha256(data).hexdigest(), **row)), flush=True)
        for worker, _ in workers:
            worker.stdin.close()
            require(not worker.stdout.read(1) and worker.wait() == 0, "unclean worker exit")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("guest", type=Path)
    parser.add_argument("scheme", choices=SCHEMES)
    parser.add_argument("corpus", type=Path)
    parser.add_argument("ordinary", type=Path, nargs=2)
    parser.add_argument("--profiles", type=Path, nargs=2)
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--sets", type=int, default=3)
    parser.add_argument("--pairs", type=int, default=2)
    parser.add_argument("--counts", type=int, nargs="+", default=[256, 281, 282, 400, 100, 32, 500, 32])
    parser.add_argument("--retain-heap", action="store_true")
    parser.add_argument("--low-memory", action="store_true")
    args = parser.parse_args()
    require(1 <= args.threads <= 32 and 1 <= args.sets and 1 <= args.pairs
            and all(1 <= n <= 500 for n in args.counts), "invalid screen shape")
    corpus = args.corpus.read_bytes()
    stride = SCHEMES[args.scheme][1]
    require(len(corpus) % stride == 0 and len(corpus) >= args.sets * 500 * stride,
            "need 500 complete signed records per set")
    require(sha256(args.guest.read_bytes()).hexdigest() ==
            "4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1", "unexpected guest")
    # Keep a lower inherited hard cap in force.
    _, hard = resource.getrlimit(resource.RLIMIT_AS)
    limit = 16 << 30
    resource.setrlimit(resource.RLIMIT_AS, (limit if hard == resource.RLIM_INFINITY else min(limit, hard), hard))
    print(json.dumps(dict(command=sys.argv, affinity=sorted(os.sched_getaffinity(0)),
                          binaries=[sha256(path.read_bytes()).hexdigest()
                                    for path in args.ordinary + (args.profiles or [])],
                          corpus_sha256=sha256(corpus).hexdigest())), flush=True)
    expected = {}
    run(args, args.ordinary, corpus, expected, False)
    if args.profiles:
        run(args, args.profiles, corpus, expected, True)
    print(json.dumps(dict(complete=True, distinct_inputs=len(expected))))


if __name__ == "__main__":
    main()
