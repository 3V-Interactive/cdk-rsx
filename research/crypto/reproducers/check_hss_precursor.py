#!/usr/bin/env python3
"""Algebraic review of the published TCHES2025 shared-U construction.

This is a public-input research reproducer, not an Ed25519 verifier, an attack
on ePrint2026/663, a production implementation or a new security proof.
The inputs R,A,S below are RFC8032 section7.1's first published test vector.
No signing key is used. Half-EEA follows TCHES2025 Algorithm4 using exact Python
integers so the argument does not depend on a particular C implementation.
"""
from hashlib import sha256, sha512
import json

ORDER = 2**252 + 27742317777372353535851937790883648493
PUBLIC = bytes.fromhex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
R = bytes.fromhex("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155")
S = int.from_bytes(bytes.fromhex("5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"), "little")
H = int.from_bytes(sha512(R + PUBLIC).digest(), "little") % ORDER


def half_eea(modulus: int, v: int) -> tuple[int, int]:
    """Signed, division-free Algorithm4; nominal half-size stop is127 bits."""
    assert 0 < v < modulus
    r0, r1, t0, t1 = modulus, v, 0, 1
    for _ in range(1024):
        if abs(r1).bit_length() <= 127:
            assert (t1 * v - r1) % modulus == 0
            assert t1 % modulus != 0
            return r1, t1
        d = abs(r0).bit_length() - abs(r1).bit_length()
        assert d >= 0
        if (r0 < 0) == (r1 < 0):
            r, t = r0 - (r1 << d), t0 - (t1 << d)
        else:
            r, t = r0 + (r1 << d), t0 + (t1 << d)
        if abs(r).bit_length() > abs(r1).bit_length():
            r0, t0 = r, t
        else:
            r0, r1, t0, t1 = r1, r, t1, t
    raise AssertionError("Algorithm4 failed its conservative iteration bound")


def main() -> None:
    assert 1 < S < ORDER - 1 and H != 0
    # Change only S in two copies of a genuine signature. Both changes remain
    # canonical, while R,A,m and thus h are exactly equal. Each verification
    # residual is respectively +B and -B in the prime-order group.
    altered = [(S + 1).to_bytes(32, "little"), (S - 1).to_bytes(32, "little")]
    # Four records exercise the size at which the author implementation uses
    # its aggregate path: two modified copies and two genuine copies.
    transcript = (PUBLIC + R + altered[0] + PUBLIC + R + altered[1]
                  + (PUBLIC + R + S.to_bytes(32, "little")) * 2)
    examples = []
    for attempt in range(64):
        # Reproducible public test seeds. Testing both bound and independently
        # selected U shows that complete-transcript seeding cannot break the
        # equal-input -> equal-tau relation in the precursor construction.
        for bound in (False, True):
            seed = b"TCHES2025/shared-U/cancellation-review/v1" + attempt.to_bytes(4, "little")
            if bound:
                seed += transcript
            u = int.from_bytes(sha256(seed).digest(), "little") % (ORDER - 1) + 1
            v = H * pow(u, -1, ORDER) % ORDER
            pairs = [half_eea(ORDER, v) for _ in range(4)]
            assert pairs[0] == pairs[1]
            rho, tau = pairs[0]
            assert (tau * H - u * rho) % ORDER == 0
            # Original equations have zero residual. The modified equations
            # have coefficients +1 and -1 on B, and are individually nonzero.
            residuals = [1, ORDER - 1, 0, 0]
            assert all(residuals[:2])
            assert sum(pairs[i][1] * residuals[i] for i in range(4)) % ORDER == 0
            # Adding any genuine records with zero residual does not change
            # this identity, including the author's >3 batch entry point.
            if attempt == 0:
                examples.append({"transcript_bound_u": bound, "rho_bits": abs(rho).bit_length(), "tau_bits": abs(tau).bit_length()})
    print(json.dumps({
        "status": "shared-U precursor algebra accepts opposite duplicate-challenge residuals",
        "tested_u_values": 128,
        "batch_records": 4,
        "individually_invalid_records": 2,
        "aggregate_nonzero_residual": False,
        "examples": examples,
        "scope": "TCHES2025 Section4.2 Algorithm4/Equations10-12 only; 2026/663 unread",
    }, indent=2))


if __name__ == "__main__":
    main()
