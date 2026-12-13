#!/usr/bin/env python3
"""Compare full worker transcripts, then report process CPU under each phase path."""

import argparse
import json
import os
from pathlib import Path
from tempfile import TemporaryDirectory

from pool import SCHEMES, checked_bytes, digest, execute, now, placement, ready, start


def stages(row, n):
    if row["count"] != n:
        raise ValueError("phase report and job size differ")
    paths = {tuple(span["path"]): span for span in row["spans"]}
    if len(paths) != len(row["spans"]) or paths[("Prove",)]["calls"] != 1:
        raise ValueError("expected exactly one Prove interval")
    for path, totals in paths.items():
        if len(path) > 1 and path[:-1] not in paths:
            raise ValueError("orphaned span")
        for clock in ("cpu_ns", "wall_ns"):
            # Subtract only direct children. Their inclusive measurements
            # already account for all descendants and all concurrent helpers.
            children = sum(t[clock] for p, t in paths.items() if p[:-1] == path)
            own = totals["exclusive_" + clock]
            if own < 0 or own + children != totals[clock]:
                raise ValueError(f"{path} failed {clock} reconciliation")
    return row["spans"]


def cases(args):
    xmss, sphincs = args.xmss.read_bytes(), args.sphincs.read_bytes()
    yield "xmss", 256, -1, xmss[:256 * 1966]
    for scheme, raw, sizes in [("xmss", xmss, (32, 100, 256, 281, 282, 400, 500)),
                                ("sphincs", sphincs, (32, 100))]:
        stride = SCHEMES[scheme][1]
        if len(raw) < 1500 * stride or len(raw) % stride:
            raise ValueError("need three disjoint 500-record windows")
        keys, claims = set(), set()
        for start in range(0, 1500 * stride, stride):
            pair = raw[start:start + 72]
            keys.add(pair[:36])
            claims.add(pair)
        if len(keys) != 13 or len(claims) != 1500:
            raise ValueError("need 13 keys with 1,500 distinct claims")
        if scheme == "xmss" and len({raw[s:s + 36] + raw[s + 72:s + 76]
                                     for s in range(0, 1500 * stride, stride)}) != 1500:
            raise ValueError("repeated XMSS leaf in phase inputs")
        for n in sizes:
            for i in range(3):
                offset = 500 * i * stride
                yield scheme, n, i, raw[offset:offset + stride * n]


def run(args, cpus, reference, sidecar):
    os.environ["LEANVM_PHASES"] = str(sidecar)
    results = []
    worker = start(args, cpus)
    try:
        setup = ready(worker, cpus, False)
        for scheme, n, i, raw in cases(args):
            begin, end, phases, reply = execute(worker, scheme, raw, now())
            identity = (reply, phases["cycles"], phases["memory"], phases["heights"])
            key = scheme, n, i
            if reference.setdefault(key, identity) != identity:
                raise ValueError(f"mismatched bytes or shape for {key}")
            results.append(dict(scheme=scheme, n=n, cohort=i, service_us=end - begin,
                                **checked_bytes(raw, reply), **phases))
        worker.stdin.close()
        if worker.wait(timeout=30) or worker.stdout.read(1) or worker.stderr.read(1):
            raise ValueError("unclean worker shutdown")
    finally:
        if worker.poll() is None:
            worker.kill()
            worker.wait()
    return setup, results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("guest", type=Path)
    parser.add_argument("xmss", type=Path)
    parser.add_argument("sphincs", type=Path)
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--ordinary", type=Path, action="append", required=True)
    parser.add_argument("--profiled", type=Path, action="append", default=[])
    args = parser.parse_args()
    args.policy = "retain"
    cpus, = placement(1, args.threads)
    reference = {}
    for profiled, workers in [(False, args.ordinary), (True, args.profiled)]:
        for path in workers:
            args.fixture = path
            with TemporaryDirectory() as tmp:
                sidecar = Path(tmp) / "phases.jsonl"
                setup, results = run(args, cpus, reference, sidecar)
                if sidecar.exists() != profiled:
                    raise ValueError("worker feature selection does not match arm")
                if profiled:
                    for item, line in zip(results, sidecar.read_text().splitlines(), strict=True):
                        item["spans"] = stages(json.loads(line), item["n"])
                print(json.dumps(dict(worker=digest(path.read_bytes()), guest=digest(args.guest.read_bytes()),
                                      profiled=profiled, cpus=cpus, setup=setup, rows=results)), flush=True)


if __name__ == "__main__":
    main()
