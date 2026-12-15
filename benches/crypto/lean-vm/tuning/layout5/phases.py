#!/usr/bin/env python3
"""Compare the final constraint evaluation span against complete, unprofiled proofs."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path

from curve import SETS, corpus, run

PHASE = ["Prove", "Prove constraints", "Constraint evals"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("ordinary", "control", "candidate", "guest", "corpus", "out"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--workers", type=int, default=4)
    args = parser.parse_args()
    if args.workers != len(os.sched_getaffinity(0)):
        parser.error("pin the driver to one CPU per worker thread")
    arms = ("ordinary", "control", "candidate")
    digests = {k: sha256(getattr(args, k).read_bytes()).hexdigest() for k in arms}
    if len(set(digests.values())) != len(arms):
        parser.error("need three distinct binaries")
    data = corpus(args.corpus)
    args.out.mkdir(exist_ok=False)
    jobs = [(0, 256)] + [(s, n) for s in range(SETS) for n in (256, 281, 282)]
    results = run(args, data, arms, jobs, {}, phase_arms=arms[1:])
    for arm in arms[1:]:
        lines = (args.out / f"{arm}.jsonl").read_text().splitlines()
        for row, line in zip(results[arm], lines, strict=True):
            record = json.loads(line)
            if row["n"] != record["count"]:
                raise ValueError("phase count differs from worker reply")
            for name, path in (("prove", ["Prove"]), ("evaluation", PHASE)):
                span, = (span for span in record["spans"] if span["path"] == path)
                if span["calls"] != 1:
                    raise ValueError(f"expected a single {name} span")
                row[name] = span
    result = dict(binaries=digests, corpus=sha256(data).hexdigest(),
                  guest=sha256(args.guest.read_bytes()).hexdigest(), **results)
    (args.out / "phases.json").write_text(json.dumps(result, indent=2) + "\n")


if __name__ == "__main__":
    main()
