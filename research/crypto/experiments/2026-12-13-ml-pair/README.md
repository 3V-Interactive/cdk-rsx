# ML-DSA-44 fresh pairs with paired challenge sampling and deferred reduction

13 December 2026. **With the hash crate held fixed, 85 distinct signatures
used 2.96% less standalone Wasmtime fuel on wasm32 SIMD.** The
[existing pair verifier](../2026-12-13-pq-mldsa4/README.md) is the
control. Both revisions check 42 pairs and one single-key tail. The
one-key path improved by 0.04%. Preparing a key once still wins when
it signs two or more messages.

These probes measure verification of already staged records. The fuel totals
exclude grouping, input transport, host checks, workspace allocation,
cleanup and page fees. Testing the 20% authentication target and the
effect of a separate Keccak change requires matched installed calls.

## Changes and phase costs

The [pair verifier](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/pair.rs)
now hashes message representatives in parallel when the context lengths
match and the message lengths match. It also uses paired SHAKE256 to draw
one block from each commitment. If either sampler runs short, that lane starts its own streaming
sampler from the original commitment. Both signatures still have separate
messages, challenges, equations and comparison results. On the 36-byte
messages below this replaces four scalar permutations with two paired
ones. Each pair still computes 198 logical permutations.

The [matrix sampler](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128/packed.rs)
decodes four groups of 16 triples before testing the largest candidate.
On rejection, one bit per candidate identifies the gaps. Copying accepted
runs in order leaves room for the next group. The live length cannot
exceed the number of triples consumed. The scalar tail and short-prefix
replay still complete each polynomial. A trial with an inner loop for the
four groups raised the distinct N85 total by 159,512 fuel relative to the
same changes without the sampler. Explicit group calls and an out-of-line
sampler lowered it by about 621,000 instead.

