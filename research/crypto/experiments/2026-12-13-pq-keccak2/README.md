# Paired SIMD128 Keccak rounds and SHAKE output blocks

13 December 2026. On standalone wasm64, estimated work per pair fell by
14.7–15.0% for the short SLH-DSA and leanSPHINCS hashes and 19.0% for
ML-DSA matrix expansion. The Wasm probe grew by 11,326 bytes. Median host
time fell in all twelve comparisons, with a higher p95 for 58-byte Keccak
on both widths. Installed instruction totals, page charges and signature
latency require a separate matched IC run.

## Code and scope

The [permutation](../../../../cdk-rsx/crates/crypto/hash/src/keccak/permutation.rs)
still applies 24 rounds to two independent Keccak-f[1600] states. Rotations
by 8 and 56 bits use byte permutations confined to each 64-bit half. The
general loop borrows six round constants at a time. The short routine
takes eleven packed words including the suffix, supplies the last padding
bit at word 16 and returns the first four words. It exposes the first round
and the final two rounds to constant folding and dead output elimination.
Three groups of seven rounds run between them.

The [sponge](../../../../cdk-rsx/crates/crypto/hash/src/keccak/sponge.rs)
uses the short routine only with SIMD, a 136-byte rate, at most 80 input
bytes and exactly 16 or 32 output bytes. It packs the partial final word
and suffix together. Full output blocks can use fixed-offset stores. Reading
the last byte of a block still defers the next permutation until another
byte is requested. The scalar and emulated pair retain the original round
loop. Default Ethereum hashing and ML-KEM keep their existing backends.

For the short path, the explicit paired prefix holds 176 bytes in the
caller and the permutation holds 400 bytes of state. Both are wiped. The
general state is 400 bytes plus the position and any alignment padding.
These sizes exclude inputs, outputs, spills, register copies and other
frames. No stack high-water bound or side-channel audit was performed.

## IC source review

