# Four-user BLAKE3 derivation

`user_kdf::derive4` computes four independent standard BLAKE3 derive-key
outputs from borrowed 32-byte secrets and 32-byte user IDs. The frozen example
protocol, application-domain requirements and general API are specified in
[USER-KDF](USER-KDF.md). Current prices belong in [best choices](../../best.md)
and the [measurement table](../../BENCHMARKS.md).

The helper loads each input's two 16-byte halves directly into message vectors,
without constructing joined 64-byte buffers. Checked public context words,
IV, counter zero, length 64 and root/material flags initialize the existing
seven-round compression. This changes the input path, not the hash construction.
No user secret or result is cached. Native builds use a scalar lane model;
the canonical Wasm build selects SIMD.

Owned message, state and output-word vectors are wiped with volatile stores and
a compiler fence. Inputs and returned keys remain caller-owned. Arithmetic,
rotations and addresses do not depend on secret values. Erasure does not promise
to remove every compiler or register temporary.

The benchmark pairs generic and direct methods using the same four-Vec layout,
raw inputs, output widths and checks. It covers distinct secrets and a shared
master with distinct IDs. Each call derives exactly its reported number of
keys; one to three remaining records use the existing generic scalar path.
Every complete output is checked against upstream portable derive-key.

Native checks and actual Wasm executions cover 100 keys, smaller batches,
nonmultiples of four and capacity 500. Matched profiles reconcile instruction
and page totals. Both paired methods pay the same page fees in the qualified
artifact. An earlier context constant occupied a separate heap region; later
linking moved it into an already-accessed region. That layout effect is recorded
[separately](../../research/experiments/blake3-context-pages/2026-10-25-linked-artifact-audit.json)
and must not be credited to the compression kernel.

The shared rounds, permutation and transpose follow pinned
[BLAKE3 1.8.7](https://github.com/BLAKE3-team/BLAKE3/tree/1.8.7).
Upstream licenses remain in `vendor/blake3`; original and modified file hashes
are in `provenance/blake3-user-simd.json`. The
[specification](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.tex)
and [public context-hash API](https://github.com/BLAKE3-team/BLAKE3/blob/1.8.7/src/hazmat.rs)
define the unchanged derive-key construction.
