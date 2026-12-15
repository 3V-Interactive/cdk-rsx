#!/usr/bin/env python3
"""Compare two leanVM workers on the Keccak experiment's alternating signed prefixes."""

import argparse
import hashlib
import json
from pathlib import Path
import resource
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "fixture"))
from worker import SCHEMES, prove, worker_environment


def cpu_ns(pid):
    # Linux per-process CPU clock, including the prover's pool threads.
    return time.clock_gettime_ns((~pid << 3) | 2)


def high_water_kib(pid):
    status = Path(f"/proc/{pid}/status").read_text().splitlines()
    return int(next(line.split()[1] for line in status if line.startswith("VmHWM:")))


def jobs(args):
    packets = []
    for scheme, sizes in [
        ("xmss", [32, 100, 256, 281, 282, 400, 500, 32]),
        ("sphincs", [32, 100]),
    ]:
        stride = SCHEMES[scheme][1]
        with getattr(args, scheme).open("rb") as src:
            for window in range(3):
                block = src.read(500 * stride)
                if len(block) != 500 * stride:
                    raise ValueError(f"{scheme} needs three 500-record windows")
                for count in sizes:
                    packets.append((scheme, count, window, block[:count * stride]))
    return [packets[2], *packets]  # One cold N256 job per process.


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("control", "candidate", "guest", "xmss", "sphincs"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    resource.setrlimit(resource.RLIMIT_AS, (16 << 30, 16 << 30))
    batches = jobs(args)
    expected = {}
    for trial, arm in enumerate(("control", "candidate", "candidate", "control")):
        executable = getattr(args, arm).resolve()
        cmd = [executable, "--prover", "fast", "--guest", args.guest, "--worker-indexed", "4"]
        env = worker_environment(True)
        with subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env) as worker:
            for index, (scheme, count, window, records) in enumerate(batches):
                key = (scheme, count, window)
                cpu = cpu_ns(worker.pid)
                start = time.perf_counter_ns()
                reply = prove(worker, scheme, records)
                elapsed_ns = time.perf_counter_ns() - start
                process_ns = cpu_ns(worker.pid) - cpu
                if reply is None or expected.setdefault(key, reply) != reply:
                    raise ValueError(f"{arm} rejected or changed the claim set or proof for {key}")
                claims, proof = reply
                print(json.dumps(dict(
                    trial=trial, arm=arm, index=index, cold=index == 0,
                    scheme=scheme, count=count, window=window,
                    elapsed_ns=elapsed_ns, process_ns=process_ns,
                    high_water_kib=high_water_kib(worker.pid), proof_bytes=len(proof),
                    sha256=hashlib.sha256(claims + proof).hexdigest(),
                )), flush=True)
            worker.stdin.close()
            if worker.stdout.read(1) or worker.wait():
                raise RuntimeError(f"{arm} failed to shut down cleanly")


if __name__ == "__main__":
    main()