Only the fresh pair defers reduction of transformed t1. The
[range argument](../../../../cdk-rsx/crates/crypto/mldsa/README.md#optional-simd128-transforms)
bounds the five products by 221q², below the signed Montgomery limit.
Prepared key coefficients retain their previous canonical representation.

The following values are mean exclusive fuel per pair over the first 84
distinct records, rounded to the nearest unit. A separate WABT text copy
of each module called a host fuel reader around the hash, decode and
transform calls. Within the row loop, markers separated matrix construction,
t1 unpacking, forward stages, the five-term product, inverse stages and
hint packing. The comparison interval began after the final hash and ended
after writing both verdict bits. Nested calls were attributed once.
Timing of block prepayment and the added markers can affect attribution.
The instrumented totals were 65,713,032 and 63,745,480. All workload totals
below use modules without fuel markers.

| Work per pair | Control | Candidate |
| --- | ---: | ---: |
| 16 paired SHAKE128 calls including output stores | 917,552 | 917,552 |
| Matrix sampling and row setup | 50,261 | 35,547 |
| Hash two encoded keys | 124,205 | 124,205 |
| Decode eight public polynomials | 8,936 | 8,936 |
| Transform eight public polynomials | 69,704 | 62,408 |
| Check hints and decode responses | 20,099 | 20,093 |
| Hash framed messages | 26,410 | 14,679 |
| Sample both challenges | 31,880 | 18,913 |
| Transform responses and challenges | 77,550 | 77,550 |
| Eight row products | 57,424 | 57,424 |
| Eight inverse transforms | 71,480 | 71,480 |
| Correct hints and encode high bits | 21,894 | 21,894 |
| Hash final transcripts | 86,313 | 86,313 |
| Compare both commitments and pack results | 88 | 74 |
| Remaining control flow | 800 | 682 |

Matrix SHAKE128 alone accounted for 58.64% of the instrumented control.
Its 80 paired permutations already occupy both lanes. Faster rejection
sampling changes how those output bytes are consumed.

## Matched workloads

For each population the host groups identical encoded keys in first-seen
order. It prepares each repeated key once and pairs remaining singletons
in input order, using a fresh preparation for an odd tail. Each result
was checked. Each revision starts with the same staged input on a fresh
instance and reuses one initialized workspace across all exports.

| Population | N32 control | N32 candidate | N85 control | N85 candidate |
| --- | ---: | ---: | ---: | ---: |
| One key | 8,150,516 | 8,142,578 | 20,588,529 | 20,580,538 |
| 13 interleaved keys | 15,795,014 | 15,709,444 | 28,236,639 | 28,151,016 |
| Three repeated keys plus singletons | 18,181,025 | 17,785,289 | 44,853,209 | 43,848,276 |
| Distinct keys | 25,008,672 | 24,269,314 | 66,568,722 | 64,595,603 |

A second build disabled SIMD for both ML-DSA and SHAKE. The two
revisions used identical fuel in all eight scalar cases.

| Population | Scalar N32 | Scalar N85 |
| --- | ---: | ---: |
| One key | 39,389,324 | 102,048,541 |
| 13 interleaved keys | 58,070,731 | 120,732,274 |
| Three repeated keys plus singletons | 67,407,174 | 170,539,250 |
| Distinct keys | 87,643,928 | 232,804,100 |

For this SIMD comparison, one key signs every message in the group.
The fresh path repeats key work for every pair and prepares the remaining
key for an odd tail. The prepared path pays for exactly one preparation.

| Signatures | Fresh control | Fresh candidate | Prepared control | Prepared candidate |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 874,593 | 866,686 | 874,593 | 866,686 |
| 2 | 1,568,364 | 1,519,430 | 1,108,823 | 1,100,915 |
| 3 | 2,442,735 | 2,385,894 | 1,343,593 | 1,335,684 |
| 85 | 66,752,397 | 64,688,558 | 20,588,529 | 20,580,538 |

For 85 distinct keys, preparing all 85 independently cost 74,131,430
and 73,549,926 fuel respectively. The pair advantage is separate from
the improvement over the existing pair implementation.

## Memory, latency and correctness

All four modules kept 31,522,816 bytes of linear memory. The caller supplies
28,736 bytes at 2 MiB. On a separate copy that tracked every stack-pointer
write, the largest observed depth over 42 valid SIMD pairs fell from 1,040
to 1,008 bytes. The single-key path stayed at 1,072. The SIMD example grew
by 4,979 bytes. Before each batch the host marked the workspace and stack
with 0xa5. The same 4 KiB regions differed after return on each revision.
At N32 distinct with SIMD, one stack region and six workspace regions
changed. The N85 tail and the grouped workloads at N32 and N85 changed
a seventh workspace region too. All scalar runs changed one stack region
and eight workspace regions. The N85 scalar stack depth stayed at 2,096
bytes on distinct keys. Comparing bytes after return misses writes restored
to the marker and cannot measure committed IC pages or host spills.

A Node 24.22.3 timing check used CPU 3 on a shared AMD Ryzen Threadripper
PRO 3975WX host. Twenty warmup pairs preceded 100 timed pairs with order
alternating. The N85 distinct median and nearest-rank p95 went from
4.406 / 5.594 to 4.330 / 5.417 ms. The prepared one-key figures went
from 1.388 / 1.440 to 1.383 / 1.434 ms. Timings include the JavaScript
loop, Wasm calls and verdict checks. The small differences on this shared
host give little evidence about replica latency.

The [tests](../../../../cdk-rsx/crates/crypto/mldsa/src/tests.rs) compare
per-lane results with upstream verification for valid inputs, wrong keys,
changed contexts and messages, malformed hints and lengths, two bad
commitments, mixed decoding and equation failures, odd tails, key replacement
and recovery. They cover equal-length frames on both sides of the SHAKE256
rate boundary and unequal lengths. The SIMD tests also force challenge
replay, move rejection runs over every position in the 280-triple prefix
and exercise the signed product extremes. Only the accepted prefix is live
before a short matrix entry is recomputed.

The native root suite passed on clean candidate source. Its results SHA-256
was `d5b8cb849745366a9aeef9ad7b9b9ff55d74d2c1904624fbdf4c13668ab123de`.
Native default and all-feature tests each passed 16 unit tests and the
compile-fail doctest. The wasm32 and wasm64 release test suites each
returned zero in Node with and without the transform feature. The initial
wasm64 host invocation supplied a BigInt for argc. Calling the exported
`main(0, 0n)` with its actual parameter types fixed the test driver.
Formatting and crate-only Clippy passed natively, and wasm32 Clippy passed
with the SDK-injected unused feature allowed.

For each raw SIMD module the host separately checked another 2,534
verdicts. It flipped a bit in the key seed, last key byte, message,
commitment or first response byte, or set the first or last hint endpoint
to 81. After each single mutation it restored the record and checked the
same pair again. It also changed both commitments together, restored
them, and ran all single mutations on the odd tail. Stack restoration,
input bytes and workspace canaries passed. This work covers public
verification only. Signing and the upstream implementation are unchanged.
Independent cryptographic review remains open.

## Reproduction

| Revision | Unified commit | SDK tree | ML-DSA tree |
| --- | --- | --- | --- |
| Control | `3bdf9caa6a47a7574bb1a965a0674ec2239ff3d5` | `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a` | `fc5a72387da62e3b96fa3dfadcb73c4d4bcc3521` |
| Candidate | `cf8ed1c14aacf2d4268d58338388b64bf6e50368` | `9a7ad7bbfd6ee57842769cfe1a7b1f211bc54345` | `d1614d7500ae390b57c4ea5626c8c19bd1640c49` |

Both used hash tree `c9762438bd9ec6df7e7dd350b43fe74798649861` and SDK
lockfile SHA-256 `e4b792bd764ee87522408093b5b8993c8f57e40f7b332f335fcbd28161e95c8b`.
Source `tools/env.sh` with private temporary, target and dependency paths.
Use nightly-2026-10-15, rustc `7df81381d027710708209f36b98d11b1c88f8d2e`,
LLVM 23.1.3, the SDK release profile and locked offline metadata. From
`cdk-rsx/` build the [example](../../../../cdk-rsx/crates/crypto/mldsa/examples/mldsa_workspace.rs)
with the following command.

```bash
cargo build --offline --locked --release -p cdk-rsx-crypto-mldsa \
  --target wasm32-unknown-unknown --all-features \
  -Zbuild-std=std,panic_abort --example mldsa_workspace
```

For the scalar probe use the same command with the SDK's wasm32 rustflags
in `RUSTFLAGS`, replacing `+simd128` with `-simd128` as in the
[earlier build](../../../../benches/crypto/pq/mldsa4/build.sh). Both
scalar modules passed `wasm2wat --disable-simd`. Disabling the transform
feature alone still permits SIMD in the hash crate.

| Example | Bytes | SHA-256 |
| --- | ---: | --- |
| SIMD control | 73,292 | `021a5ce5093b1a437fd347cbe716097673ac09f8d098a94b54f6ed1778882d1b` |
| SIMD candidate | 78,271 | `fab9a907d24b7d09378d85ab1987e4e93d7653193ea3decaf8759d6065d8b537` |
| Scalar control | 49,227 | `4bc7d4454040b7f2962fa27c4536955b87b7499f9f93d6743e61ce98fe65fdc2` |
| Scalar candidate | 49,222 | `45a07f9894ca7d7bd17635c6dd4fa6f18bc9325981ba513f6b5b540c4f36c769` |

Generate 85 records per population with the [deterministic OpenSSL
recipe](../2026-12-13-scratch-crypto/README.md#qualification-and-reproduction)
using OpenSSL 3.6.5. For zero-based row i, repeat 128+i for 36 message
bytes. Repeat the seed byte below 32 times. Take the first 32 records for
N32. The [OpenSSL corpus checker](../../../../benches/crypto/pq/corpus.mjs)
validated all claims before the comparison.

| Population | Seed byte | SHA-256 of concatenated records |
| --- | --- | --- |
| One key | 85 | `96d1b27778d0850e9ebd3e4a6ee2b9aebb41fb418e8f7980d9906265e6c91be4` |
| Interleaved | i mod 13 | `2c6bc7ce0364b5599a5f2ff8ef4b66bce867871cef3e4beba8ff0f17bd84daeb` |
| Mixed | i mod 3 for even i, i+10 otherwise | `e01bf3e53ea5c4c8f2e618c5445c3334d0920e9b025ee12daf57886e5f142cd3` |
| Distinct | i | `296a4d8d32f1c5649340006250d83e3268607f731f4b3b51852c0069ee396fbc` |

With Python 3.12.16 and Wasmtime 51.0.0, place records consecutively at
`__heap_base`, reset fuel to 100,000,000 before each export and sum the
consumed fuel. Call `pair` on pairs and `borrowed` for the first signature
of a group or the tail. For remaining records use the [internal workspace
export procedure](../2026-12-13-pq-mldsa3/README.md#reproduction) on a
temporary copy made with WABT 1.0.36. This skips the wrapper's readiness
test on repeated records. The distinct result also matched the original
module without extra exports.
