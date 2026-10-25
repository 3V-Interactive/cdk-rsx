# Reactor saved-byte wire staging: source review

The exact V2 source at `e8b70cb4`, rebased on selected `7cd645fd`, has no blocking
lifetime or scheduler-boundary issue in this read-only review. The
[V2 receipt](qualification/reactor-saved-wire-source-review-2026-10-19/v2-receipt.json)
pins the four runtime files and their archived source. The earlier
[V1 receipt](qualification/reactor-saved-wire-source-review-2026-10-19/receipt.json)
remains historical: its route-materialization budget caveat is resolved by V2.
No new build, diagnostic run or performance claim belongs to this review.

Preparation selects the same lanes, item/byte limits and physical permit.
`select_frame` lifts payload metadata once and materializes/checks the UTF-8
route at the existing `FrameRead` budget point. Body and origin operation bytes
remain shallow immutable tokens. Selected routes and scalars therefore do not
move equivalent work past the scheduler budget check.

The persistent outbox owns every selected byte resource. Staging contains no raw
retained address or borrowed slice, so queue growth before the first poll does
not invalidate it. A peer has one in-flight exchange; a separate flight cannot
ACK and remove this selection first. Encoding checks its runtime epoch,
in-flight peer and unconsumed staging. The generated Host opens `root::read` at
the existing sender-task first poll, encodes ordinary Candid, closes the read,
and returns owned arguments to `take_raw_args`. Successful encoding clears the
staging before await. Failure/finish clears an unencoded selection too. Only the
small per-lane sequence/epoch/permit receipt and owned call arguments survive.
ACK prefix bounds, retry/backoff and physical accounting remain unchanged.

The encoder iterates ordinary Candid segment/frame vectors using temporary
borrowed DTOs. ByteSlot chunk access reuses checked NativeBytes admission for
external values and lends inline value bytes directly. Candid 0.10.38 emits a
vector length once, and its raw-element method appends each chunk without new
lengths; a generic serializer can fall back to individual elements. The first
serializer error is preserved, traversal stops, and Store errors propagate.
There is no full borrowed view or Store capability across await. The final
encoded argument still requires one complete owned buffer.

Motoko `Transport.launch` selects existing immutable Frame/Blob/Text values,
builds a shallow List/array, and invokes async `exchange`. Core List conversion
returns existing elements. The pinned compiler lowers local async execution to a
self-call continuation; actual remote-call Candid serialization occurs in that
async body. Its scheduler checks budget before launch. Removing Rust's extra
eager body copies therefore removes work absent from this Motoko selection
path. V2 preserves the earlier route/scalar boundary as well. Exact read-only
Motoko, core and compiler pins/call sites remain in the V1 receipt.

Complete-pipeline measurement must include preparation, extra read admission,
all chunks, serialization, receive/work, ACK and finalization. The selected tiny
fixture's primary total includes its queue update and every later returning
entry; a second total excluding queue is diagnostic only. Fewer allocations or
shorter prepare time alone cannot prove an IC saving. Whole instruction totals,
ordinary placement/throughput and selected lifecycle checks remain separate
qualification. Existing Host sequencing is still required; this does not add
an arbitrary custom double-finish guarantee. No persisted ABI or public peer
wire representation changes in these four files.
