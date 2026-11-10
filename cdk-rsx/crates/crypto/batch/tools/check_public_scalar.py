#!/usr/bin/env python3
"""Independent Python-integer oracle for the public radix-32 experiment.

No field/scalar crate, Rust output, or generated implementation is consulted.
The GLV constants match the documented basis in the pinned k256 mul.rs; Python
evaluates the complete products and signed differences without truncation.
"""

from __future__ import annotations

import argparse
import hashlib
from pathlib import Path

N = int("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141", 16)
LAMBDA = int("5363ad4cc05c30e0a5261c028812645a122e22ea20816678df02967c1b23bd72", 16)
A1 = int("3086d221a7d46bcde86c90e49284eb15", 16)
A2 = int("114ca50f7a8e2f3f657c1108d9d44cfd8", 16)
MINUS_B1 = int("e4437ed6010e88286f547fa90abfe4c3", 16)
G1 = int("3086d221a7d46bcde86c90e49284eb153daa8a1471e8ca7fe893209a45dbb031", 16)
G2 = int("e4437ed6010e88286f547fa90abfe4c4221208ac9df506c61571b4ae8ac47f71", 16)
DOMAIN = b"newstack/public-scalar/radix32/v1"


def row(a: int, b: int) -> str:
    assert 0 <= a < N and 0 <= b < N
    c1 = (a * G1 + 2**383) // 2**384
    c2 = (a * G2 + 2**383) // 2**384
    r1 = a - c1 * A1 - c2 * A2
    r2 = c1 * MINUS_B1 - c2 * A1
    assert abs(r1) < 2**128 and abs(r2) < 2**128
    assert (r1 + LAMBDA * r2) % N == a
    fields = [f"{a:064x}", f"{b:064x}", f"{a*b % N:064x}"]
    for value in [r1, r2]:
        fields += [str(int(value < 0)), f"{abs(value):032x}"]
    return ",".join(fields)


def corpus() -> str:
    pairs = [(a, b) for a in [0, 1, N - 1] for b in [0, 1, N - 1]]
    pairs += [(1 << bit, N - 1 - (1 << bit)) for bit in range(256)]
    for i in range(64):
        a = int.from_bytes(hashlib.sha256(DOMAIN + i.to_bytes(4, "little") + b"a").digest()) % N
        b = int.from_bytes(hashlib.sha256(DOMAIN + i.to_bytes(4, "little") + b"b").digest()) % N
        pairs.append((a, b))
    assert len(pairs) == 329
    return "a,b,product_mod_n,k1_negative,k1_magnitude,k2_negative,k2_magnitude\n" + "\n".join(
        row(a, b) for a, b in pairs
    ) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Regenerate the frozen vector file")
    args = parser.parse_args()
    target = Path(__file__).resolve().parents[1] / "tests/vectors/public-scalar.csv"
    expected = corpus().encode()
    if args.write:
        target.write_bytes(expected)
    assert target.read_bytes() == expected, "public scalar vectors do not match the integer oracle"
    print(f"329 independent public-scalar rows pass; SHA256 {hashlib.sha256(expected).hexdigest()}")


if __name__ == "__main__":
    main()
