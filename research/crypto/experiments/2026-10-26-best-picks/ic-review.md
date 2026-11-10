# R8 IC/Wasm source review

Read-only review of Newstack `99efe81337c003031001487dc4b2e5f7f0e7c220`, SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`, and `/srv/shared/ic`.
No builds, servers, runtime changes or new performance results.

`/home/devbox/.local/bin/pocket-ic explain --compact` identifies server 16.1.0,
binary SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`,
catalog `593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8`.
Its embedded complete `instruction_to_cost` text and full source-file hash match
the local `rs/embedders/src/wasm_utils/instrumentation.rs` exactly:
`da5f8f0637fe34d611755b5d89d6497458846aa15f8f9f148fa28318592c02da`.
Thus the prices below are confirmed in this binary's catalog, rather than
assumed from an unrelated checkout. This does not qualify unrun candidate code.

1. **Amortized packing can remove expensive nonconstant Poly1305 products.**
   `crypto/algo/symmetric/src/chacha_cohort/poly2.rs:49–52` uses full
   `i64x2.mul` for its 25 block products at lines 276–305. The block invariant
   at 269–275 bounds both multiplicands below 2^32: h < 2^28, r < 2^26,
   5r < 2^29. Pack `[a0,0,a1,0]` to low words `[a0,a1]` once per h limb per
   block, cache similarly packed r/s per key, then use exact unsigned widening
   products. IC `i64x2.mul` costs 4 versus widening 32→64 products at 1
   (`instrumentation.rs:775–779`); a shuffle costs 3 (`:607`), so shuffling
   both operands anew for each multiplication loses. Keep the carry fold at
   `poly2.rs:308` full width: d4>>26 can reach 35 bits under its stated bound.
   Owner notified; correctness, compiled output and complete N100 live opening
   cost must decide selection.

2. **Source-level arithmetic substitutions are unreliable without opcode review.**
   The shared Dalek SIMD reduction writes carry*19 as shifts/adds in
   `crypto/algo/curves/vendor/curve25519-dalek/src/backend/serial/wasm_simd128/field.rs:37`,
   but the frozen installed proof
   `crypto/bench/results/r4-ed25519-simd-valid-n100-m256-s3-20261025/simd128-proof.json:101–112,152–163`
   records two `i64x2.mul` instructions in each Fe multiply/square. Source
   add(x,x) similarly appears as `i32x4.shl` in that proof. The secp owner
   reports earlier constant widening-product attempts also canonicalized back
   into full-width multiplies. Do not repeat those trials merely on intrinsic
   spelling. For BLAKE3/ChaCha byte rotations, a one-input swizzle nominally
   costs 1 versus shuffle 3 (`instrumentation.rs:607,622`), but constant-mask
   canonicalization remains unverified here. Current targets are
   `crypto/algo/hash/src/blake_candidates/lanes.rs:132–140` and
   `crypto/algo/symmetric/src/chacha_cohort/simd.rs:12–18`.

3. **Remove hot aggregate copies before changing the runtime or counting allocations.**
   Original `memory.copy`/`memory.fill` cost 100 static plus the runtime byte
   length, confirmed by catalog rule `ic.wasm.bulk_length.v1` and
   `instrumentation.rs:527–535,1558–1574,1761–1785`. Returning or assigning
   large field/point aggregates can therefore charge more than just their
   load/store traffic when LLVM emits bulk copies. Output parameters and
   disjoint borrowed coordinates are appropriate algorithm-local candidates;
   inspect actual Wasm because source copies may already be elided. Scalar
   and vector Wasm64 loads/stores both cost 2 (`:474–501,579–604`), locals 1
   (`:512–518`), so register-resident scheduling can also matter without bulk
   copies. Preserve secret guards and erasure in such rewrites.

The existing measurement contract's page interpretation is correct:
`rs/memory_tracker/src/deterministic.rs:341–377` separately debits first access
and first dirty of aligned native 64 KiB regions. The compiled catalog confirms
80,000 each with the stated configuration and a new epoch per message. Stack,
host copies, inputs and scratch can share regions; neither fewer allocations
nor moving a first fault out of the body counter proves a whole-call saving.
No mistaken page-tax assumption was found in `crypto/research/measurement.md`.