The profiling PocketIC 16.1.0 binary from the
[prior IC study](../2026-12-13-pq-ic/README.md#ic-source-review) had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its standalone `explain --rule ic.wasm.static.v1` output identified full catalog
`593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8`.
The 22,567 bytes from `pub fn instruction_to_cost(` through the closing
brace, excluding the trailing newline, matched both the embedded function
and [IC revision 49a94778](https://github.com/dfinity/ic/blob/49a94778d9aff90139cadc4f9c14b98b2aae42a4/rs/embedders/src/wasm_utils/instrumentation.rs#L287).
The full source revision was
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The function SHA-256 was
`f38dcb6f1882d16faeefd79034c2e13266518dcdb36deadc1e0e3fc7bde08188`.
The local IC checkout had edits outside this function. The source review
does not establish the build identity of the complete binary.

XOR, AND-NOT, OR, scalar rotate, local operations and constants each cost
one unit. Each i64x2 shift costs two, so the two shifts and OR alone cost
five before their counts and local accesses. The emitted `i8x16.shuffle`
costs three. Scalar and vector loads and stores cost one on wasm32 and
two on wasm64. A bulk copy or fill costs 100 plus its length.
The [standalone estimator](../../../../benches/crypto/cases/src/keccak/estimate.rs)
uses wasmparser and wasm-encoder to count the original operators executed,
adding one per function entry and the dynamic bulk lengths. It uses the
binary's verified weight function with the wasmparser import path adjusted.
It does not reproduce IC block prepayment, API costs, heap admissions,
stable memory or trap accounting. No IC module was built or installed.

## Disassembly

WABT showed the control copying 192 bytes of constants per permutation.
Each loop iteration had 25 AND-NOTs and 29 pairs of vector shifts. The
new general loop has 150 AND-NOTs, 162 shift pairs and 12 byte shuffles
per six rounds, with no round-constant copy. The short loop has 175
AND-NOTs per seven rounds. Its final two straight-line rounds together
emit 29 AND-NOTs, including four in the last round. The two full-block
writers use 34 and 42 scalar 64-bit stores, without a loop in either.

The function estimates below include the function-entry minimum and
exclude the caller's call instruction. For example, the wasm64 control
costs `1 + 214 + 192 + 24 × 568 + 105 = 14,144`. The new full permutation
costs `1 + 102 + 4 × 3,105 + 100 = 12,623`. The old estimate times 40
equals the prior ML-DSA N1 profile's 565,760 for paired permutations.

| Paired function | wasm32 | wasm64 |
| --- | ---: | ---: |
| Control, full | 14,120 | 14,144 |
| Candidate, full | 12,541 | 12,623 |
| Candidate, short prefix | 12,258 | 12,375 |

In a development screen with the original packing, the estimated wasm64
64→16 pair cost was 14,188 for one round per loop, 13,480 for two, 13,282
for four, 13,216 for six and 13,150 for twelve. Full unrolling regressed
to 13,970 with 283 vector stores in the permutation. Six rounds limited
code growth for a small cost difference from twelve. Inlining the first
and last rounds separately into every short specialization grew the probe
and retained the initial fill. Sharing one prefix function across both
output sizes avoided this duplication.

## Matched standalone probes

Each row invokes one [export](../../../../benches/crypto/cases/src/keccak/shape_probe.rs)
on two distinct inputs. Sizes are bytes per lane. The export includes
packing, finalization, all permutations, output writes and owned-state
erasure. The stream row uses one update and one read. Both matrix rows
produce five full blocks. These are local estimates without any control
subtraction.

| Pair | wasm32 control | wasm32 candidate | wasm64 control | wasm64 candidate |
| --- | ---: | ---: | ---: | ---: |
| Keccak-256 58→32 | 14,712 | 12,423 | 14,806 | 12,594 |
| Keccak-256 76→32 | 14,717 | 12,426 | 14,822 | 12,601 |
| SHAKE256 64→16 | 14,652 | 12,385 | 14,737 | 12,548 |
| SHAKE256 80→16 | 14,632 | 12,390 | 14,723 | 12,557 |
| SHAKE128 34→840 | 79,807 | 64,583 | 80,818 | 65,472 |
| SHAKE128 stream 34→840 | 80,809 | 66,213 | 81,752 | 67,143 |

The [driver](../../../../benches/crypto/cases/src/keccak/estimate.mjs) timed
only uninstrumented calls in Node 24.22.3 with `--no-liftoff`, pinned to
logical CPU 21 of a shared AMD Ryzen Threadripper PRO 3975WX. Each process
warmed both variants and alternated their order over 21 measured samples.
A sample reused the same two public inputs for 20,000 pairs, or 4,000 with
840-byte outputs. Times include the host loop and JS-to-Wasm calls.
Each cell gives the median of five process medians and the median of their
five nearest-rank p95s, in ns per pair. Shared-host tails were noisy. On the
first wasm64 run the median 80→16 case regressed from 706 to 786 ns. It
improved in the other four runs.

| Pair | wasm32 control | wasm32 candidate | wasm64 control | wasm64 candidate |
| --- | ---: | ---: | ---: | ---: |
| Keccak-256 58→32 | 690 / 768 | 658 / 947 | 713 / 777 | 686 / 959 |
| Keccak-256 76→32 | 680 / 1100 | 638 / 914 | 714 / 1044 | 693 / 958 |
| SHAKE256 64→16 | 684 / 1403 | 653 / 878 | 690 / 1263 | 677 / 848 |
| SHAKE256 80→16 | 710 / 743 | 672 / 693 | 706 / 765 | 679 / 709 |
| SHAKE128 34→840 | 3569 / 3804 | 3323 / 3503 | 3726 / 3914 | 3425 / 3621 |
| SHAKE128 stream 34→840 | 3594 / 3802 | 3320 / 3504 | 3767 / 3862 | 3446 / 3618 |

## Source and reproduction

| Source | Control | Candidate |
| --- | --- | --- |
| Unified commit | `7d4e95842fb8fe7f3340d01ced449864a58f4e53` | `d9ce6439ba1cf66589efbfa1d137aacc4b51cd36` |
| SDK tree | `b69cb34b3b818f946834c9adb585e4d17c0f0ee3` | `d402b1c143c15ba8cc50ddd8082f220287e88726` |
| Hash tree | `ffcc387ca1562bc9b7ff82cd6e735d13125c8043` | `92d28d4ea90550e7d1ba1dfa3fd8eb59993900cb` |

Both variants used the same [adapter](../../../../benches/crypto/cases/src/keccak.rs)
and [standalone tools](../../../../benches/crypto/cases/src/keccak/) from
`bf7aa96484d4cb22a14b024bbe49f1f4a26cf252`. The older adapter fell back to
streams at 58, 76 and 80 bytes. For staged fixed comparisons, use the new
adapter on both sides. The SDK lock SHA-256 was
`88420d90898e43f17beeb5f853f81750be22c9ad21bce0f84ca494316453f704`.
The isolated probe and estimator locks had SHA-256
`c9994e89e107a0840ede82b1681bfbb6737da9afb4b8eb4b63aa2730d1a8e3dd` and
`eacccd6356710992aedf27b196db447f6e4f248fedf11c9c0c257795a5b53421`.
Rust nightly-2026-10-15 was
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, thin LTO,
one codegen unit, opt-level 3, panic abort and SIMD128. WABT was 1.0.36.

| Standalone uninstrumented module | Bytes | SHA-256 |
| --- | ---: | --- |
| Control wasm32 | 134113 | `304f50623ad96e76ffbb51e020690e72110faf5c48d419b6eb815c3c0e104085` |
| Candidate wasm32 | 145120 | `8016395200a476ba293f45e56dbbca223774543de91cbf5d1af103b0d1e1c24d` |
| Control wasm64 | 144395 | `40b5e0eafe8231ff8178c54aabe3a34ada3adab8cd571ea20f0298bac6929c63` |
| Candidate wasm64 | 155721 | `f5c038cd2650c220c01abab74f625f7f4a2e8540b6fcddcaac5f490ab6943cc6` |

Run the [script](../../../../benches/crypto/cases/src/keccak/estimate.sh)
from the unified root with offline Cargo dependencies, the pinned toolchain
and the profiling binary above. It extracts the two SDK revisions into
fresh temporary directories, builds independent targets and prints the
scratch path. A second build in a fresh directory reproduced all twelve
estimates and passed the output checks. Absolute paths changed the
standalone binary hashes. The tables identify the first matched builds.
The binary needed its expected basename and a clean library search path
on this host. One early timing invocation ran before its input module was
available and yielded no measurements.

```bash
bash benches/crypto/cases/src/keccak/estimate.sh "$POCKET_IC_BIN" \
  7d4e95842fb8fe7f3340d01ced449864a58f4e53 d9ce6439ba1cf66589efbfa1d137aacc4b51cd36
```

For the five-process timings, set `r` to the printed scratch directory and run
the following on the same host.

```bash
for bits in 32 64 64 32 64 32 64 32 64 32; do
  taskset -c 21 node --no-liftoff benches/crypto/cases/src/keccak/estimate.mjs \
    "$r/control/probe$bits.wasm" "$r/candidate/probe$bits.wasm"
done
```

The [Wasm checks](../../../../benches/crypto/cases/src/keccak/wasm_probe.rs)
passed for both revisions on both widths. Four seeds covered 27 input
lengths with 13-byte updates, including split reads through byte 847,
an empty read at a rate boundary and a two-block read. All 20 adapters
ran at 13 size and cohort combinations. RustCrypto checked the candidate
outputs. Node's OpenSSL SHAKE also checked both lanes of every SHAKE
export. Native hash tests passed with and without default features,
50 tests plus one doctest each. All three adapter tests passed. Strict
Clippy reported existing `chunks_exact_to_as_chunks` and
`manual_is_multiple_of` findings outside Keccak in both the
control and the candidate. Allowing just those two
lints passed. The estimator passed strict Clippy.
