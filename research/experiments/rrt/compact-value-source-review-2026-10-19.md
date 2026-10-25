# Compact immutable values: source review

No blocking source issue remains at `67a13bc8` plus `8f88568c`. The
[receipt](qualification/compact-value-source-review-2026-10-19/receipt.json)
archives nine exact source files. This is source review, without new tests or
performance measurements. The prototype predates selected result pooling.

The review requested explicit `repr(transparent)` on sealed `ValueBytes<N>`.
That fix guarantees its array begins where ValueSlot's offset-zero byte writer
expects; FixedValueBuffer and ValueSlot already have explicit C layout. Only
sealed initialized byte arrays can back the value. Const validation proves the
selected inline slot or Cell extent fits, caps the buffer and preserves the
previous maximum Cell payload. Existing unaligned Retained I/O and selected
byte validation remain in use; no application enum or allocator pointer is
persisted directly.

Concrete derives/scalars select an exact-size or 32-byte fallback buffer.
Generic and custom slots retain a conservative default. The selected inline/Cell
contract graph, visitor and same-reference proof preserve alias multiplicities;
normal Store publication and admission still enforce crossStore/stale authority
and scope finalization. ABI2 includes actual width/alignment, backing, policy and
selected child, even when a generic buffer remains 384 bytes.

Takt's changes are typed representation changes only. A common 384-byte policy
also changes medium errors formerly using a 64-byte inline limit. Old ABI1 roots
must be rejected before typed adoption, with failed-upgrade rollback preserving
the old program. New ABI2 compatible KEEP, owning aliases/fallback, reuse and
bounded cleanup need actual IC qualification on the final composition. Fewer
stored bytes or faster native copies do not establish an IC instruction or
throughput saving.
