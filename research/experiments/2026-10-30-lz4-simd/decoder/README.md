# Decoder and copy candidates

The decoder lane uses the published extraction seed
`3c16affafa9c6ac7607fb4dc60fe0644ad8e6952` and SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. Candidate code belongs to the
factory worktree `playground/lz4-simd-20261030/decoder`, on branch
`experiment/lz4-simd-20261030-decoder`. Research notes stay here in the main
checkout. Cargo targets and dependency caches are leased by the root agent.

[`sourceproof.json`](sourceproof.json) records clean worktree and SDK identities
and hashes of all six lane files, checked against their committed blobs.

## Candidate A: exact copies and wide-offset expansion

Only `wasm64` with the `simd128` target feature selects the intrinsic helper.
All other targets retain the portable upstream implementation. No Cargo feature
or alternative block format is introduced. The helper uses the nightly
`core::arch::wasm64` API under `feature(simd_wasm64)`.

- Literal copies of at least 16 bytes use explicit interleaved `v128.load` and
  `v128.store` operations. A short remainder re-copies the final in-bounds vector.
  `fastcpy` is shared by the encoder, so this also changes its literal output.
  The existing upstream fast-token path still supplies a bounded 16-byte source
  and destination window for a logical literal length of at most 14. Those
  upstream writes can extend beyond the current produced prefix, but remain
  inside initialized output capacity; this candidate does not remove them.
- Nonoverlapping matches copy exactly the logical match length through disjoint
  initialized slice windows. They use the same bounded literal-copy helper.
- Overlapping matches use vector loads and stores only when their backreference
  offset is at least 16. Each load completes before its associated store.
  Shorter offsets retain the original byte expansion or offset-one fill.
- The public checked decoder, all malformed-input checks and the safe modules'
  `forbid(unsafe_code)` remain in place. Only the helper contains intrinsics.

For a wide-offset match at output position `p`, source start `s`, copied length
`c` and total length `n`, a loop load ends at `s+c+16 <= p+c`. It therefore reads
the original produced prefix or earlier stores. The final vector starts at
`n-16`; its source ends at `s+n <= p+c`, since the offset is at least 16 and fewer
than 16 bytes remain. Match stores end at or before `p+n`. The intrinsic helper
needs no padding, extra capacity or uninitialized reference. The upstream
fast-token literal window above is the remaining distinction between physical
stores and the current logical produced prefix. `memory.copy` is never used to
expand a short-offset overlap.

The native integration corpus adds offsets 1 through 31, match tails around
16-byte boundaries, input and output alignments 0 through 15, guarded exact-size
outputs, truncated blocks, mutations and undersized destinations. It compares
the independently resolved registry `lz4_flex` 0.14.0 decoder. These native
checks exercise the portable path; only the separate actual-Wasm suite can
qualify the SIMD implementation.

Original A source: `bcd420c38ccad6498392095dea66446bce3134f8`. The pinned compiler
passed all four native integration tests using private standalone-rustc outputs;
[`native-rustc-a.json`](native-rustc-a.json) records the exact commands. No Cargo
target or dependency cache was written by that private check. Later canonical
builds and actual-Wasm screens passed correctness but rejected A for performance;
see the [screen results](screens/README.md).

Frozen A integration head: `29b4e39a4b3798651b970bea6bc096d43a605f99`. It adds
the common `b465fbc1` canonical-build fix for the SDK-injected `used_with_arg`
feature to A, without changing helper or sink source. The failure receipt and
local-change record accompany that common fix. The earlier native receipt is
still evidence for its exact recorded head rather than a new build claim.

## Separate short-period hypotheses

Original B source: `cd02b5d455d60555d425bd751548c76a2bc68a07`, built on A. Its
separate proper worktree is `playground/lz4-simd-20261030/decoder-powers`, branch
`experiment/lz4-simd-20261030-decoder-powers`, also with a real SDK `d0e53afc`
checkout. The A worktree remains untouched for measurement.

Candidate B tests periodic vectors for the common offsets 1, 2, 4 and 8.
It reads exactly the scalar source period and constructs a vector with the
matching `u8x16`, `u16x8`, `u32x4` or `u64x2` splat. These periods divide the
vector width, so the same vector repeats without a phase update. Complete
vector stores stay inside the exact destination slice. The remaining 0 through
15 bytes expand from the already-produced destination prefix. Offset-one long
fills use the same helper. Other short offsets retain scalar expansion.

B changes only `simd_copy.rs` and safe forwarding hooks in `sink.rs`. Its later
canonical build and actual-Wasm correctness gate pass, but its screen regresses
production-packed inputs and is rejected; see [screen results](screens/README.md).

Frozen B integration head: `5e2aa0f1a3b284fce03ca0a258205c4204e864fb`. It adds
the same common canonical-build fix without changing helper or sink source.

The upstream fast-token literal windows are permitted inside the declared,
initialized output slice. Output guard checks must stay outside that advertised
slice. Neither candidate relies on mapped linear memory beyond Rust's bounds,
uninitialized bytes, extra caller padding or any out-of-slice write.

