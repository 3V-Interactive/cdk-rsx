#!/usr/bin/env python3
"""Compare allocation policies on the Linux fast-prover worker. Emit one JSON line per process."""

import argparse
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile


# Protocol 7, log_inv_rate 2. Each row pins the tag, record and proof lengths,
# then the SHA-256 digests of the N100 corpus, claims and stable proof.
VECTORS = {
    "sphincs": (
        1, 5718, 196632,
        "358a3f16f74e3307623e8974caa83a2e8cf466d78cb6b6014b90109d6e8b1b34",
        "4d3810fd9d222e93dd9773e68e13ca64409794c55ab45f00787f9900d3cdb69c",
        "f491b6ec0e6c39a5c4ebefeee954844b0d1f947bb79bf0f6c7052d03600fc7c7",
    ),
    "xmss": (
        2, 1966, 163720,
        "825ca90514199f41ce5b5a08111d897d71ceb8284146a2ecdc09d0ce8bf63a43",
        "e20a87a5b4f17de04d2f57189008dafb78bf27687b4e1ab23c292fdbd43f881d",
        "8e471d4d1cadba0f163e14ac218b8a48529c48a0f5df80ee00fd1400febb3078",
    ),
}


def check(data, expected, what):
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError(f"{what} differs from the N100 reference")


def sample(pid):
    proc = Path("/proc") / str(pid)
    status = (proc / "status").read_text()
    # stat field 10, after pid and the parenthesized command.
    faults = int((proc / "stat").read_text().rsplit(")", 1)[1].split()[7])
    rss = dict(re.findall(r"^(VmRSS|VmHWM):\s+(\d+) kB", status, re.M))
    return dict(minflt=faults, rss_kib=int(rss["VmRSS"]), peak_kib=int(rss["VmHWM"]))


def request(worker, scheme, frame):
    _, _, proof_len, _, claims_hash, proof_hash = VECTORS[scheme]
    worker.stdin.write(frame)
    worker.stdin.flush()
    if worker.stdout.read(8) != struct.pack("<II", 7217, proof_len):
        raise RuntimeError(f"worker failed or rejected {scheme}")
    check(worker.stdout.read(7217), claims_hash, "claims")
    check(worker.stdout.read(proof_len), proof_hash, "proof")
    return sample(worker.pid)


def run(command, modes, scheme, frame, requests):
    # In a paired run, finish the previous reply before starting the other
    # process. The inactive worker is parked on stdin during each proof.
    processes = {}
    with ExitStack() as stack:
        for i in range(requests):
            for name, env in (modes if i % 2 == 0 else reversed(modes)):
                if name not in processes:
                    log = stack.enter_context(tempfile.TemporaryFile())
                    worker = stack.enter_context(
                        subprocess.Popen(
                            command, env=os.environ | env, stdin=subprocess.PIPE,
                            stdout=subprocess.PIPE, stderr=log,
                        )
                    )
                    processes[name] = worker, log, []
                worker, log, samples = processes[name]
                samples.append(request(worker, scheme, frame))
        for name, env in modes:
            worker, log, samples = processes[name]
            worker.stdin.close()
            if worker.stdout.read(1) or worker.wait():
                raise RuntimeError("unexpected worker output or exit")
            log.seek(0)
            messages = log.read()
            if "LD_PRELOAD" in env:
                for option in (b"dirty_decay_ms:-1", b"thp:never"):
                    if b"Set conf value: " + option not in messages:
                        raise RuntimeError("jemalloc did not confirm the requested configuration")
            timings = re.findall(
                rb"^n=100 children=0 prove_us=(\d+) upstream_verify_us=\d+ verify_us=\d+ ",
                messages, re.M,
            )
            for row, elapsed in zip(samples, timings, strict=True):
                row["prove_us"] = int(elapsed)
            yield name, samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("guest", type=Path)
    parser.add_argument("sphincs", type=Path)
    parser.add_argument("xmss", type=Path)
    parser.add_argument("--workers", type=int, default=8)
    comparison = parser.add_mutually_exclusive_group()
    comparison.add_argument(
        "--paired", action="store_true", help="alternate individual requests on default and single-arena glibc"
    )
    comparison.add_argument("--jemalloc", type=Path, help="also preload an unprefixed libjemalloc.so.2")
    parser.add_argument("--rounds", type=int, help="defaults to one rotation of all modes")
    parser.add_argument("--warm", type=int, default=3)
    args = parser.parse_args()
    if args.warm < 1 or (args.rounds is not None and args.rounds < 1):
        parser.error("rounds and warm proofs must be positive")
    if not 1 <= args.workers <= 32:
        parser.error("expected 1 to 32 workers")
    if os.confstr("CS_GNU_LIBC_VERSION") is None:
        parser.error("requires glibc")
    if any(k in {"GLIBC_TUNABLES", "LD_PRELOAD"} or k.startswith("MALLOC_") for k in os.environ):
        parser.error("clear inherited allocator settings first")
    retain = "glibc.malloc.mmap_max=0:glibc.malloc.trim_threshold=4294967295"
    default = ("glibc", {})
    one = ("glibc-one", {"GLIBC_TUNABLES": retain + ":glibc.malloc.arena_max=1"})
    if args.paired:
        groups = [[default, one]]
    else:
        groups = [[default], [("glibc-retain", {"GLIBC_TUNABLES": retain})], [one]]
        if args.jemalloc:
            env = {
                "LD_PRELOAD": str(args.jemalloc.resolve(strict=True)),
                "MALLOC_CONF": "confirm_conf:true,dirty_decay_ms:-1,thp:never",
            }
            groups.append([("jemalloc-retain", env)])
    command = [
        args.fixture.resolve(), "--prover", "fast", "--guest", args.guest,
        "--worker", str(args.workers),
    ]
    frames = {}
    for scheme, (tag, width, _, digest, _, _) in VECTORS.items():
        with getattr(args, scheme).open("rb") as source:
            data = source.read(100 * width)
        check(data, digest, scheme)
        frames[scheme] = struct.pack("<BH", tag, 100) + data

    for block in range(args.rounds or len(groups)):
        for group in groups:
            for scheme, frame in frames.items():
                for name, samples in run(command, group, scheme, frame, args.warm + 1):
                    result = dict(block=block, mode=name, scheme=scheme, samples=samples)
                    print(json.dumps(result), flush=True)
        groups.append(groups.pop(0))


if __name__ == "__main__":
    main()
