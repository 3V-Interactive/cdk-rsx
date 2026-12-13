# ML-DSA-44 public verification after the first SIMD128 transforms

On 13 December 2026, paired preparation and verification of 100 distinct
OpenSSL signatures used **31.1% less standalone Wasmtime fuel on wasm64**
with 100 keys and **47.5% less** with one key. Both comparisons use the
same hash crate, the same inputs and `simd128-ntt` on both revisions.

These are estimates of relative Wasm work. The probe excludes key sorting,
Wire, scratch allocation, ingress, replies and page charges. Wasmtime's
fuel schedule differs from IC pricing. Only the integration run can
establish installed instructions, latency, memory charges and any interaction
with separate hash changes. See the [earlier IC profiles](../2026-12-13-pq-ic/README.md)
and [direct workload](../../../../benches/crypto/pq/README.md).

## Source and controls

| Revision | Unified commit | SDK Git tree |
| --- | --- | --- |
| Prior opt-in NTT | `7d4e95842fb8fe7f3340d01ced449864a58f4e53` | `b69cb34b3b818f946834c9adb585e4d17c0f0ee3` |
| Fused public verifier | `8ae7c6149beaaff6cd943540a04111e144f5b63c` | `dee21f292e52f2bf9fe47fef8fb1f5a5d4cc4e3a` |

The [ML-DSA crate](../../../../cdk-rsx/crates/crypto/mldsa/) trees were
`cea55733bcc5771216ae007695aba5297493a78c` and
`3ee03cf094fab0728b587f2739ec7692b47ea299`. The hash tree stayed
`ffcc387ca1562bc9b7ff82cd6e735d13125c8043`. The SDK lock SHA-256 was
`88420d90898e43f17beeb5f853f81750be22c9ad21bce0f84ca494316453f704`.
Rust nightly-2026-10-15 at `7df81381d027710708209f36b98d11b1c88f8d2e`
used LLVM 23.1.3, the workspace release profile, thin LTO, one codegen
unit and SIMD128. Node 24.22.3 used OpenSSL 3.6.5. WABT was 1.0.36 and
the Python Wasmtime package was 51.0.0.

The upstream `fips204` verifier, key generation, signing, public entry
points and feature name are unchanged. The new kernels operate on public
data only. Native, feature-off and non-SIMD builds retain the scalar
polynomial kernels. The shared challenge sampler now reads whole SHAKE256
rate blocks. Every claim still runs the signature checks independently.
There is no verdict cache, signature batching or new input limit.

## What the emitted Wasm showed

The initial wasm64 release test binary used byte loads and a running bit
count to unpack each response. The prepared row wrote the biased product,
accumulated four more columns across separate loops and reduced from
memory. The vectorized portions used `i64x2.mul` with extended operands.
The high-bit loop still emitted scalar divisions and remainders per field.

- [Packed operations](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128/packed.rs)
  use bounded overlapping loads for 16 public coefficients in 20 bytes or
  eight response fields in 18 bytes. An early multiply by lane-specific
  powers of two emitted scalar extract, shift and replace sequences. Two
  shifts and bit selections kept the final alignment in vector lanes.
  A signed response lies in [−131071, 131072]. Rejecting any absolute value
  at least 131072 − 78 preserves the strict norm check before conversion
  to a canonical residue.
- Each paired prefix supplies 280 triples. Mask the top bit and test
  groups of 16 for values at least q. When any candidate fails, compact
  that group in order with the scalar sampler. After 256 candidates the
  remaining 24 cover rejections. A still-short lane independently replays
  its full SHAKE128 stream from byte zero. No accepted sibling is lost.
- [Row arithmetic and transforms](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128.rs)
  keep four coefficient sums in registers across the five products.
  The emitted prepared loop contains five pairs of unsigned low and high
  widening multiplies. LLVM still lowered the constant-q cancellation
  products to two `i64x2.mul` operations. With R = 2³² and q = 8,380,417,
  q² − c·t + Σ aⱼ·zⱼ lies in [0, 5q²) ⊂ [0, Rq). Adding m·q for
  m = −x·q⁻¹ mod R cancels the low word and leaves less than 2Rq < 2⁶⁴.
  One subtraction canonicalizes the high word.
