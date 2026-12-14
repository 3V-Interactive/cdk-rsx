#!/usr/bin/env python3
"""Compare warm native leanXMSS proofs, then replay each prefix with layout diagnostics."""

import argparse
from contextlib import ExitStack
import ctypes
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "fixture"))
from worker import SCHEMES, prove, worker_environment

STRIDE = SCHEMES["xmss"][1]
SETS = 3
# Adjacent probes run low, high, high, low. No threshold is used to split a proof.
PAIRS = (35, 70, 74, 94, 97, 140, 161, 265, 272, 279, 281, 283, 319, 334)
ANCHORS = (32, 64, 100, 128, 160, 192, 224, 256, 366, 368, 400, 500)
RESULT = re.compile(
    r"n=(\d+) children=0 prove_us=(\d+) upstream_verify_us=(\d+) verify_us=(\d+) "
    r"proof_bytes=(\d+) claim_bytes=(\d+) cycles=(\d+) memory=(\d+) heights=(\[.*\])"
)


def schedule(pair=None):
    yield 0, 256 if pair is None else pair  # warm-up
    counts = sorted(ANCHORS + PAIRS) if pair is None else (pair,)
    for s in range(SETS):
        for n in counts:
            for count in ((n, n + 1, n + 1, n) if pair is not None or n in PAIRS else (n,)):
                yield s, count


def corpus(path):
    data = path.read_bytes()
    if len(data) % STRIDE or len(data) < SETS * 500 * STRIDE:
        raise ValueError("need three disjoint 500-record sets")
    data = data[:SETS * 500 * STRIDE]
    keys, claims, leaves = set(), set(), set()
    for i in range(0, len(data), STRIDE):
        key = data[i:i+36]
        keys.add(key)
        claims.add(data[i:i+72])
        leaves.add((key, data[i+72:i+76]))
    if len(keys) != 13 or len(claims) != SETS * 500 or len(leaves) != SETS * 500:
        raise ValueError("expected 13 XMSS keys and distinct claims and one-time leaves")
    return data


def cpu_clock(pid):
    # glibc's process CPU clock includes every worker thread, at finer resolution than procfs.
    clock = ctypes.c_int()
    error = ctypes.CDLL(None).clock_getcpuclockid(pid, ctypes.byref(clock))
    if error:
        raise OSError(error, os.strerror(error))
    return clock.value


def cross_check(shape, witness, ntt):
    if not shape or not witness or not ntt:
        raise ValueError("missing layout-report or diagnostic.patch")
    fields = ("padded", "memory_log", "stack_log", "lanes", "words")
    if witness != {k: shape[k] for k in fields}:
        raise ValueError("verifier layout differs from witness")
    for predicted, measured in zip(shape["levels"], ntt, strict=True):
        if predicted != [measured[k] for k in ("positions", "row_words", "encoded")]:
            raise ValueError("WHIR geometry differs from NTT plan")
        if measured["keep"] == "whole" and measured["recomputed"]:
            raise ValueError("a complete codeword should only be read back")
    return shape | {"ntt": ntt}


def parse(log, rows, diagnostic):
    witness, shape, ntt = None, None, []
    jobs = iter(rows)
    for line in log.read_text().splitlines():
        if line.startswith("layout5-witness "):
            witness = json.loads(line.split(" ", 1)[1])
        elif line.startswith("layout5-ntt "):
            ntt.append(json.loads(line.split(" ", 1)[1]))
        elif line.startswith("layout5 "):
            shape = json.loads(line.split(" ", 1)[1])
        elif line.startswith("n="):
            match = RESULT.fullmatch(line)
            if not match:
                raise ValueError(f"unrecognized proof log: {line}")
            n, elapsed, upstream, local, proof, claims, cycles, memory = map(int, match.groups()[:-1])
            row = next(jobs)
            heights = json.loads(match[9])
            if ([n, proof, claims] != [row[k] for k in ("n", "proof_bytes", "claim_bytes")]
                    or cycles != sum(heights) or heights != row["heights"]
                    or (memory - 1).bit_length() != row["memory_log"]):
                raise ValueError("prover log differs from response")
            if diagnostic:
                row["layout"] = cross_check(shape, witness, ntt)
                if shape["rows"] != heights or shape["memory_used"] != memory:
                    raise ValueError("prover log differs from layout")
            else:
                if witness or shape or ntt:
                    raise ValueError("diagnostics enabled in timing build")
                row.update(aggregate_us=elapsed, upstream_us=upstream, local_us=local)
            row.update(cycles=cycles, memory=memory)
            witness, shape, ntt = None, None, []
    if next(jobs, None) is not None or witness or shape or ntt:
        raise ValueError("incomplete worker log")


