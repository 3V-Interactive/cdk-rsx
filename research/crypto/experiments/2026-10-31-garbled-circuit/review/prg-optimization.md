PRG optimization review, 31 October 2026. Source review passes; native
and installed-Wasm qualification belong to the root build owner. This lane
does not compile Cargo, start a server, or change algorithm/benchmark sources.
The preceding baseline evidence and review receipts remain unchanged.

The frozen GC baseline enables BLAKE3 `pure` and `zeroize`, with no
`wasm32_simd` feature. Its actual Wasm therefore uses the portable backend.
Enabling the existing Wasm SIMD backend is a distinct variant before the new
four-block XOF path is considered. Adding constructor cases also changes the
benchmark image and potentially page placement: compare each new feature with
a freshly measured scalar control in the same expanded harness. The archived
`56ab2178f86f24bac36cce0ad81d0b63dd1d576324552a2aec8321446d4db189`
image remains the historical baseline.

The primary [BLAKE3 specification, sections 2.2, 2.3 and 2.6](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3-specs/ac78a717924dd9e6f16f547baa916c6f71470b1a/blake3.pdf)
was read directly. Source identity: 304,371 bytes, SHA-256
`ce179e62f29a6e43ec1ac2fe62b5e063a18632cf936c430d1373bfa0b81fb349`.
XOF output repeats the final root compression with successive 64-bit counters;
other inputs remain fixed. Every compression emits sixteen little-endian
words. The first eight output words XOR the two state halves; the second eight
XOR the upper state half with the original input chaining value. Consequently,
four independent counters may occupy SIMD lanes without chaining their outputs.
Derive-key mode first derives the context key, then hashes material with the
derive-key-material domain flag. This optimization must preserve those domains.

The cached owner must retain the full state after exactly
`seed32 || session32` under the unchanged derive-key context. Each derived stream
privately clones that state and appends `LE64(query) || purpose8`. A finalized
prefix digest would change the construction. At 64 prefix bytes, BLAKE3 can
still retain a full uncompressed block; preserving the complete state handles
that boundary correctly. The owner is a secret capability for all streams in
the seed/session domain: it must expose neither the underlying hasher nor public
Clone, Debug or serialization. Its prefix and every temporary hasher need
explicit wiping. Query reuse still repeats a stream; caching does not provide
freshness, forward secrecy or one-time query enforcement.

The wrapper currently checks the requested byte length and end position before
writing. Its maximum admitted end position is `u64::MAX`, matching BLAKE3's
specified output-length domain. Thus valid PRG block counters remain below
`2^58`, and a successful four-block group cannot wrap its 64-bit counter. Direct
helper tests should additionally exercise low-word carry and maximal counters;
those internal arithmetic tests do not enlarge the public byte-position domain.

Source checks passed:

- `Prg::new`, `fill` and `position` match the frozen run-004 source after whitespace
  normalization. Hash/label/frame/suite modules, suite bytes, vendor `src/lib.rs`
  and vendor `build.rs` remain byte-identical to their frozen sources.
- `PrgSession` has a private complete prefix, no public Clone/Debug/serialization
  or hasher accessor, and explicit prefix/temporary-hasher wiping. Each returned
  reader owns its state independently. Fixed-size inputs and public domains
  determine control flow; seed bytes do not select branches or memory addresses.
- XOF4 broadcasts the fixed message/CV, adds counters as complete `u64` values
  before splitting low/high words, executes the existing seven-round schedule,
  and emits both correct feedforward halves without overwriting their inputs.
  Every quarter is transposed into per-counter word order. The last 16-byte
  store begins at offset 240, ending exactly at the 256-byte group boundary.
- The whole-64-byte assertion precedes stores; `len / 256 * 256` cannot exceed
  the slice length or overflow. Exact groups bind to `[u8; 256]`. Remaining zero
  through three blocks use the existing single-block path; partial bytes stay
  with the unchanged OutputReader. Branches/indexes depend only on public
  lengths, counters, flags, fixed rounds and lane numbers. Default-off cfg gates
  leave the previous dispatch intact.

The original equality draws, 16 then 256 bytes, prevented XOF4 execution: the
second call consumed the first block's remaining 48 bytes, leaving only three
full blocks and a tail. The authorized replacement draws one zeroizing 272-byte
buffer. Row zero remains Delta, rows 1–8 remain Alice zeros, and rows 9–16 remain
Bob zeros; Delta's low bit is set after the draw. Stream offsets, gate IDs and
table bytes are preserved, while four full XOF blocks become reachable.

The new source tests cover all purposes, seed/session/query boundaries, repeated
and reordered derivation, chunking and continuation, maximal byte position,
cold/cached private pairs/tables/output labels, all XOF words, short group tails,
unaligned destinations and low-word/full-counter carry. This review read those
tests; it does not claim to have executed them. Native tests cannot exercise the
Wasm-only helper. Actual Wasm helper/reader cases and comparisons against the
frozen stream remain required before runtime qualification.

Constructor timing retains the new owner/reader inside the Counter0 body;
fill/check/drop runs afterward and stays in the whole update. The current
prepared-prefix row stages one distinct seed/session prefix per operation,
rather than one prefix reused N times; shared-session amortization requires a
separate population. Backend state/message SIMD locals have the same scratch
and compiler-spill limitations as the existing compression code. Explicit owner
wiping does not establish erasure of every register or backend temporary.

Reviewed source SHA-256 values, relative to `crypto/`:

| File | SHA-256 |
| --- | --- |
| `algo/garbled-circuit/src/prg.rs` | `354323c478057bbe024a3a2fad976f7e6707e9483e150fc4fb6c98119e7045dd` |
| `algo/garbled-circuit/src/circuit.rs` | `31506614fce65fc03df05fdea672048dff2023088dd53066c68eecc72474a7d9` |
| `algo/hash/vendor/blake3/Cargo.toml` | `44807f6697b7c5c0432d35525d6fe15e74bab65082d1e60ddd0033a09bc73094` |
| `algo/hash/vendor/blake3/src/platform.rs` | `b4a5a3fbe1404972acec9fd03b059bbe547b9bb15633ff16ce6a4d8336692aff` |
| `algo/hash/vendor/blake3/src/wasm32_simd.rs` | `a2053e8cfd293ba7cba4ee43fcd4f5801398aba179a41839c2d804c7fa20db8c` |
| `algo/hash/vendor/blake3/src/wasm32_simd/xof.rs` | `53e70d05fe318538b12195ac63a870a71fda56edd7be63fa84b0b679e0185a9a` |
