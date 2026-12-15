#!/usr/bin/env python3
"""Local leanVM pipe client and reproducible, disjoint-batch timing check."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
from time import perf_counter_ns

SCHEMES = {"sphincs": (1, 5718), "xmss": (2, 1966)}
MAX_ISSUES = 16


class RejectedBatch(ValueError):
    """A complete, recoverable indexed rejection. Never retain signed records."""

    def __init__(self, invalid, duplicates, truncated):
        self.invalid = invalid
        self.duplicates = duplicates
        self.truncated = truncated
        super().__init__(f"invalid signatures={invalid} duplicate claims={duplicates} "
                         f"truncated={truncated}")


def rejection(stream, length, count):
    if not 5 <= length <= 1 + 4 * MAX_ISSUES or length % 4 != 1:
        raise ValueError("invalid rejection length")
    data = stream.read(length)
    if len(data) != length:
        raise EOFError("incomplete rejection")
    if data[0] not in (0, 1) or (data[0] and length != 1 + 4 * MAX_ISSUES):
        raise ValueError("invalid truncation flag")
    invalid, duplicates = [], []
    previous = (-1, False)
    for first, row in struct.iter_unpack("<HH", data[1:]):
        order = (row, first != row)
        if not first <= row < count or order <= previous:
            raise ValueError("invalid rejection indices")
        previous = order
        if first == row:
            invalid.append(row)
        else:
            duplicates.append((first, row))
    return RejectedBatch(invalid, duplicates, bool(data[0]))


def worker_environment(retain_heap):
    """Optionally reuse large allocations inside a dedicated glibc child."""
    if not retain_heap:
        return None
    try:
        libc = os.confstr("CS_GNU_LIBC_VERSION")
    except (AttributeError, ValueError, OSError):
        libc = None
    if not libc or not libc.startswith("glibc "):
        raise ValueError("--retain-heap needs glibc")
    if os.environ.get("GLIBC_TUNABLES"):
        raise ValueError("unset GLIBC_TUNABLES before using --retain-heap")
    return dict(os.environ, GLIBC_TUNABLES=(
        "glibc.malloc.mmap_max=0:glibc.malloc.trim_threshold=4294967295:"
        "glibc.malloc.arena_max=1"
    ))


def prove(worker, scheme, records):
    """Submit one complete batch and check the returned set against the caller's records."""
    tag, stride = SCHEMES[scheme]
    n, tail = divmod(len(records), stride)
    if not 1 <= n <= 500 or tail:
        raise ValueError("expected 1 to 500 complete records")
    pairs = sorted(records[i : i + 72] for i in range(0, len(records), stride))
    entries = struct.pack("<Q", n) + b"".join(pairs)
    empty = bytes(8)
    expected = (empty + entries if tag == 1 else entries + empty) + b"\0"
    worker.stdin.write(struct.pack("<BH", tag, n))
    worker.stdin.write(records)
    worker.stdin.flush()
    header = worker.stdout.read(8)
    if len(header) != 8:
        raise EOFError("worker closed before reply")
    public_len, proof_len = struct.unpack("<II", header)
    if (public_len, proof_len) == (0, 0):
        return None
    if public_len == 0:
        raise rejection(worker.stdout, proof_len, n)
    if public_len != len(expected) or not 512 <= proof_len <= 384 * 1024 or proof_len % 8:
        raise ValueError("invalid reply lengths")
    public = worker.stdout.read(public_len)
    proof = worker.stdout.read(proof_len)
    if len(proof) != proof_len or public != expected or len(set(pairs)) != n:
        raise ValueError("incomplete proof or mismatched claims")
    return expected, proof


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("scheme", choices=SCHEMES)
    parser.add_argument("corpus", type=Path)
    parser.add_argument("--guest", type=Path)
    parser.add_argument("--prover", choices=("fast", "stable"), default="fast")
    parser.add_argument("--workers", type=int, required=True)
    parser.add_argument("--count", type=int, default=100)
    parser.add_argument("--batches", type=int, default=5)
    parser.add_argument("--low-memory", action="store_true")
    parser.add_argument("--retain-heap", action="store_true",
                        help="opt in to glibc heap reuse in this child, with higher idle RSS")
    parser.add_argument("--check-rejection", action="store_true")
    args = parser.parse_args()
    command = [args.executable.resolve(), "--prover", args.prover]
    if args.guest:
        command.extend(["--guest", args.guest])
    if args.low_memory:
        command.append("--low-memory")
    command.extend(["--worker-indexed", str(args.workers)])
    stride = SCHEMES[args.scheme][1]
    batch = stride * args.count
    if not 1 <= args.count <= 500 or args.batches < 1:
        parser.error("invalid batch count or size")
    data = args.corpus.read_bytes()
    if len(data) % stride or len(data) < batch * args.batches:
        parser.error("need enough complete records for disjoint warm batches")
    env = worker_environment(args.retain_heap)
    start = perf_counter_ns()
    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env) as worker:
        # The cold request includes process start and guest preparation. Warm
        # requests use disjoint windows, with the last repeating the cold set.
        for i in range(-1, args.batches):
            offset = (i % args.batches) * batch
            records = data[offset : offset + batch]
            if i == 0 and args.check_rejection:
                row = records[:stride]
                for bad, invalid, duplicates in (
                    (row + row, [], [(0, 1)]),
                    (row[:-1] + bytes([row[-1] ^ 1]), [0], []),
                ):
                    try:
                        prove(worker, args.scheme, bad)
                    except RejectedBatch as error:
                        if (error.invalid, error.duplicates, error.truncated) != (invalid, duplicates, False):
                            raise
                    else:
                        raise ValueError("missing indexed rejection")
            if i >= 0:
                start = perf_counter_ns()
            reply = prove(worker, args.scheme, records)
            elapsed = (perf_counter_ns() - start) // 1000
            if reply is None:
                raise ValueError("worker rejected source data")
            public, proof = reply
            print(json.dumps(dict(
                sample=i, scheme=args.scheme, prover=args.prover, workers=args.workers,
                retain_heap=args.retain_heap, low_memory=args.low_memory,
                count=args.count, elapsed_us=elapsed, raw_bytes=batch, claims_bytes=len(public),
                proof_bytes=len(proof), raw_sha256=hashlib.sha256(records).hexdigest(),
                claims_sha256=hashlib.sha256(public).hexdigest(),
                proof_sha256=hashlib.sha256(proof).hexdigest(),
            )), flush=True)
        worker.stdin.close()
        if worker.stdout.read(1) or worker.wait():
            raise RuntimeError("unexpected worker output or exit status")


if __name__ == "__main__":
    main()
