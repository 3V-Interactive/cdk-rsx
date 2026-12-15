# RSX Crypto — post-quantum work plan

Which signature schemes can RSX verify efficiently in a replicated Wasm update?
**At what batch size does verifying one proof become cheaper than checking the
same signatures directly?**

Start four independent investigations. Use upstream implementations as controls
so work on signatures and proofs can begin before the optimized hash code lands.
Keep the standard algorithms usable independently of the experimental proof stack.

| Owner | First deliverable | Question to answer |
| --- | --- | --- |
| A · Hashes | Keccak-256 and SHAKE128/256 with scalar and Wasm SIMD128 comparisons | Which optimizations reduce the cost of a complete signature operation? |
| B · ML-DSA | ML-DSA-44 key generation, signing and direct verification | What is the cost of a standardized lattice signature with fresh and reused keys? |
| C · Hash-based signatures | Pinned leanSPHINCS implementation and direct verification fixtures | Can clients sign efficiently and can Wasm verify with bounded scratch? |
| D · Proofs | A standalone leanVM aggregate verifier and native proof fixtures | Can the full verifier fit in one replicated update and beat direct verification? |

One integration owner coordinates workspace manifests, lockfiles, benchmark
registration and shared builds. Each owner maintains their family code, tests
and benchmark cases. Follow the [crypto contributor guide](../../cdk-rsx/crates/crypto/AGENTS.md).

## Starting point

The [RSX crypto inventory](../../cdk-rsx/crates/crypto/docs/algorithms.md) was
checked at SDK v0.1.3 (`cbfad3116`) and `d120b1bb7`. Both have the same crypto
source tree. Reuse the [hash family](../../cdk-rsx/crates/crypto/hash/README.md),
[ML-KEM-512/768](../../cdk-rsx/crates/crypto/mlkem/README.md), X25519, KDFs and
AEADs. ML-KEM establishes a shared secret. The existing
[BIP340 batch certificate](../../cdk-rsx/crates/crypto/batch/README.md) is
curve-specific. All four signature families below and the PQ aggregate verifier
are new work.

