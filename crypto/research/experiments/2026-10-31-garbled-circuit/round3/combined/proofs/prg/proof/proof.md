# PRG direct writer candidate

Source is frozen in `direct-writer.patch`. This is a source/mathematical
qualification, not a Rust execution, compiled constant-time audit or IC cost
claim. The root build owner must compile, run installed-Wasm full-byte probes
and measure matched operations before selecting it.

The patch preserves all public types, profile identifiers, key contexts, KDF
input bytes, query/purpose nonce bytes and stream semantics. Native builds keep
the pinned RustCrypto core/wrapper. The native and SIMD initializers borrow the
session key through hybrid-array's safe `From<&[T; N]> for &Array<T, U>` instead
of copying it into a short-lived `Zeroizing` key. The SIMD-only wrapper becomes
an overwrite/cache owner; it retains the same row quarter schedule and
four-counter word layout. No dependency, feature, entropy source, allocation,
IC API, persistence contract or application code is added.

The SIMD writer accepts the complete borrowed output. This allows it to compute
three counter-independent first-column quarters once, reuse one owned round
scratch array through all four-block groups, and wipe its prefix/scratch at
function exit. Full rows of a partial final block go directly to output. The
remaining rows go to the owned cache; a final partial row is copied from there.

## Byte equivalence

The standard column quarters operate on disjoint sets:

- Q0: (0, 4, 8, 12), including the counter at word 12.
- Q1: (1, 5, 9, 13).
- Q2: (2, 6, 10, 14).
- Q3: (3, 7, 11, 15).

Q1/Q2/Q3 read fixed key/nonce words and commute with Q0. Their first-column
results therefore depend on no counter and are identical for every group in
one stream. `prefix` computes these three quarters once. Each group copies
that prefix, replaces word 12 with its four counters, computes Q0, computes all
four diagonal quarters, and then executes the remaining standard double
rounds. The effective total for each block is still exactly 8/12/20 rounds.
Feed-forward adds original state words and each lane's exact original counter.
The source-parsed transpose maps the sixteen words of each lane to the same
contiguous little-endian 64-byte block as the independent scalar interpreter.

For G >= 1 groups, the original function invokes 8*COUNT*G vector quarters;
this version invokes 3 + G*(8*COUNT - 3). Thus the algorithm removes exactly
3*(G - 1) vector quarter calls. At 1 MiB, G=4096: 12,285 calls are removed.
This is an operation-count fact, not a measured instruction reduction.

`row_rounds` has the unchanged original row masks and quarter schedule.
`row_block_prefix` writes all complete requested rows directly and writes the
other rows to cache. For a requested tail t in 1..63, let k=floor(t/16).
Output[0..16k] receives exact rows 0..k; cache[16k..64] receives exact rows
k..4. Output[16k..t] is copied from that cache. Consequently output is exactly
the first t bytes and cache[t..64] contains every remaining next byte.
Cache[0..16k] may retain old bytes; it is never read by this stream state.

## Complete 2^38-byte domain and failure atomicity

The public `checked_end` and `Stream::fill` preflight are unchanged. They first
check u64 addition and `p + L <= MAX_BYTES`, and return before any backend
write or position update on failure. Empty fills return before the backend.

At an externally observable fill boundary before exhaustion, maintain:

1. If p is block-aligned, cached=64 and the next counter is p/64.
2. If p is not block-aligned, cached=p mod 64; cache[cached..64] is the exact
   unread suffix of block floor(p/64), and the next counter is
   floor(p/64)+1 modulo 2^32.
3. All nonce words stay unchanged after initialization.

Initialization at zero establishes (1). `stream_at` sets floor(p/64) and skips
at most p mod 64 bytes through the same checked fill, establishing (2).
The explicit terminal `stream_at(MAX)` is an exhausted owner and never calls
the backend for a nonempty output.

A fill first consumes h=min(unread_cached, L). If it ends within the cache,
the invariant follows directly. Otherwise the remaining start is aligned,
with counter b=(p+h)/64. With G=floor((L-h)/256), preflight implies
b+4G <= 2^32. Group j's counters b+4j through b+4j+3 are therefore all <=
2^32-1. After those groups there are at most three full blocks and one partial
block. The same preflight proves their counters are valid, because the final
partial block's ceiling is <= MAX_BYTES, itself a multiple of 64. Wrapping
updates only state[12], never a nonce word. A final partial block can wrap the
private counter to zero while its cached valid suffix remains; monotonic
position allows that suffix and rejects any further generated block.
This argument covers every accepted length/position in the entire domain;
the finite residue/terminal tests provide additional arithmetic checks.

## Memory safety and secret handling

- Row loads read exactly one of four 16-byte rows in `[u32; 16]`.
- Complete-row stores address rows 0..3 of `[u8; 64]`.
- Partial-output stores address a typed `[u8; 16]` row only after its index is
  proved below the row slice length. Cache rows are again 0..3 of 64 bytes.
- Partial copy starts at 16*floor(t/16) and ends at t<64.
- A four-block group is typed `[u8; 256]`. Block and row are both 0..3;
  the greatest store offset is 3*64+3*16=240, whose complete 16-byte extent
  ends exactly at 256. All pointer additions are bounded by these sizes.
- Volatile wiping visits only initialized owned v128 array elements.

The native wrapper and cores keep their existing explicit drop-wiping features.
The local SIMD owner explicitly wipes all 64 cache bytes and its cache offset;
its owned core separately wipes all sixteen state words. Owned `prefix` and
round `s` arrays use the existing volatile v128 Drop wipe. Row scratch has the
same owned wipe as before, including after direct partial output. Session and
Stream position drop behavior stays intact. Secret compiler spills/registers,
transient expression copies and caller-owned output remain outside this
source-level guarantee, as documented before this change.

All ARX arithmetic and SIMD shuffles are branch-free with fixed indices. The
public profile determines the round count; output/cached geometry determines
branches and addresses. No seed/key word chooses a branch, loop bound or table
index. Compilation and target review still need to confirm emitted behavior.

## Independent checks

`verify_candidate.py` parses the candidate's row masks, quarter schedule,
quarter body, precomputed quarters and 32/64-bit transposes. It emulates these
against a separate ordinary scalar IETF implementation. Its buffering model
follows the reviewed writer, including direct/cached partial rows, but does
not execute Rust. `verification.json` records all source/fixture hashes.

The run passes 192 row blocks, 1620 four-lane blocks, all 88 independently
pinned Botan known answers, 540 chunked streams, 2457 partial/cache geometries,
14,706 terminal fill attempts including 5301 atomic rejections, and 65,600
length/offset residue decompositions. Cases include nonzero old output/cache
bytes, cache-to-group transitions, the last four counter blocks, every final
partial-row length and terminal empty fills.

No Cargo, lockfile, build, cache mutation, native runner or PocketIC server was
used by this lane. The pinned rustfmt executable parsed/formatted the scratch
Rust sources. Root owns actual native/installed-Wasm qualification and costs.