- Each pair of longer NTT stages reuses four vectors across both stages.
  The last inverse sum uses R/256 and the difference uses the last root
  times R/256 modulo q. Both inputs are below 256q < R. The original
  [Shoup bounds](../../../../cdk-rsx/crates/crypto/mldsa/README.md#optional-simd128-transforms)
  apply. The final inverse scaling pass disappeared. Counting static
  `v128.store` sites in the wasm64 forward and inverse functions gave
  86 and 87 before, 14 and 14 after. Loop trip counts differ.
- Validated hint indices are unique per row. Only those coefficients
  need scalar correction. Replacing them by the corrected high part
  times 190,464 makes the common packing pass exact. For other coefficients,
  y = floor((x + 95,231)/2048) ≤ 4138. Since 5638·93 − 2¹⁹ = 46 and
  4138·46 < 2¹⁹, floor(y·5638/2¹⁹) equals floor(y/93). Map 44 to zero.
  Signed dot products join pairs of six-bit fields, then pairs of 12-bit
  values. All inputs to the second dot product fit signed 16-bit lanes.
- The opt-in verifier uses the SDK's lazy SHAKE256 reader for the challenge
  stream, final digest and single-block message representative. The
  64-byte key digest and two framing bytes leave 69 bytes for context
  plus message before padding. A trial routing all message sizes through
  the SDK reader increased fuel on an 8,192-byte changed-message check.
  Multi-block representatives and key hashing retain RustCrypto.
  Challenge sampling consumes signs only once and keeps drawing from
  the same stream across any number of position rejections.

The prepared key and caller scratch still occupy 20,544 and 8,192 bytes.
The long-root table grew from 512 to 2,048 source bytes to store vector
broadcasts. The paired buffers remain two 840-byte arrays. In the wasm64
test binaries the immediate stack-pointer decrements changed from 22,704
to 22,640 bytes in paired preparation and from 1,440 to 1,280 in the
verifier. Those are single frames. Callees, spills and peak stack usage
require separate accounting.

## Standalone checks and fuel

The clean [root harness](../../../../docs/testing.md) passed 12 native tests
on the implementation commit with unchanged source. Its results SHA-256 was
`5d5749d4b37bca21b957fb4e301137b9cd72ea8bead33dab8c967d3bb6a1d868`.
The native feature-on suite, formatting and crate-only Clippy with warnings
denied on native and SIMD wasm64 passed. Both import-free Wasm widths ran
the 18-test opt-in suite and the feature-off suite under Node. A separate
wasm32 build passed with the feature enabled and `-Ctarget-feature=-simd128`.
The [SIMD differentials](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128/tests.rs)
cover both transform directions, signed row equations at extremes and on
seeded values, strict norm boundaries in all lanes, rejection counts through
an entirely rejected prefix and packed high bits over all q residues.
Shared tests force challenge refills and short matrix lanes, check both
sides of the one-block message boundary, exercise malformed encodings and
reuse scratch immediately after rejection. NIST and independent RustCrypto
checks remain part of the suite.

| Binary | Base SHA-256 | Candidate SHA-256 |
| --- | --- | --- |
| SIMD wasm32 | `d7ab70499bfe0f23648266cf84a47414763b5cf5752a5e775bcada3d8ea7c7e3` | `2544f9579d639b4bffbd1f8279ee5158204259f9de22ed711ba0d4f1956f04f1` |
| SIMD wasm64 | `24e54a6fa3779a2d7cdbd1fc16bd130e4f14ee72f2af76b058b07aa728ee2963` | `1c9f0100ec49fe4f5e5822fcd6b4930f052e1e483e870b3d414921e02386e0e1` |
| Probe wasm32 | `5452c6402a5850eaf648be0c12ef21557b26af71788da252458218047a3b007f` | `53694b931094a3e22eb047c473beaa1a32acb27c920c5fc506feb69cfe7e9449` |
| Probe wasm64 | `0e986dc3345cc94ca528848e8a19c3b03dacb55f867ef0b18ac06696a0f5e51b` | `ea32ca29b2159fadd08da0ebfe6d83a7c6d4ca673d033b5249326cfb83642fc2` |

The [corpus generator](../../../../benches/crypto/pq/corpus.mjs) supplied
100 distinct keys and 100 messages signed with one key, each with a
36-byte message and empty context. The input SHA-256 values were
`de670daa1ff18f4ae75b9e175b1e0b3a0849034c586d454d5e73e7609ba1d399`
and `55211e57098fb1539112c63e86494cfc04f0ccec794ad16eeb700bd4e58f600b`.
For each width the two revisions produced byte-identical complete prepared
objects for all 101 preparations. A separate Node comparison checked both
streaming and prepared paths in both revisions. For each row it checked
acceptance, changed commitment, hint endpoint 81, packed response 78,
packed response 262144 − 78 and acceptance again. All 4,800 decisions per
width matched expectations.

| Width | Keys | Base preparation | New preparation | Base verification | New verification | Total fuel reduction |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| wasm32 | 100 | 102,122,070 | 78,976,798 | 49,914,648 | 26,281,546 | 30.8% |
| wasm32 | 1 | 1,021,226 | 789,872 | 49,912,998 | 26,275,552 | 46.9% |
| wasm64 | 100 | 102,313,270 | 78,951,598 | 50,643,954 | 26,365,474 | 31.1% |
| wasm64 | 1 | 1,023,138 | 789,620 | 50,641,443 | 26,359,236 | 47.5% |

Fuel includes the actual 100 or one paired preparations and 100 first
valid prepared verifications. Separate changed-commitment and restored
valid calls checked rejection and recovery. No host copying, extra checks
or controls enter the totals. A larger relative saving with key reuse
is plausible since paired Keccak remains a substantial fresh-key cost.
No IC instruction conversion or production security qualification follows.

## Reproduction

Use an exclusive target and temporary directory, source `tools/env.sh`
and prepare locked dependencies as in the
[initial study](../2026-12-13-pq-mldsa/README.md#correctness-and-reproduction).
For each width, add `RUSTFLAGS="-Ctarget-feature=+simd128"` and
`--features simd128-ntt` to that standalone release test build. Run the
unmodified test module with Node before instrumenting a copy. For each
population run `node benches/crypto/pq/corpus.mjs ml-dsa-44 100 POP OUTPUT`
once. Reuse its exact file across both revisions. Newly generated keys
will differ.

For this diagnostic, use `wasm2wat --enable-memory64` and
`wat2wasm --enable-memory64` to expose just the existing
`PublicKey::prepare_paired` and `verify::verify` functions as additional
exports on copies. Check the call sites in the disassembly before relying
on this compiler-private ABI. Wasmtime used fuel consumption and memory64
enabled. Grow memory by one 64 KiB page before metering. Relative to the
page base, write each 3,768-byte record at zero, reserve the prepared key
at 4096 and scratch at 32768. Call paired preparation with the destination
and key pointers once per distinct key. Pass the verifier the prepared
discriminant 1, prepared pointer, message pointer at offset 1312, length
36, the same pointer with context length zero, signature pointer at offset
1348, length 2420 and scratch pointer. Measure fuel consumed per export
with a fresh 10,000,000-unit allowance. Check the first verdict, flip bit
zero of the first signature byte, check rejection and restore for a final
positive check. All artifacts and probe copies were disposable.