| Initial parameter set | Public key | Signature | Status and reference |
| --- | ---: | ---: | --- |
| ML-DSA-44 | 1,312 B | 2,420 B | Standard, [FIPS 204](https://nvlpubs.nist.gov/nistpubs/fips/nist.fips.204.pdf) |
| SLH-DSA-SHAKE-128s | 32 B | 7,856 B | Standard, [FIPS 205](https://nvlpubs.nist.gov/nistpubs/fips/nist.fips.205.pdf) |
| leanSPHINCS | 36 B | 5,646 B | Experimental, [pinned source](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_sphincs/src/lib.rs) |
| leanXMSS | 36 B | 1,894 B | Experimental and stateful, [pinned source](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_xmss/src/lib.rs) |

Use leanVM revision `05d8a464e96ee79132fdfc3ca9323ea6b427f76f` throughout the
first comparison. Its two signature schemes take **36-byte messages**. Pin the
parameters, vectors, guest program and proof format together. A revision change
requires fresh interoperability checks and measurements.

## A. Keccak and SHAKE

- Preserve the existing Ethereum Keccak-256 API and bytes. Add streaming
  SHAKE128 and SHAKE256 with incremental absorb, explicit finalization and
  repeated squeeze into caller buffers. Keep each domain's padding distinct.
  Use [FIPS 202](https://csrc.nist.gov/pubs/fips/202/final) for SHAKE.
- Compare the existing backend with a scalar Keccak-f[1600] implementation,
  fixed-length paths and two independent permutations packed into SIMD128
  lanes. Include packing, tail handling and output copies in timings.
- Test empty inputs, split updates, rate boundaries and multi-block output.
  Confirm byte equality against independent vectors and check for regressions
  in Keccak-256 and ML-KEM before sharing an optimized backend.

## B. ML-DSA-44

- Start with a pinned, license-reviewed implementation of final FIPS 204.
  Provide checked key import, key generation, signing with explicit randomness,
  verification and context strings. Keep pure ML-DSA and any future HashML-DSA
  entry points distinct. Test both deterministic and hedged signing if exposed.
- Profile SHAKE expansion, sampling, polynomial transforms, modular reduction,
  matrix-vector products, decomposition, hints and packing. Compare streaming
  matrix generation with bounded per-call preparation for repeated public keys.
  ML-KEM's SIMD design is useful precedent. ML-DSA requires its own modulus,
  transform constants and arithmetic bounds.
- Cross-verify signatures in both directions with an independent implementation.
  Check context mismatches, malformed hints, norm bounds and noncanonical
  encodings. Report signing latency distributions including rejection sampling.

## C. leanSPHINCS and the standardized control

- Bring up leanSPHINCS verification first. Give D fixed valid and invalid
  vectors, then add key generation and signing on native and browser Wasm.
  Match upstream address encoding, message framing, truncation and tree heights.
- Profile FORS, WOTS+C, tree paths, randomizer search and rebuilding the top
  tree. Measure cold signing and signing with bounded prepared key material,
  including preparation cost, memory lifetime and secret erasure.
- Document the pinned limit of 340,000 distinct messages per key and the
  caller's responsibility for key rotation. Stateless signing still has a
  usage bound.
- Add SLH-DSA-SHAKE-128s as a separate standards-based comparison after the
  first screen. Share tested internals only where their byte contracts match.
  Keep the standard WOTS+ and experimental WOTS+C formats separate.

## D. Aggregate verification and proving

Generate a small leanSPHINCS proof with the upstream native prover. Verify it
with a standalone Rust verifier, install that verifier as Wasm and **measure
one complete update** before optimizing the prover. The pinned guest supports
leanSPHINCS and leanXMSS. ML-DSA and SLH-DSA would require different guest code
and separate security analysis.

1. **Isolate the verifier.** Build the [guest](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/aggregation/src/guest.rs)
   offline and compare its bytes and identity with upstream. Pin the expected
   program in the verifier. Exclude guest compilation, proving, thread pools
   and native CPU dispatch from the verifier build.
2. **Verify the expected statement.** The caller supplies the expected
   [claims](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/claims/src/lib.rs).
   Require exact scheme-specific, sorted, unique public-key/message pairs.
   Allow many distinct messages from one key. Reject empty requests, unexpected
   schemes, unrelated commitments and proofs for a subset of the expected set.
   The proof attests that each claimed key signed its corresponding message.
   Document that callers must bind order and multiplicity separately.
3. **Match the complete [aggregate check](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/aggregation/src/proof.rs).**
   Bind claims and deferred evaluation to the statement digest, verify execution
   against the pinned program and check the deferred bytecode evaluation.
   Test each check independently, including a changed final evaluation.
4. **Bound work before allocation.** Cap proof bytes, claim counts, dimensions,
   arithmetic and scratch. Reject malformed, truncated and trailing data. Test
   wrong keys, changed messages, duplicates, partial claims and wrong programs.
   Confirm the same workspace can verify a valid proof immediately after failure.
5. **Measure the prover separately.** After verifier feasibility, benchmark
   native parallel proving, worker count, peak RAM, cold and warm latency,
   recursive composition and browser Wasm feasibility. Account for the original
   signatures reaching the prover and all public inputs reaching the verifier.

Keep aggregation opt-in and experimental. The [upstream security statement](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f#security)
reports 125-bit classical and 62-bit quantum random-oracle-model soundness.
Assess the proof system independently of the signature scheme. Require a
documented security target and independent review before production use.

## Follow-up work

- **leanXMSS.** Start with verification and aggregate fixtures. A signer needs
  exclusive ownership and durable reservation of a fresh leaf before each
  signature. Burn interrupted reservations. Test concurrent callers, restart,
  rollback, cloned state and exhaustion. Keep signing experimental until the
  storage contract prevents index reuse. Label pruned test keys separately.
- **Hybrid key establishment.** Evaluate a pinned, reviewed ML-KEM-768 and
  X25519 hybrid specification using the existing [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final)
  backend. Verify the specified combiner, encodings, public-key checks and
  implicit rejection against independent vectors. Measure key generation,
  encapsulation and decapsulation separately from established-session AEAD.

## Acceptance and measurement

Use typed keys, canonical encodings, explicit caller-provided entropy, borrowed
inputs and bounded caller-owned scratch. Keep secret operations on reviewed
constant-time paths and erase sensitive temporaries. Document any residual
copies. Primitives must work independently of IC APIs and persistence.

Run known-answer and independent differential tests before optimizing. Record
upstream revisions, licenses and local changes. Test native Rust, browser
wasm32 and installed IC wasm64, with explicit wasm32 canister coverage where
supported. Report unsupported and unmeasured combinations.

Use the [crypto benchmark harness](../../benches/crypto/README.md) and
[RSX Profiler](../../docs/profiling.md). Keep operation fixtures in
`benches/crypto/cases` and IC measurement code in `benches/crypto/canister`.

| Dimension | Required comparison |
| --- | --- |
| Batch size | Use 100 operations for the SDK baseline. Sweep 1, 8, 16, 32, 64, 85, 128, 256 and 500 where feasible. The current harness caps a run at 500. |
| Key distribution | Distinct keys, one key signing many messages and mixed reuse. Count distinct claims. Keep identical inputs as a separate control. |
| Validation | Valid, invalid and mixed inputs. Measure early and late failures. Exclude cached verdicts from primary runs. |
| IC cost | Report body and whole-update instructions, page charges, dirty heap and stable pages, peak scratch, allocations, module size and encoded ingress/reply bytes. Separate staging, queries and updates. |
| Client and prover cost | Report hardware, threads, sample count, throughput, median and p95 latency, peak memory, proof bytes and public-input bytes. |

**Return one result per work package** with the exact source and artifact hashes,
reproduction commands, test coverage, before/after measurements, regressions
and remaining risks. For D, compare direct and aggregate verification of the
**same scheme, keys and messages**. Report the first measured batch size where
aggregation saves instructions, bytes and dirty pages separately. Include
preparation, proof inputs and end-to-end delay. Report any limit hit or lack
of a crossover in the measured range. Never extrapolate a successful run.
