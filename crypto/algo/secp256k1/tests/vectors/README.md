# Pinned test inputs

`bip340.csv` contains all 19 official Bitcoin BIP340 vectors, imported unchanged
from Motoko compute plugins. The upstream download was made on 2026-10-12 and
normalized to LF. All acceptance verdicts and the eight supplied-secret exact
signatures are tested. Source:
[Bitcoin BIP340 vectors](https://github.com/bitcoin/bips/blob/master/bip-0340/test-vectors.csv).

`ecdsa-rfc6979.csv` contains eight independent python-ecdsa 0.19.2 answers
preserved in Showtime's Apache-2.0 experiment. Digests include zero, n-1, n and
the largest 256-bit value, exercising RFC6979 bits2octets. Both S signs, DER and
compressed public-key expectations are retained; the crate tests compact
signing/verification rather than adding a DER API.

`independent-ecdsa.csv` renders the 306 saved rows from Showtime's independent
Python integer-inversion and affine-group oracle corpus. Keys, digests,
signatures and expected verdicts are unchanged. It includes malformed input and
error ordering, digest/scalar boundaries, two key encodings, high-S twins,
infinity cancellation and four valid equations where R.x >= n. The original
JSON and rendered CSV hashes are pinned in [PROVENANCE.json](../../PROVENANCE.json).

These are synthetic public fixtures. Their deterministic signing secrets are
test data and must never be used for an account. The upstream BIP340
specification is BSD-2-Clause; associated code is offered under BSD-2-Clause OR
MIT OR CC0-1.0. Local experiment/oracle fixtures retain Apache-2.0 notices.
