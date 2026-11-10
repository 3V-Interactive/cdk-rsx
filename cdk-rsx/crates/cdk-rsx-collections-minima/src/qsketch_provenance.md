# QSketch provenance and scope

Independent implementation of Yiyan Qi, Rundong Li, Pinghui Wang, Yufang Sun
and Rui Xing, *QSketch: An Efficient Sketch for Weighted Cardinality Estimation
in Streams*, [arXiv:2406.19143v1](https://arxiv.org/abs/2406.19143v1), KDD 2024,
DOI [10.1145/3637528.3671695](https://doi.org/10.1145/3637528.3671695).
The mathematical state is equations (5)-(6), using independent per-register
exponential variates; estimation uses the truncated probability mass function
at the end of Section 4.2. This is QSketch, not QSketch-Dyn. The ordered
exponential-spacing acceleration is not implemented; observation is O(m).
Estimation scans once into a bounded 255-counter stack histogram and uses a
fixed 100-iteration bisection in log-cardinality. Merge is register-wise max.

The authors' linked [Rezerolird/QSketch](https://github.com/Rezerolird/QSketch)
reference was reviewed at commit `69a91a75be506c026b82a321c2f78370f22af1db`.
It has no repository license granting redistribution of qsketch.h. No code was
copied, translated or vendored. This Rust implementation was independently
written from the paper and retains the workspace's Apache-2.0 license. The
paper's arXiv record uses CC BY 4.0; no paper text or figures are reproduced.

Weights are finite positive immutable functions of canonical key identity,
provided by `ImmutableWeight`. They are never per-arrival balances. The rule
must be pure and its complete source/configuration pinned in its CONTRACT.
Equal keys across observations, upgrades and merge participants must have equal
weights. Invalid numeric weights reject before allocation or writes. This
bounded sketch cannot validate a dishonest weight-rule implementation by
remembering every original key. UnitWeight is supplied as a convenience.

Physical representation is one byte per register, rank+127, covering signed
ranks -127..=127; byte 255 is invalid. M is bounded to 16..=65536. Registers
start at -127 via zero-filled bytes and merge with max. Canonical FixedKey bytes
use the crate's pinned XXH64, then a framed LE key-hash/register pair with a
fixed domain seed produces a 52-bit midpoint uniform. Weight arithmetic uses
logarithms to avoid intermediate overflow/underflow even for subnormals. Upper
and lower complete censoring have explicit statuses. Statistical behavior
assumes uniform hashes; there is no adversarial bound. The immutable weight
contract, key encoding, hashing, register geometry and interpretation source are
all in CONTRACT. Immutable retained seeds must agree for merge. No provider,
workspace or ordinary-allocator collection is retained. Every allocated sketch
owns a complete aligned 64 KiB block, even for a small payload.

Native tests independently calculate quantized maxima and log likelihoods,
run heterogeneous-weight seeded ensembles, check exact overlapping union and
duplicate insensitivity, reject bad weights/configuration/foreign providers
without mutation, exercise numeric extremes/censoring and prove NyxusData
admission. Native tests do not qualify wasm64 lifecycle or actual IC costs.
