#!/usr/bin/env python3
"""Independent Python integer/curve fixtures; this does not execute Rust."""
import hashlib
import json
from pathlib import Path
import random
import re
import sys

SOURCE = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent.parent / "protocol"
ORDER = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
FIELD = 2**256 - 2**32 - 977
GENERATOR = (
    0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
    0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8,
)
DOMAIN = b"newstack/BIP340/radix-certificate/secp256k1/v1/column-challenge"
TAG = hashlib.sha256(DOMAIN).digest()
MASK = 2**32 - 1


def coefficients(bits, challenge_bits, seed):
    return [
        int.from_bytes(
            hashlib.sha256(TAG + TAG + seed + j.to_bytes(4, "little")).digest()[: challenge_bits // 8],
            "big",
        )
        for j in range((256 + bits - 1) // bits)
    ]


def kernel(scalar, bits, challenge_bits, rs):
    digits = [(scalar >> (j * bits)) & (2**bits - 1) for j in range(len(rs))]
    if bits <= 28:
        products = [sum(d * ((r >> (32 * i)) & MASK) for d, r in zip(digits, rs)) for i in range(challenge_bits // 32)]
        carry = actual = 0
        for i, product in enumerate(products):
            value = product + carry
            assert value < 2**64
            actual |= (value & MASK) << (32 * i)
            carry = value >> 32
        assert carry < 2**32
        return actual | (carry << challenge_bits)
    words = [0] * 8
    for d, r in zip(digits, rs):
        carry = 0
        for i in range(5):
            value = ((r >> (32 * i)) & MASK) * d + words[i] + carry
            assert value < 2**64
            words[i], carry = value & MASK, value >> 32
        for i in range(5, 8):
            value = words[i] + carry
            words[i], carry = value & MASK, value >> 32
        assert carry == 0
    return sum(v << (32 * i) for i, v in enumerate(words))


def byte_shift_add(scalar, bits, rs):
    """The structurally independent byte-carry Rust-test oracle."""
    little = [0] * 32
    for column, coefficient in enumerate(rs):
        r = coefficient.to_bytes(32, "big")
        for bit in range(bits):
            position = column * bits + bit
            if position >= 256 or scalar & (1 << position) == 0:
                continue
            carry = 0
            for i in range(32):
                shifted = (r[31 - (i - bit // 8)] << (bit % 8)) if i >= bit // 8 else 0
                value = little[i] + (shifted & 255) + carry
                little[i] = value & 255
                carry = (shifted >> 8) + (value >> 8)
            assert carry == 0
    return int.from_bytes(bytes(little), "little")


def add(a, b):
    if a is None:
        return b
    if b is None:
        return a
    x, y = a
    u, v = b
    if x == u and (y + v) % FIELD == 0:
        return None
    slope = ((3 * x * x if a == b else v - y) * pow(2 * y if a == b else u - x, -1, FIELD)) % FIELD
    z = (slope * slope - x - u) % FIELD
    return z, (slope * (x - z) - y) % FIELD


def multiply(k, a=GENERATOR):
    out = None
    while k:
        if k & 1:
            out = add(out, a)
        a = add(a, a)
        k >>= 1
    return out


def checkpoint_hash(bits):
    count = (256 + bits - 1) // bits
    signed = lambda j: 0 if j % 5 == 0 else -(j + 1) if j % 3 == 0 else j + 1
    saved = [None] * (count - 2)
    k = signed(count - 1) % ORDER
    for j in range(count - 2, 0, -1):
        k = ((k << bits) + signed(j)) % ORDER
        saved[j - 1] = multiply(k)
    encoded = bytearray(64 * len(saved) + (len(saved) + 7) // 8)
    for i, point in enumerate(saved):
        if point is None:
            encoded[64 * len(saved) + i // 8] |= 1 << (i % 8)
        else:
            encoded[64 * i : 64 * i + 64] = point[0].to_bytes(32, "big") + point[1].to_bytes(32, "big")
    return hashlib.sha256(encoded).hexdigest()


def main():
    rng = random.Random(0x2026102704)
    cases = byte_cases = 0
    for b in range(8, 33):
        count = (256 + b - 1) // b
        top = 256 - b * (count - 1)
        maximum_digits = (count - 1) * (2**b - 1) + 2**top - 1
        assert (maximum_digits < 2**32) == (b <= 28)
        for t in (128, 160):
            for case in range(100):
                scalar = (0, 1, ORDER - 1, ORDER - 3)[case] if case < 4 else rng.randrange(ORDER)
                rs = [2**t - 1] * count if case < 5 else [rng.randrange(2**t) for _ in range(count)]
                expected = sum(((scalar >> (j * b)) & (2**b - 1)) * r for j, r in enumerate(rs))
                assert expected < 2 ** (t + b + (count - 1).bit_length())
                assert kernel(scalar, b, t, rs) == expected
                if case < 6:
                    assert byte_shift_add(scalar, b, rs) == expected
                    byte_cases += 1
                cases += 1

    tests = SOURCE / "crypto/algo/batch/src/radix_certificate"
    vectors = re.findall(r'\(\s*(16|20|28|29|32),\s*(128|160),\s*"([0-9a-f]{64})",?\s*\)', (tests / "coefficient_tests.rs").read_text())
    assert len(vectors) == 10
    for b, t, expected in vectors:
        b, t = int(b), int(t)
        actual = kernel(ORDER - 1, b, t, coefficients(b, t, bytes(range(32))))
        assert actual.to_bytes(32, "big").hex() == expected

    checkpoints = re.findall(r'\(\s*(8|16|20|28|29|32),\s*"([0-9a-f]{64})",?\s*\)', (tests / "checkpoints.rs").read_text())
    assert len(checkpoints) == 6
    for b, expected in checkpoints:
        assert checkpoint_hash(int(b)) == expected

    print(json.dumps({"scope": "Python integer/curve/source fixtures; no Rust execution", "result": "PASS", "coefficient_cases": cases, "byte_carry_cases": byte_cases, "fixed_coefficient_vectors": len(vectors), "independent_curve_vectors": len(checkpoints)}, indent=2))


if __name__ == "__main__":
    main()