def run(args, data, arms, jobs, references, diagnostic=False, phase_arms=()):
    results = {arm: [] for arm in arms}
    with ExitStack() as stack:
        processes = {}
        for step, (s, n) in enumerate(jobs):
            start = s * 500 * STRIDE
            records = data[start:start+n*STRIDE]
            for arm in (arms if step % 2 == 0 else reversed(arms)):
                if arm not in processes:
                    log = stack.enter_context((args.out / arm).open("xb"))
                    cmd = [getattr(args, arm).resolve(), "--prover", "fast", "--guest", args.guest,
                           "--worker-indexed", str(args.workers)]
                    env = worker_environment(True)
                    env.pop("LEANVM_PHASES", None)
                    if arm in phase_arms:
                        path = (args.out / f"{arm}.jsonl").absolute()
                        path.touch(exist_ok=False)
                        env["LEANVM_PHASES"] = str(path)
                    proc = stack.enter_context(subprocess.Popen(
                        cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                        stderr=log, env=env))
                    processes[arm] = proc, cpu_clock(proc.pid)
                proc, clock = processes[arm]
                cpu = time.clock_gettime_ns(clock)
                begin = time.perf_counter_ns()
                reply = prove(proc, "xmss", records)
                elapsed = time.perf_counter_ns() - begin
                cpu = time.clock_gettime_ns(clock) - cpu
                if reply is None or references.setdefault((s, n), reply) != reply:
                    raise ValueError(f"claims or proof mismatch at {arm} set={s} n={n}")
                claims, proof = reply
                header = [int.from_bytes(proof[i:i+16], "little") for i in range(384, 512, 16)]
                if header[-1] != 2:
                    raise ValueError("wrong inverse rate")
                row = dict(step=step, warmup=step == 0, group=s, n=n, memory_log=header[0],
                           heights=header[1:7], proof_bytes=len(proof), claim_bytes=len(claims),
                           proof_sha256=sha256(proof).hexdigest(), claims_sha256=sha256(claims).hexdigest())
                if not diagnostic:
                    row.update(cpu_ns=cpu, elapsed_ns=elapsed)
                results[arm].append(row)
        for arm, (proc, _) in processes.items():
            proc.stdin.close()
            if proc.stdout.read(1) or proc.wait():
                raise RuntimeError(f"unexpected worker output or exit in {arm}")
    for arm, rows in results.items():
        parse(args.out / arm, rows, diagnostic)
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("control", "candidate", "report", "guest", "corpus", "out"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument("--pair", type=int, help="probe just this size and its successor")
    args = parser.parse_args()
    if args.pair is not None and not 1 <= args.pair < 500:
        parser.error("an adjacent pair starts between 1 and 499")
    if not 1 <= args.workers <= 32 or args.workers != len(os.sched_getaffinity(0)):
        parser.error("pin the driver to one CPU per worker thread")
    if any(k.startswith("MALLOC_") or k in ("LD_PRELOAD", "GLIBC_TUNABLES") for k in os.environ):
        parser.error("clear inherited allocator settings")
    data = corpus(args.corpus)
    identity = {k: sha256(getattr(args, k).read_bytes()).hexdigest()
                for k in ("control", "candidate", "report", "guest")}
    if len({identity[k] for k in ("control", "candidate", "report")}) != 3:
        parser.error("need three distinct binaries")
    args.out.mkdir(exist_ok=False)
    identity.update(corpus=sha256(data).hexdigest(), cpus=sorted(os.sched_getaffinity(0)))
    references = {}
    jobs = list(schedule(args.pair))
    timings = run(args, data, ("control", "candidate"), jobs, references)
    probes = [jobs[0], *dict.fromkeys(jobs[1:])]
    diagnostics = run(args, data, ("report",), probes, references, diagnostic=True)
    stats = {}
    for rows in (timings | diagnostics).values():
        for r in rows:
            key = r["group"], r["n"]
            shape = r["memory"], r["cycles"], r["heights"]
            if stats.setdefault(key, shape) != shape:
                raise ValueError(f"prover statistics changed at {key}")
    result = dict(identity=identity, **timings, **diagnostics)
    (args.out / "curve.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
