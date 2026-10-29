# C raw row validation review

No behavior or safety regression found in the reviewed raw-row change.
This was a read-only source review; no product edits, Cargo invocation, compiler
build or new execution measurement was performed.

Reviewed factory `94bee885419e5d5714535d68dd4c049a7af51f8d`, SDK
`af763c1a6139333a26ba8edb023b2a4466843fad`, and row-change commit
`3cc16c46b0e3ba076cb3a9c8f07351420c07dd67` against pre-change factory
`0a1d4952d687fc4f2b827568b33be91221ac0217`. The source revision and file hashes,
not a measured B/C cost comparison, identify this review. B's reported full-run
regression remains a separate parent result; C still needs exact qualification.

## Predicate equivalence

`transport/tripwire/mod.rs:343` validates the same fallible row properties as
old `parse_row` followed by `FrameRef::wire_bound`, without constructing a
Principal, ByteRef, PayloadRef or FrameRef:

- Caller and issuer length bytes at offsets 8 and 38 must each be at most 29.
  Old `principal_at` had exactly that restriction. The pinned ic_principal 0.1.5
  `Principal::from_slice` only enforces that length; it accepts every byte pattern
  in the selected principal body. Old row-slot padding was ignored, and remains
  ignored. No principal interpretation check was lost.
- All three operation/route/body spans at offsets 90, 98 and 106 are validated,
  including a span unused by the selected payload kind. Both paths use checked
  start-plus-length arithmetic and require the relative end not to exceed the
  admitted data descriptor length. This preserves empty-at-end acceptance and
  overflow/out-of-range rejection.
- The original `data.slice(start..end)` additionally computed the absolute source
  offset. Its success follows from the existing generated data descriptor:
  Request::bytes already proves checked u32 data-start + data-length within the
  bounded message, while the row span proves start <= end <= data-length. Thus
  absolute data-start + row-start also fits on both wasm32 and wasm64. C does not
  lose a reachable failure from that old slice construction.
- Payload tags 0 through 4 have the same meaning. Only Request (tag 0) interprets
  expiry presence at offset 81 and requires 0 or 1. Every u64 expiry value for
  flag 1 remains valid. Other payload kinds continue to ignore that flag.
  Sequence, id and required-reader scalars have all-bit-valid fixed widths;
  their values and later installed-reader behavior are unchanged.

The exact wire-bound result remains 512 + operation length plus:

| Payload | Additional length |
| --- | --- |
| Request (0) | route + body |
| Response Reply (1) | route + body |
| Response Expired (2) | route |
| Notify (3) | route + body |
| Event (4) | body |

All three spans fit the generated data field bound of 2,000,000 bytes, so even
route + body fits usize on supported 32-bit targets; the final u64 arithmetic is
also bounded. The segment aggregation remains saturating, exactly as before.
Validation order still checks principals, operation, route, body, then tag and
conditional expiry. The omitted fixed scalar loads could not reject. Row errors
still map to the same InvalidInput peer-table error.

## Admission and source reads

`with_materialized` still proves table length, checked total row byte length and
contiguous segment coverage. Fixed-width chunking and those bounds establish
complete 114-byte rows before any raw offset access. Every declared row is
validated before the final `consume(BatchRef)` at line 291; `next == count` still
requires complete coverage. The only production Packed constructor is this
validated path. The other constructor holds native typed Frame slices.

Authentication and version/segment-count gates still precede materialization in
`transport.rs:1178`. Duplicate priorities and global count/wire limits still run
inside receive_materialized before prefix admission. No row validation moved
behind admission. For raw packets only the segment table and row bytes are
fetched during materialization; validate_row reads only those local rows and the
saved data length. It does not fetch operation, route or body bytes. Payload
retention remains in SharedFrame construction for frames actually admitted.

The row scratch/owned buffer remains inside the synchronous higher-ranked
consumer. Packed rows are immutable references into that buffer; no mutation or
await occurs between initial validation and iterator construction.

## Last sequence and construction count

`FrameList::last_sequence` at line 157 uses the same final exact row as old
`last()` and reads its first eight bytes, which are the sequence field returned
by old parse_row. Empty lists still return None. The native path returns the
same last native frame's sequence. The acknowledgement continues to use
`accepted.min(last)` with the same empty-list behavior.

`FrameListIter::next` at line 175 is unchanged: one parse_row per visited packed
row, or one From<&Frame> for a visited native frame. Initial validation and the
last-sequence lookup no longer construct a FrameRef. A visited row that stops at
quota/sequence admission still constructs its metadata once, with no payload
fetch; unvisited rows are not constructed. The current iterator still reads the
original frozen row fields and retains the old payload construction behavior.

## Evidence boundary

The existing new tests compare validate_row's result directly with the retained
parse_row + wire_bound implementation across all payload kinds, principal length
failures, conditional expiry flags and descriptor edge cases. Malformed-final-row
cases check rejection before the receive consumer and no data reads; 16/17/1024
row cases cover scratch/owned row buffers and sequence iteration. This review
inspected their source; root owns running them. Passing those tests and this
source review do not establish a performance gain or replace C's exact IC run.

Exact inspected SHA-256 values:

- Pre-change Tripwire source at 0a1d4952:
  `7bb8997066c128b734416427b05bc4661f463d7d50072de8338da1c248479877`.
- C Tripwire source:
  `6aaae2d56f4b95ff5f77a85afa7f5d3c56f55b34ca9a7a35a8bc771ca07accd1`.
- C transport source:
  `76384679b091dd84c2ffb41c0a7e727b8aed21c878754401b3b0a8f01c03987d`.
- C SDK Request source:
  `8ae6d500df8d4d23d12f369555a323d5802be8ab4b9f3735a9f181b9188c02a8`.
- C SDK view source:
  `72a385cde334dc39b2b312b9f594e5ecb1392b3d83ae6672835a7a87ce872468`.

Both inspected product worktrees were clean at review completion.
