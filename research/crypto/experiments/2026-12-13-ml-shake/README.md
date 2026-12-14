# Paired SHAKE in ML-DSA-44 verification

13 December 2026. In the [standalone hash probe](../../../../benches/crypto/cases/src/keccak/shape_probe.rs),
the estimated cost of expanding two 34-byte SHAKE128 inputs to 840 bytes
each fell **2.95% on wasm32 and 3.11% on wasm64**. The module grew about
19 KB. Node results varied across modules, and streaming median time
rose. These tests cover the hash crate. Selection for the
[paired verifier](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/pair.rs)
requires matched installed calls with the same keys, messages and verdicts.

## What changed

The [full permutation](../../../../cdk-rsx/crates/crypto/hash/src/keccak/permutation.rs)
uses the [short prefix's rotation identity](../2026-12-13-pq-sphincs3/README.md#what-changed).
A common rotation commutes with θ, π and χ. Add 44 bits to ρ in the first
round of a pair and rotate its ι constant by 44 at compile time. Add 20
bits to ρ in the next round, restoring the ordinary orientation before
the second ι. All 24 rounds run in two groups of twelve. In each group
WABT shows 300 AND-NOTs, 312 pairs of SIMD shifts, 36 byte shuffles and
12 splat loads of constants. Across 24 rounds this replaces 24 shift pairs
with 24 shuffles. Each shuffle stays within its own 64-bit half.

The [fixed sponge](../../../../cdk-rsx/crates/crypto/hash/src/keccak/sponge.rs)
packs four complete words and the final two bytes with the SHAKE suffix.
The high bit of word 20 closes the 168-byte rate. Five successive
permutations write 21 words per lane per block into the original buffers.
The final wipe covers all 25 paired words. Inlining the rounds here keeps
some words live across blocks. The optimized Wasm still transfers words
through linear memory. In the shared wasm32 probe the matrix function
contains 19 full vector loads of state and 42 scalar loads of output
words. In the smaller probe below the same source emits no full vector
loads of state and just five scalar loads of output words.

For a fixed paired input of at least one rate block and a multiple of
eight bytes, the sponge XORs whole words in each complete block, then the
remaining words. An exact multiple of the rate still needs a separate
padding block. This covers the 1,312-byte public keys and 832-byte final
transcripts. Scalar and emulated pairs retain the old dispatch. The patch
keeps the existing API, features, dependencies, input order, sampler
fallback and ML-DSA workspace.

## Standalone estimates and stack

One invocation processes two complete independent outputs. The
[estimator](../../../../benches/crypto/cases/src/keccak/estimate.rs) counts
the executed Wasm operators with the [reviewed instruction weights](../2026-12-13-pq-keccak2/README.md#ic-source-review),
function entries and dynamic bulk lengths. The catalog and function digest
checks passed against the previously reviewed PocketIC 16.1.0 binary
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
No replica ran. Estimates exclude block prepayment, IC APIs and page fees.
They cannot determine committed pages or the cost of a complete update.

| Pair and target | Estimated instructions, control → candidate | Linear stack bytes, control → candidate | Node median / p95 ns, control → candidate |
| --- | ---: | ---: | ---: |
| Fixed wasm32 | 64,583 → 62,677 | 448 → 400 | 3,772 / 4,915 → 3,762 / 4,753 |
| Fixed wasm64 | 65,472 → 63,434 | 464 → 416 | 3,930 / 5,473 → 3,884 / 5,354 |
| Stream wasm32 | 66,213 → 65,303 | 1,264 → 1,264 | 3,522 / 4,785 → 3,619 / 5,004 |
| Stream wasm64 | 67,143 → 66,213 | 1,264 → 1,264 | 3,919 / 4,815 → 3,983 / 4,982 |

The stream uses one update and one read. Keccak-256 at 58 and 76 bytes
and SHAKE256 at 64 and 80 bytes to 16 were unchanged in estimated cost.
A separate WABT round trip tracked the minimum linear stack pointer after
each write as in the [ML-DSA probe](../../../../benches/crypto/pq/mldsa4/measure.py).
It excludes engine stack, registers and any storage below that pointer.

The [timing driver](../../../../benches/crypto/cases/src/keccak/estimate.mjs)
ran on logical CPU 17 of a shared AMD Ryzen Threadripper PRO 3975WX.
Each of five Node processes per width alternated the original modules
over a warmup and 21 measured samples of 4,000 pairs on the same inputs.
The table reports the medians of the five process medians and five
nearest-rank p95s. The JS loop and calls are included. Shared-host noise
was large relative to the median differences.

In development, replacing six ordinary rounds with three rotated pairs per
group gave 64,163 on the fixed wasm32 case. Inlining the five blocks with
indexed output slices gave 63,384 for groups of six, 63,229 for eight and
63,074 for twelve. The candidate pre-rotates the constants and advances
output block iterators. Prior [fully unrolled rounds](../2026-12-13-pq-ic3/README.md#why-the-fully-unrolled-keccak-candidate-lost)
increased installed costs, so this experiment kept the loop.

## Independent invocation checks

A smaller module exposes the three fixed hashes the verifier needs
for a pair of fresh keys. The estimates include each complete call.
Inlining changes with the caller. Compare revisions within a row.
The longer paired hashes saved 8.68–9.70% on SIMD. Both scalar pair
controls had unchanged estimates across all three calls.

| Pair, bytes per lane | wasm32 SIMD | wasm64 SIMD | wasm32 scalar, both | wasm64 scalar, both |
| --- | ---: | ---: | ---: | ---: |
| SHAKE128 34 → 840 | 64,476 → 62,035 | 65,327 → 62,680 | 110,271 | 111,546 |
| SHAKE256 1,312 → 64 | 139,623 → 126,545 | 141,759 → 128,008 | 221,723 | 224,316 |
| SHAKE256 832 → 32 | 97,049 → 88,629 | 98,464 → 89,614 | 154,510 | 156,262 |

I also timed these smaller SIMD modules on CPU 17 with the same five-process
method. The matrix median rose on both widths. These results and the
larger probe give no consistent evidence for a latency improvement.
The table gives median / p95 nanoseconds per pair. Samples used 4,000
matrix pairs, 2,000 key pairs and 3,000 transcript pairs.

| Pair | wasm32, control → candidate | wasm64, control → candidate |
| --- | ---: | ---: |
| Matrix | 3,607 / 4,873 → 3,678 / 4,521 | 3,621 / 4,930 → 3,724 / 4,221 |
| Key | 7,298 / 9,629 → 7,206 / 9,307 | 7,911 / 10,265 → 7,904 / 9,487 |
| Transcript | 5,188 / 7,362 → 5,299 / 6,475 | 5,298 / 6,657 → 5,297 / 6,936 |

The SIMD module grew from 33,313 to 36,505 bytes on wasm32 and from
37,575 to 38,809 on wasm64. In both, matrix stack depth fell from 432 to
400 bytes. Both SHAKE256 calls used 416 bytes, down from 432 on wasm32
and 448 on wasm64. After filling the stack region with `0x5a` and running
the candidate matrix function, the 400 bytes starting at the observed
low pointer were zero on both widths in both probes. This check covers
the owned state only. It cannot cover all compiler copies or registers.

For each shape, module and width, Node OpenSSL checked both complete
outputs on 256 pairs in the original and metered modules. Inputs included
equal messages, messages differing only in the last byte, different
prefixes with equal final indices, and distinct deterministic byte patterns.
Buffer offsets covered 16 alignments. Inputs and both guard bytes around the
outputs stayed intact. The scalar modules passed
`wasm-validate --enable-memory64 --disable-simd`. Testing the entire hash
crate with only `-simd128` on wasm32 still emitted SIMD operations elsewhere
in the test binary. The smaller modules isolate scalar SHAKE.

### Reproducing the three-hash module

To reproduce the smaller module, use the same release profile as the
shared probe, a fresh Rust 2024 `cdylib` called `long-shake`, and only
the local hash dependency with default features. Start its private lock
from the SDK lock and resolve offline, then build locked on both widths,
once per target feature `+simd128` and `-simd128`. Use the same
[export macro](../../../../benches/crypto/cases/src/keccak/shape_probe.rs)
with the three names and sizes below, omitting the verification adapter
and all other functions except `slot`. Increase each slot to 4,096 bytes
for unaligned inputs. Allocate the two slots outside the meter and
reset the counter before each call.

```rust
shake!(matrix, 34, 840, shake128x2_fixed);
shake!(key, 1312, 64, shake256x2_fixed);
shake!(transcript, 832, 32, shake256x2_fixed);
```

### Regression tests

The [crate tests](../../../../cdk-rsx/crates/crypto/hash/src/keccak/tests.rs)
compare all 25 paired words with scalar states after each of five
permutations, even on native hosts. Independent RustCrypto checks cover
839, 840 and 841 output bytes, exact-rate multiples, keys and transcripts.
Native default and no-default-feature runs passed all 51 tests and one
doctest. The root native suite passed on the clean test commit.
The Wasm tests used `cargo test --lib --release --no-run` with
`-Zbuild-std=std,panic_abort,test`. Node ran the generated test binaries
with `main(0, 0)` on wasm32 and `main(0, 0n)` on wasm64. Both SIMD runs
passed. To disable SIMD throughout the test binary, I used both
`--no-default-features` and `RUSTFLAGS="-C target-feature=-simd128"`.
Both widths passed the full test suite and WABT validation with
`--enable-memory64 --disable-simd` under those settings.
Native and wasm32 Clippy reported existing chunk and divisibility
warnings outside the changed files. There was no cryptographic audit.

## Source and reproduction

| Source | Unified commit | SDK tree | Hash tree |
| --- | --- | --- | --- |
| Control | `3bdf9caa6a47a7574bb1a965a0674ec2239ff3d5` | `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a` | `c9762438bd9ec6df7e7dd350b43fe74798649861` |
| Candidate | `769479579478f6a669447c75e08677f9d9df4fcd` | `e7a5c6ecde06135ba0c8e9d0a3aab7b1056a5d5a` | `7e36b4d1aeab229a4344f264c825e594f6f37c3b` |
| Added tests | `c862ede4eb63bddc3ea7a3121c48fd17af79b52d` | `c0e8e16dda787a3374621f3e4843595717a7a42b` | `e6826b9bd0ab6679cddee836d9dccd7a0143f15e` |

Both variants used the same SDK lockfile, SHA-256
`e4b792bd764ee87522408093b5b8993c8f57e40f7b332f335fcbd28161e95c8b`,
and local BLAKE3 tree `8462d7b7347a587388064c40401053b13295ecb7`.
The shared probe tree was `15a2426fbf24ed3b4013225105aa39cef44fce05`
with benchmark API tree `636ff435905b127f40e4262f2b4688246d7f2110`.
The isolated shared probe and meter locks had SHA-256
`d0d6508d93a72b6130ea21a46d3653ffb5cb624a2ea0c69e97dde112c1036b34`
and `eacccd6356710992aedf27b196db447f6e4f248fedf11c9c0c257795a5b53421`.
The three-hash probe lock had SHA-256
`b8684d9423c8579d844dc84b5b762685b749d28f274fcefd3768147bc57a7366`.
Rust nightly-2026-10-15 was `7df81381d027710708209f36b98d11b1c88f8d2e`,
LLVM 23.1.3. WABT was 1.0.36, Node v24.22.3 and Node OpenSSL 3.6.5.
Standalone builds used thin LTO, one codegen unit, opt-level 3 and panic
abort, with the standard library rebuilt for wasm64. The shared probe
used SIMD128 throughout.

| Shared probe | Bytes | SHA-256 before instrumentation |
| --- | ---: | --- |
| Control wasm32 | 149,539 | `b7a61e5992a957dc9d9921a176b1da3a4067879577d79fa7ced6989608c42b05` |
| Candidate wasm32 | 168,481 | `27d3dee7add7f2b6db5bac563527e822dc49200fa9481bb2e3bdebe5866873bd` |
| Control wasm64 | 160,018 | `f79764b3212b21dad82f8a50ebe8fa98d524e3a9abea8a974273317ec546168b` |
| Candidate wasm64 | 178,955 | `9d001b332d94c781e0a1bee85ee884859bed3d9e79d346ff0ccb7c8c699974f0` |

| Three-hash module | Control SHA-256 | Candidate SHA-256 |
| --- | --- | --- |
| wasm32 SIMD | `f20a53bc811d2f455e0cf4644bf451bce574f6070120506a0cbf2141381e5e31` | `0032384f77f180f5922902d9ff5988b425b971525cbab04a101c85f042c89345` |
| wasm32 scalar | `74f3e27dc126c2cb29b815c6bea5f1a16710d12ee632f94e41b1f13a280befe2` | `f4475f2b71a9d10f2cb13b85939f96aedf2a4ab8c6f77826596608bb9972887f` |
| wasm64 SIMD | `2779e086f87250cb59551911928021b88cce027f3875a916d06c0f191e73c4b7` | `1d66f978cca42b1043d6e3fc9ffa4581814373319495e0e36f8e3eab5d2d53a2` |
| wasm64 scalar | `7cc713750ca7b52cc545bbe02214c99190087695095d5b1eb00500413507925f` | `aab6376aa8c0807aae04d49fab432b0f0bc4a47929f5beb6f4c211d3f937016f` |

Run the shared probe from the unified root with a private offline
Cargo home and the reviewed binary. The [script](../../../../benches/crypto/cases/src/keccak/estimate.sh)
archives both revisions under a fresh directory. The measurements above
used the same probe source against the local SDK before and after the
patch. Absolute paths can change the module hashes.

```bash
source tools/env.sh
taskset -c 17-20,49-52 bash benches/crypto/cases/src/keccak/estimate.sh \
  "$POCKET_IC_BIN" 3bdf9caa6a47a7574bb1a965a0674ec2239ff3d5 \
  769479579478f6a669447c75e08677f9d9df4fcd
```
