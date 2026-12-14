#!/usr/bin/env python3
"""Exercise both local reply formats against real leanVM proofs and signed records."""

import argparse
from io import BytesIO
from pathlib import Path
import subprocess

from worker import MAX_ISSUES, SCHEMES, RejectedBatch, prove, rejection


def cases(rows):
    for indices in ([0], [2], [4], [0, 2, 4]):
        bad = rows.copy()
        for i in indices:
            bad[i] = bad[i][:-1] + bytes([bad[i][-1] ^ 1])
        yield b"".join(bad), (indices, [], False)
    first, second, third = rows[:3]
    yield first + second + third + first + second, ([], [(0, 3), (1, 4)], False)
    changed = second[:-1] + bytes([second[-1] ^ 1])
    yield first + second + third + changed, ([3], [(1, 3)], False)
    for count in (MAX_ISSUES + 1, 500):
        yield first * count, ([], [(0, i + 1) for i in range(MAX_ISSUES)], count == 500)


def exercise(command, corpora, indexed, reference):
    mode = "--worker-indexed" if indexed else "--worker"
    with subprocess.Popen([*command, mode, "8"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as worker:
        for scheme, rows in corpora.items():
            valid = b"".join(rows)
            if not indexed:
                reference[scheme] = prove(worker, scheme, valid)
                if reference[scheme] is None:
                    raise AssertionError("rejected reference")
            for bad, expected in cases(rows):
                try:
                    result = prove(worker, scheme, bad)
                except RejectedBatch as error:
                    if not indexed or (error.invalid, error.duplicates, error.truncated) != expected:
                        raise
                else:
                    if indexed or result is not None:
                        raise AssertionError("wrong rejection frame")
                if prove(worker, scheme, valid) != reference[scheme]:
                    raise AssertionError("changed proof or claims after rejection")
        # A partial final record must fail closed with no partial output.
        worker.stdin.write(b"\x02\x01\x00" + corpora["xmss"][0][:-1])
        worker.stdin.close()
        if worker.stdout.read(1) or worker.wait() == 0:
            raise AssertionError("accepted truncated request")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("fixture", "guest", "sphincs", "xmss"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--prover", choices=("fast", "stable"), default="fast")
    args = parser.parse_args()
    for data, length in [(bytes(5), 66), (bytes(4), 5), (bytes(9), 9),
                         (b"\x01" + bytes(4), 5), (b"\x00\x00\x00\x05\x00", 5)]:
        try:
            rejection(BytesIO(data), length, 5)
        except (ValueError, EOFError):
            continue
        raise AssertionError("accepted malformed diagnostic")
    corpora = {}
    for scheme, (_, stride) in SCHEMES.items():
        with getattr(args, scheme).open("rb") as source:
            rows = [source.read(stride) for _ in range(5)]
        if len(rows[-1]) != stride:
            parser.error("need five signed records per scheme")
        corpora[scheme] = sorted(rows, reverse=True)
    reference = {}
    command = [args.fixture.resolve(), "--prover", args.prover, "--guest", args.guest]
    for indexed in (False, True):
        exercise(command, corpora, indexed, reference)


if __name__ == "__main__":
    main()
