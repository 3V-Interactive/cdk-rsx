# Consecutive independent secret32 batch

This source-frozen patch applies on top of the direct-writer candidate. Its
only public addition is:

```rust
Session::fill_secrets(first_query: u64, purpose: u8,
                      output: &mut [[u8; 32]]) -> Result<(), Error>
```

For every accepted output index i, the result equals the first 32 bytes from
`session.stream(first_query + i, purpose)`. Each query is a separate nonce,
with block counter zero. It is not a chunk of one longer stream. Profiles,
round counts, KDF, query/purpose bytes and existing Stream behavior are
unchanged. The caller supplies all output storage; there is no allocation,
ambient randomness, IC call, mutable session state or replacement domain.
Native targets use the existing stream loop. SIMD selects its round profile
once, processes four distinct query nonces per vector group, and emits the
first eight words per lane.

## Query range and failure atomicity

Let N be the output count, first be the first query, and U=2^64-1. The
usize-to-u64 conversion fails before any write if N is not representable.
For N=0, preflight succeeds for every first, including U. For N>0, the one
checked range addition requires `first + (N-1) <= U` before entering either
backend. Overflow returns Error::Exhausted with every output byte untouched.

For a group beginning at output offset 4g, 4g<=N-1, so both the multiplication
and `first + 4g` are representable. With m=min(4,N-4g), lane j uses the query

    first + 4g + min(j,m-1).

Every active lane j<m is exactly first+4g+j. Inactive final lanes duplicate the
last active query; even they remain in the preflighted range. Thus the local
wrapping additions never actually wrap, including for final output U. There
is no change to the purpose word and no counter-to-nonce carry. Counter word
12 is independently zero in every lane and is never incremented.

The native branch performs only 32-byte reads from new counter-zero streams.
Those reads are always within MAX_BYTES, so no backend error can arise after
successful query preflight. Its loop index arithmetic follows the same
checked range bound. There is no partially written error outcome.

## SIMD byte equivalence

The initial owned vector array contains four copies of the standard constants,
eight little-endian key words, zero counter, two zero query placeholders, and
the purpose byte as the low byte of word 15. Each group copies it into owned
scratch and replaces words 13/14 with the low/high 32-bit halves of its query
lanes. For lane j this is precisely the state of the existing IETF stream with
nonce `LE64(query_j) || purpose || [0;3]` and counter zero. The high-word query
carry at 2^32 is handled before splitting the u64 and is independently tested.

The source uses the same eight quarter calls per double round and the same
8/12/20 round count as the original kernel. Each SIMD lane follows an
independent scalar block, with no lane interaction until the final transpose.
After all rounds, only words 0..7 receive feed-forward. Feed-forward is
word-local, so omitting additions for words 8..15 cannot affect those first
eight output words. Two unchanged 4x4 transposes produce their two contiguous
16-byte rows per active lane. Every byte of each 32-byte output is overwritten;
no inactive lane is stored. The remaining 32 bytes of each theoretical block
are discarded, just as after dropping the corresponding one-shot Stream.

## Memory and secret handling

There are two named owned vector arrays, `initial` and `s`, each 16 vectors.
They are constructed once per batch, reused across its groups, and each wipes
once through the existing volatile-vector Drop implementation. No per-secret
key copy, cache or Stream is constructed in the SIMD branch. The original
Session retains its existing key wipe. Caller output, compiler spills,
registers and transient expression copies retain the documented exclusions.

The only new unsafe site stores one complete v128 to a typed `[u8; 32]` output
with row 0 or 1, at byte offset 0 or 16. Its maximum extent is exactly 32. A
nonempty chunk always has output lane zero; branches check lane count before
accessing lanes 1..3. No write can cross an output element boundary. Key word
slices use public indices 4..11 and cover exactly the existing 32-byte key.

Every round/index/branch depends on the public profile, output count, group
index or fixed loop geometry. Seed/key data is used only in established ARX
arithmetic. There are no key-dependent branches, tables or memory addresses.
Compiled constant-time and installed-Wasm checks remain root responsibilities.

## Independent qualification and provenance

`verify_batch.py` parses the source quarter body, round calls, shuffle masks
and output lane stores, then emulates them against an independent ordinary
scalar IETF oracle. Its explicit initializer/output model follows the reviewed
new source; it does not execute Rust. The 88 pinned Botan vectors independently
anchor the scalar oracle and unchanged SIMD row kernel; the new API is checked
against that anchored oracle for its exact representable query domains.

The receipt passes 8649 batch calls, 62,160 checked secret outputs, 960 atomic
range rejections, 5100 partial final groups, 60 empty batches at query U and 42
allocation-free range cases. Cases cover all profiles, all four final-group
lengths, nonzero old output, multiple keys/purposes, the 2^32 query high-word
carry and final u64 query. Nine actual 1000-secret models include batches
crossing 2^32 and ending exactly at U. The three new Rust tests separately
cover independent scalar/Stream equality and atomic/boundary preflight;
this lane did not compile or run those tests.

The patch changes only PRG lib.rs, wasm_simd.rs and tests.rs. Existing source
pins, licenses and fixtures are unchanged. No external code is newly copied;
the local kernel reuses the already provenance-recorded SIMD arithmetic.
No Cargo, shared cache, build, server or main source mutation was performed.
The pinned rustfmt executable successfully parsed/formatted the scratch files.
This establishes source/mathematical evidence, not measured performance or
installed-Wasm correctness.
