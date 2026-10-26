# Frozen source review: pass

26 October 2026. This is an independent source review, not a formal
cryptographic audit or an IC performance qualification. The initial discovered
carry failure and IC source identities are preserved in `initial-review.md`.

The carry blocker is fixed in both bounded MSM and four-column production by
using `ceil((S+2)/W)` windows. The original control entry retains its qualified
129/257 schedule. Source bounds reject every scalar exceeding S before recoding;
no high bits are truncated. The 33-byte encoding accommodates the maximum
258-bit requested schedule after rounding to supported W2..8 windows.

Independent Python checks pass 75,766 recoding cases over every S0..256 and
W2..8, including zero, maximal canonical values and random integers. Earlier
6,018 independent integer multiply/accumulate comparisons passed. Independent
hashlib reproduction matches both frozen t128/t160 Fiat–Shamir vectors.

Reviewed the root-owned native log `crypto/tmp/radix-20261026/native-fixed.log`:
57 batch and 62 secp tests pass. These include the fix, all six coefficient
bounds through W5/W6/W7/W8, both equation-separating attacks, original full-field
term comparison, official BIP340 vectors, canonical/noncanonical proof points,
odd Y, identity bytes, parameter/order/subset binding, producer equivalence and
the distinct N100 corpus. The implementation correctly accepts honest columns
under either verifier-selected t because honest columns satisfy every challenge.

The protocol separately checks reconstruction and the random relation. Its
standard statement preparation, exact integer coefficients, indexed challenge
derivation, canonical proof commitment and point decoding have no remaining
source blocker. The proof remains a derived experimental Fiat–Shamir adaptation;
fixed-statement statistical error does not become unconditional noninteractive
t-bit security. Grinding, commitments and outer batch acceptance assumptions
remain separate.

The benchmark query owns no root or prior-call preparation. Every incoming
signature receives an independent check, filter scratch retires, then accepted
records determine fresh weighted proof columns. The update receives the full
100 records and proof and recomputes the statement. Reported workspace bytes
explicitly exclude fixed protocol arrays, DTOs, compiler frames and allocator
metadata; whole native traces retain their page charges.

The host requires one completed actual query execution, exact module hash,
`not_applicable` disposition, available native counters/memory and complete
profile ledgers. Fixed-length unique query callers defeat the caller-keyed
replica query cache while retaining exact argument bytes. Query access charges
and update access-plus-dirty charges remain distinct. Whole-call counters are
authoritative; no body, filter, proof or page subtraction is performed.

Runtime gates remain with the root build/measurement owner: canonical installed
Wasm, actual query profile/ledger in the selected PocketIC binary, matched
control calls and complete runtime evidence. No build or server was run by
this reviewer.

Reviewed source SHA256s:

| File | SHA256 |
| --- | --- |
| `crypto/algo/batch/src/radix_certificate.rs` | `e9c567dec01504e2e6aa1e7e3c66fd16ccaaaa2c02d4a664dd231884094f6ed4` |
| `crypto/algo/batch/src/radix_certificate/tests.rs` | `626f05358814842da6a9e21b505899557755cfb406242c855d3052fd260b9f62` |
| `crypto/algo/batch/src/simd_msm.rs` | `a99b78c651633069d40b35aff4b2d45b42aaa428c5e3c80d6492136f810fede5` |
| `crypto/algo/secp256k1/vendor/k256/src/arithmetic/prepared/simd4/msm_points.rs` | `088ff679651322bf7f1eabb318dda2bb1aa0ff1854183201dea6f2c8df564d30` |
| `crypto/bench/canister/src/radix.rs` | `84ddad95a3628d5355e3b2d322d21d000af5e85ec4a292bf78cde0a667b289b7` |
| `crypto/bench/radix.mjs` | `756b59bf7343187a3bc3b596e0dda6b6a6c14ba9be26c4bd468cad0576c0b0af` |
| `crypto/bench/radix-query-profile.mjs` | `c57db53133f8e4b5450657efd097d0cc9776f1e44f2e0bbbb4e30786e42a6711` |
| `crypto/bench/radix-vectors.mjs` | `a426e0481c5fa62b222abf50eac71ec32b895e4a1894f7287f29b43c9774f517` |