Frozen C source: `8f86abdd90d22fe50dee7ae8af55581c7e10d048`, built on B and the
common canonical-build fix. Its separate proper worktree is
`playground/lz4-simd-20261030/decoder-periods`, branch
`experiment/lz4-simd-20261030-decoder-periods`, with the same real SDK checkout.
A and B remain frozen independently.

C changes only the SIMD helper. Common offsets 1, 2, 4 and 8 keep B's splat
path. Other offsets below 16 bootstrap one vector with `u8x16.swizzle` and then
use A's forward copying at the smallest multiple of the original period that
is at least 16. A static 272-byte table contains the 16 lane indices and the
effective distance for each offset. Integer division and modulo happen at
compile time only. The added read-only data and installed-size effects must be
included in actual-Wasm accounting.

The general-period helper checks `start < pos <= output.len()`,
`len <= output.len()-pos`, `len >= 16` and `offset = pos-start < 16`. Thus its
source load ends at `start+16 <= pos+16 <= output.len()`, inside initialized
storage. Every mask lane is strictly below `offset`, so only source-period
bytes before `pos` affect the first output vector; the loaded bytes beyond
that produced prefix are ignored. The store ends at `pos+16 <= pos+len`.
The next effective offset is in `[16, offset+15]` and is a multiple of the
original period. Its source remains in the original prefix or the vector just
produced, and the remainder uses A's established forward-copy bounds.

C remains a distinct frozen hypothesis. Its canonical build and actual-Wasm
correctness gate pass, but its screen regresses production-packed inputs and is
rejected; see [screen results](screens/README.md).

## Final threshold hypothesis

D is frozen at `92ff0956f707126498e16376812dfa6b9f42e46c` in the separate proper
worktree `playground/lz4-simd-20261030/screen-decoder-d`, on branch
`experiment/lz4-simd-20261030-screen-decoder-d`. It preserves upstream fastcpy
specializations through 32 bytes and the short fixed wild18/32/64 match windows.
All new helper selections require at least 64 bytes, and private helpers and
safe forwarding wrappers use forced inlining. Source bounds and periodic-phase
math remain unchanged from C.

D passes native and actual-Wasm correctness gates. Its actual WAT restores
the fixed18-byte vector-plus-16-bit copy and all short fastcpy dispatches, with
no outlined Sink calls. Longer vector loops and the periodic swizzle remain
reachable. Its packed decoder body is 0.0101% higher and its micro image grows
by 3,502 bytes. D therefore supplies no meaningful production-packed gain and
is rejected for this round; retain the upstream decoder. All four attempts and
the [D comparison](screens/d-comparison.json) and
[WAT proof](screens/d-wat-proof.json) remain preserved.

## References and licenses

The extracted code remains the MIT-licensed `lz4_flex` 0.14.0 source recorded in
[`UPSTREAM.json`](../../../../compression/algo/lz4/UPSTREAM.json).
The bounded helper is original local code. Research references are
[addmaple's Wasm fork](https://github.com/addmaple/lz4_flex_wasm_simd/tree/8f0e78a91be7e7e76afd86eaa4aa97da3e389294), whose
[license](https://github.com/addmaple/lz4_flex_wasm_simd/blob/8f0e78a91be7e7e76afd86eaa4aa97da3e389294/LICENSE) is MIT,
and [ClickHouse's decoder](https://github.com/ClickHouse/ClickHouse/blob/ca9786f6b0cbd4e1d96554ba083f78d32f92dc7b/src/Compression/LZ4_decompress_faster.cpp),
under [Apache 2.0](https://github.com/ClickHouse/ClickHouse/blob/ca9786f6b0cbd4e1d96554ba083f78d32f92dc7b/LICENSE).
No native padding, speculative wild writes, Wasm32 backend, or source code from
those implementations is copied into this candidate. Their native/Wasmtime
throughput numbers do not establish IC performance.

The source reviewer recorded immutable reference hashes and IC source
`84f1e4c32b3fe0c521823cbd4cb19f7d31afb67b` in
[`../review/sourcehashes.json`](../review/sourcehashes.json). That source charges
`v128.load/store` two instructions, splats and swizzles one instruction, and
bulk `memory.copy/fill` `100 + byte_count` instructions. Pointer, local and loop
costs still matter; only the measured IC binary and actual artifact establish
candidate performance. The reviewer passed the A/B/C helper and callsite source
audit at the frozen heads with no blockers. Actual-Wasm correctness and
performance remain separate gates. The optional valid match-length gap at
lengths 4 through 6 was sent to the benchmark lane; these blocks need at least
8 final literals to satisfy the standard's last-match distance restriction.

The Rust contracts for
[`v128_load`](https://doc.rust-lang.org/core/arch/wasm64/fn.v128_load.html) and
[`v128_store`](https://doc.rust-lang.org/core/arch/wasm64/fn.v128_store.html)
require valid 16-byte accesses and impose no alignment requirement. The local
slice bounds are stricter than merely staying inside mapped Wasm linear memory.
