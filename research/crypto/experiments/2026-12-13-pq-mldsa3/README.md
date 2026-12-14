# ML-DSA-44 verification with signed SIMD128 butterflies

See the [installed IC comparison](../2026-12-13-pq-ic3/README.md) for whole
updates, including preparation, Wire decoding, page charges and cleanup.

13 December 2026. **Wasmtime fuel fell 4.25% for 100 fresh keys and
9.45% for 100 messages from one key on wasm64.** The corresponding wasm32
reductions were 4.17% and 9.30%. Both widths kept the same measured Wasm
stack depth and changed the same linear-memory regions. The standalone
binaries grew, and median host latency rose on both engines.

This screen starts with the [borrowed workspace](../2026-12-13-scratch-crypto/README.md)
and [previous SIMD verifier](../2026-12-13-pq-mldsa2/README.md). Both
sides enable `simd128-ntt` and use the same hash crate. As in the
[direct update study](../2026-12-13-scratch-direct/README.md), only an
installed comparison can establish IC instructions, dirty-page charges,
committed heap delta and end-to-end latency. No IC artifact was built
for this screen.

## Changes and bounds

The [public verification kernels](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128.rs)
use signed Shoup products. Centering each root lets its quotient fit
a signed lane. For R = 2³², q = 8,380,417 and |x| < R/2 the residual
lies in (−q/2, 3q/2), so the butterflies can subtract directly. The
[range argument](../../../../cdk-rsx/crates/crypto/mldsa/README.md#optional-simd128-transforms)
covers signed responses, all transform stages and final normalization.
The four response transforms and the challenge have magnitude below
13q in the byte workspace. The sum of the five signed terms in each
prepared row has magnitude below 65q² < Rq/2. Signed Montgomery cancellation
leaves magnitude below q, which the inverse consumes directly. The
public matrix and transformed public key remain canonical.

The four longest stages use sixteen vectors per iteration. Four explicit
column calls and four row calls let LLVM keep these values in Wasm locals.
The four shortest stages share a second pass over groups of sixteen
adjacent coefficients. Sharing the long stages across forward paths
saved about 2.8 kB in a development trial. In the wasm64 probe, one
canonical forward transform dropped from
10,587 to 8,672 fuel and the workspace transform from 9,953 to 7,764.

The [packed kernels](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128/packed.rs)
align ten-bit public coefficients with rounded Q15 multiplication and
18-bit responses with signed dot products. They check the strict norm
before using signed responses. For high bits, y = floor((x + 95231)/2048)
is at most 4,138. Rounded Q15 multiplication by 22,550 followed by a
six-bit shift computes floor((22550y + 16384)/2²¹). Since 22550 × 93 =
2²¹ − 2, the expression before flooring exceeds y/93 by less than 1/93.
The result is exact. Keeping rejected groups of 16 triples in a separate
function restored three vector loads on the usual matrix sampling path.
The scalar compaction order and short-lane replay stay unchanged.

A first sixteen-vector loop using array construction and dynamic indexing
raised wasm64 stack depth to 1,600 bytes and fresh-key fuel to 91,317,556.
The chosen explicit accesses removed that spill. Testing groups of 32
triples barely changed aggregate fuel and increased binary size. Sharing
one output array across all high-bit rows saved some fuel but added 16
bytes to the observed stack depth. Those variants were dropped.

## Matched standalone runs

The [OpenSSL corpus generator](../../../../benches/crypto/pq/corpus.mjs)
produced two sets of 100 distinct claims with 36-byte messages and empty
contexts. Each record contains exactly 1,312 public-key bytes, the message
and 2,420 signature bytes. All verdicts were checked. Each total includes
100 valid verifications and the stated number of paired preparations.
The fresh path called the [borrowed export](../../../../cdk-rsx/crates/crypto/mldsa/examples/mldsa_workspace.rs)
on every record. For one key it called that export once and then invoked
the same internal workspace verifier on the other 99 records. This skips
the Rust wrapper's readiness test on those 99 calls. Fuel excludes the
host loop, staging, allocation, cleanup, Wire and page charges.

| Width | Preparations | Base fuel | Candidate fuel | Reduction |
| --- | ---: | ---: | ---: | ---: |
| wasm64 | 100 | 91,076,063 | 87,209,356 | 4.25% |
| wasm64 | 1 | 26,707,314 | 24,182,558 | 9.45% |
| wasm32 | 100 | 91,004,869 | 87,214,062 | 4.17% |
| wasm32 | 1 | 26,623,802 | 24,147,325 | 9.30% |

The prepared bytes matched exactly across widths and revisions for all
101 keys. The concatenated 20,544-byte images hashed to
`ed24519f0ffbe1ebd3e73cb3a27d7dcf259ec6161f82251800f3382e6752e8f1`.
Each module also passed 2,000 untimed decisions across the 200 records.
The host changed a commitment bit, set the first hint endpoint to 81,
changed a message bit and set the first packed response to each of 78
and 262144 − 78. Every mutation failed and each immediately restored
record passed in the same workspace.

Stack depth and the span of changed stack bytes stayed at 1,504 / 1,488
bytes on wasm64 and 1,488 / 1,472 on wasm32. The caller still supplies a
28,736-byte workspace. A second check placed it at 2 MiB and prefilled
it and the stack with 0xa5. The 31,522,816-byte memories never grew.
After each valid batch, 4 KiB regions 263 and 512 through 518 differed
from the pre-call image on both builds. One is stack and seven are
workspace. All other bytes, including input and the unused workspace
tail, were unchanged. A comparison after return cannot detect stores
that restored the marker. The stack-pointer minimum came from a separate
instrumented copy following the [earlier method](../2026-12-13-scratch-crypto/README.md#qualification-and-reproduction).
Neither measure bounds host spills or worst-case inputs.

### Host timing

The following are median / p95 milliseconds per 100 valid claims on
an AMD Ryzen Threadripper PRO 3975WX, CPU 21, shared Linux host. The
host staged both corpora before timing. A temporary Wasm loop used the
same call sequence and returned the sum of all 100 verdicts. Every sum
was 100. Fuel metering was disabled. Each engine alternated the order of
the two revisions for 20 warmup pairs and 100 measured pairs. The median
averages the middle two samples and p95 is the 95th order statistic.

| Engine | Width | Keys | Base ms | Candidate ms |
| --- | --- | ---: | ---: | ---: |
| Wasmtime 51 | wasm64 | 100 | 6.310 / 6.552 | 6.380 / 6.625 |
| Wasmtime 51 | wasm64 | 1 | 1.782 / 1.892 | 1.831 / 1.951 |
| Wasmtime 51 | wasm32 | 100 | 5.628 / 6.051 | 5.721 / 6.094 |
| Wasmtime 51 | wasm32 | 1 | 1.565 / 1.620 | 1.646 / 1.698 |
| Node 24 | wasm64 | 100 | 5.145 / 5.576 | 5.190 / 5.631 |
| Node 24 | wasm64 | 1 | 1.454 / 1.595 | 1.497 / 1.639 |
| Node 24 | wasm32 | 100 | 5.034 / 5.436 | 5.049 / 5.423 |
| Node 24 | wasm32 | 1 | 1.444 / 1.521 | 1.466 / 1.547 |

## Sources and validation

| Revision | Unified commit | SDK Git tree | ML-DSA Git tree |
| --- | --- | --- | --- |
| Base | `3f616c6422059e05eef9dd518101f0fe7043ce38` | `403f2c30bf8870655307a093b44fc59f5519ad1b` | `670a3d0088071dcee039245f060d51e1bf9e5ec6` |
| Kernels | `cfdc0153da49d5874eb9ba04c9295614b62967ad` | `4088ad91787713c44e8dbc5d0ade535581d34365` | `6eb0f4459a23c5de14faaa1e2599b86fb616f187` |
| Q15 compile-time assertion | `04a81f0b2b372ea238228504f8e82e15a74463cd` | `cfcaa44cdc5fc2429b1145315d1293e4ce2d3b25` | `4720889ace249191be091c34a728a3b781b4a537` |

The assertion follow-up fixed a Clippy warning. Both standalone probes
and both SIMD test binaries were byte-identical across the two candidate
commits. The hash crate tree stayed `92d28d4ea90550e7d1ba1dfa3fd8eb59993900cb`,
and the SDK lock SHA-256 stayed
`13650003e95f46cabd9e29cd29b76923745d572dec931387ce412bfdc3b7ac1c`.
The compiler was nightly-2026-10-15 at
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, SDK target
flags, release thin LTO, one codegen unit, source-built standard library.
The host used Node 24.22.3, OpenSSL 3.6.5, WABT 1.0.36 and Python
Wasmtime 51.0.0.

| Import-free original module | Bytes | SHA-256 |
| --- | ---: | --- |
| Base wasm64 | 64,374 | `a1868fcd6d62473f31b22d2eee8a5c3adb7757c2a9a3e1a9f4f68b5b92228a9a` |
| Candidate wasm64 | 66,847 | `938606382d973166fe15e6c35ca93c5d75b62f4d3c9ea99b19a6b468ab50c669` |
| Base wasm32 | 59,784 | `01ad6104a03c64fd09ddce9c7d624afe5ce176697764d09a94d4ab0495b1170a` |
| Candidate wasm32 | 62,998 | `105ed662040648885eb3949ebc42f47018eb7bea281223254d00ce57c0414a84` |
| Candidate SIMD tests wasm64 | 960,509 | `a24bde553a5c26ddde5429d8864040588dbf23b430a720d04501f7e3986dca92` |
| Candidate SIMD tests wasm32 | 913,335 | `5f0c8f38f01b15d34a46520edb5bc79693a62bbbc3f51ece09411bad191ced05` |

The [root harness](../../../../docs/testing.md) passed
`native:cdk-rsx-crypto-mldsa` on clean, unchanged `04a81f0b2`, with
results SHA-256 `7b4f2c9b55056d511d6873613277f3d9f73e26694aaafae863b2b2d6b86a3668`.
The native default and feature-on suites each passed 14 tests and the
compile-fail doctest. The import-free Wasm suites each returned zero
under Node, with 20 tests for SIMD and 14 for feature-off on both widths.
The [differentials](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128/tests.rs)
check signed products and bounds, every basis vector in both transform
directions, all ten-bit values at each alignment, strict response norms,
sampler ordering and high-bit packing over all q residues. The shared
suite includes NIST vectors, independent RustCrypto checks, malformed
encodings and workspace recovery. Formatting and crate-only Clippy passed
with warnings denied, allowing the SDK-injected unused feature on Wasm.
No change to the API, signing, key generation, hash implementation or
dependency set was needed. These checks do not constitute a security audit.

## Reproduction

Use an exclusive target and temporary directory per checkout, source
`tools/env.sh`, prepare locked dependencies and run the [workspace
probe commands](../2026-12-13-scratch-crypto/README.md#qualification-and-reproduction)
from `cdk-rsx/` with only `-p cdk-rsx-crypto-mldsa`, `--example mldsa_workspace`
and `--lib` for tests. Repeat the test build without `--all-features`
for the scalar control. Run `node benches/crypto/pq/corpus.mjs ml-dsa-44 100 POP OUTPUT`
from the repository root once per population, then share those exact
files between all builds. New keys and signatures will differ. The
`distinct` and `one-key` SHA-256 values in this run were
`48ba72d6b966b2e147b63cc8ec756a1581b172716b3df1e208f6e99b281a544b`
and `fad15c61c85c2d9d786bedf57b3393b9bbd1748b5b92e3c885a563adbfdc0d70`.

For the fuel diagnostic, use `wasm2wat --enable-memory64` and expose the
internal `verify::verify` function on a disposable copy. Inspect the
`borrowed` call site first because this ABI is compiler-private. Reassemble
with `wasmtime.wat2wasm`, enable memory64 and fuel consumption, and reset
fuel to 10,000,000 before each call. Place each record at the exported
heap base p and set w = (p + 3768 + 15) rounded down to eight-byte alignment.
For a new key call `borrowed(p, w)`. For each remaining record of that key
call `verify(2, w, p+1312, 36, 1, 0, p+1348, 2420, w+20544)`. The first
argument selects workspace material. Sum the consumed fuel for these calls
only. The unmodified modules gave identical fresh-key totals. Use separate
copies for stack tracking and host timing.
