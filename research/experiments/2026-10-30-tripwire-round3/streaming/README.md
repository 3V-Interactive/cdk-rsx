# Outgoing argument parts experiment — 30 October 2026

Factory candidate `4305fc0f4b72a99c82d071a4467fb4a1f4048ccb` and independent SDK candidate `6f9b0805bc1d8e0440730e31c5e31b0fd7033084` are frozen in
`playground/tripwire-r3-20261030/streaming`. Bases are exact main factory
`c58f99e2b32d8f8eb08455253633440dafe77adc` and SDK
`ca57c29142bb71a427f379d04dbde19eabb5be72`. No measured improvement is claimed.
The exclusive native lease completed successfully and was released to root. All
181 native tests pass (one existing ignored corpus printer), full SDK/RRT
metadata passes and the Tripwire callback fixture compiles. Root owns canonical
Wasm compilation, matching-target callback checks and Heavy16 comparison.

## Design

The SDK adds generic `RawArgParts` with an optional owned contiguous prefix,
one flat Vec of borrowed immutable payload slice descriptors, and a cached,
checked exact total. Its public constructors finish validation before any IC
builder opens. They reject sum overflow and the caller's byte cap, and remove
empty slices. There is no application callback or serialization function inside
the active IC builder. `Call` supports either its ordinary contiguous argument
or this carrier, and cost accounting uses the same total bytes.

Submission passes through the original `call_new`/cleanup/perform sequence.
Fields at most 256 bytes coalesce through uninitialized 4096-byte stack scratch;
only its written prefix is exposed. Larger fields append directly. Zero pieces
emit no append, and a sole nonempty part is appended directly. Scratch exists
only in synchronous submission and never enters the future. The IC copies each
append before it returns. Prefix and descriptor ownership move into Prepared,
which the existing first-poll path destroys after either successful or failed
perform. Callback and cancellation ownership machinery is unchanged.

Reactor sizes the unchanged packet, allocates only its header, segment table and
packed row table, and emits payload descriptors during the existing row-writing
pass. Payload fields remain immutable borrows from the Exchange's owned saved
spans outside Store. There is no per-frame Vec, retained layout change, owner
replacement, new retry encoding, narrowed integer domain, changed framing or
work reduction. The callback fixture materializes its saved comparison snapshot
from these same prepared parts. The original append, row and batch encoder
bodies remain verbatim only inside the crate's test module as an independent
exact-byte oracle. They do not exist as an alternate production transport.

## Gates prepared

SDK tests cover zero-cap empty arguments, empty-piece omission, exact 2,000,000
bytes and one-byte rejection, checked arithmetic overflow, single/direct spans,
255/256/257-byte and 4095/4096/4097-byte boundaries, coalescing order and append
counts, owned-prefix move without copying, lazy unpolled future release, argument
replacement and cached cost length. A private submission function shared with
Call is tested with failed perform codes after complete argument appending;
this is a native boundary simulation, not evidence of actual IC failed-perform
or callback cleanup behavior.

Reactor tests compare exact concatenation against the independent original
encoder across all row variants, existing 384 full-domain sequence/reader/ID
combinations, zero and empty segments, all six segment orders, 0/1/16/128/3905
frames, all caller principal lengths with issuer endpoints, exact 2,000,000 bytes
and one byte above it. Payload pointer equality proves descriptor borrowing,
and snapshots check saved retry data remains unchanged. Existing row/decoder,
admission, recovery and physical-completion tests remain in place.

Before lease: pinned rustfmt and both `git diff --check` pass. Sparse patterns
match the selected factory exactly. All declared workspace member manifests are
present for SDK, RRT, RRts and HRRT. Full locked offline Cargo metadata still
requires the native lease. No behavior test is reported passing before it runs.

## Measurement risks and selection

The captured IC append charge is 500 + 50 times byte count instructions. Equal
concatenation preserves the byte term and request-byte cycle charge. Each extra
append adds 500 instructions, plus loop/descriptor work and heap charges.
Coalescing uses one append per up-to-4096-byte small-field run, flushing at each
larger field; the tests assert representative append counts. Actual Heavy
append counts should come from the matching frozen-server instruction ledger or
system-call trace, rather than an assumption from aggregate bytes.

The saved full-payload zero fill and larger copies must pay for one flat
slice-descriptor buffer (16 bytes per descriptor on wasm64), added Call header
size, prefix allocation, additional append bases, bounded scratch copies and
possible extra metered stack region. Descriptors reserve capacity for at most
three fields per frame; only nonempty descriptors are written. Metadata and
those descriptors drop at the original first-poll boundary. Payload owners,
physical slots and ExchangeGuard retain their original lifetimes.

Select only if matched Heavy16 has both instructions and charged cycles below
the selected main control, approximately <=2% installed Wasm growth from about
3.65 MB, unchanged exact completed work, calls/bytes, durable ownership,
recovery, admission limits and supported lifetime rules. Report simulated/wall
latency, grown capacity and scratch/append/page attribution. The selected
control's exact source/artifact receipt belongs to the root's comparison.

## Native and actual-IC gate proposal

Under the exclusive native target lease, source `tools/env.sh` with
`CARGO_TARGET_DIR=/dev/shm/newstack-rrt-parity-20261027/target`, preserving pinned
compiler and checksum/content freshness. Run full locked offline metadata with
dependencies for SDK and RRT, SDK `cdk-rsx` lib tests, Reactor lib tests with
`--features tripwire`, and ordinary Reactor lib tests. Run existing Store and
Tripwire compile-fail lifetime coverage if the root's combined qualification
has not already covered the same unchanged implementations. Keep source frozen
during each invocation and preserve the exact logs here.

Root then builds canonical SIMD wasm64 artifacts into a fresh candidate output,
checks source identities and target-independent Wire descriptors, and runs the
matching frozen-server callback probe in Tripwire mode (observed reply/reject,
cleanup cancellation/trap, retry bytes, uncertainty and physical slots). Follow
with the matched canonical Heavy16 session and compare to the qualified main
control. No microbenchmark or native byte test alone selects this change.

The factory's experiment gitlink records its candidate SDK. Current main's SDK
web-link navigation remains on the main base until root chooses a candidate for
integration; this experiment does not publish a new main SDK pin.

## Native qualification completed

[Native receipt](native-1/summary.json) records all commands, durations, source
checks and exact counts. SDK lib tests pass 25/25; Reactor Tripwire passes 66/66,
including the independent original-byte oracle; ordinary Reactor passes 46/46;
Fourcans Tripwire workload passes 44 with one existing ignored corpus printer.
The Tripwire callback fixture passes all-targets Cargo check. Full locked offline
metadata resolves SDK's 140 packages/31 members and RRT's 202 packages/16 members.
All commands use the pinned nightly, host target and checksum/content freshness.
Both worktrees and every captured source hash remain unchanged throughout.

[Actual native layouts](native-1/native-layout.json) come from DWARF in the
unmodified SDK native test executable, whose hash is in the receipt. RawArgs and
RawArgParts are each 56 bytes; Call and both response variants of CallFutureState
are each 160 bytes (alignment16). RwLock(state) is176, ArcInner(state) is192, and
the CallFuture handle is8. The same binary's Cow<[u8]> is24 bytes. Consequently
the argument field grows32 bytes. A baseline Call/state size128 is an inference
from that field replacement, not a measured baseline. These native layouts do
not establish actual Wasm allocation classes, stack frames or page costs.

No native/runtime source was modified for introspection. Debug-info extraction
and documentation checks require no additional target lease. No canonical Wasm
or actual IC callback result is claimed here. The source remains frozen for
root's canonical build and matched workload selection.

## Initial candidate rejected

The independently audited matched Heavy16 run rejects SDK6f9b0805: replicated
instructions82,698,118,508, up381,279,044 (+0.463185%), and charged cycles up
762,558,088 (+0.221404%). Exact work, peer/self request bytes and calls, simulated
root/workflow latency and grown capacity match the control. The cycle ledger
has zero residual. Page instructions add269,440,000 and other instructions add
111,839,044. These totals do not identify a particular faulting object.

See the [qualification summary](qualification-summary.json), independent
[matched comparison](../review/streaming-matched-comparison.json), and
[actual Wasm review](../review/streaming-wasm-review.json). The Wasm review
measures larger common Call/future copies and allocation requests, plus4-KiB
scratch reservation before selecting the Bytes/Parts branch. The separate
[flat carrier variant](flat/README.md) restores measured native representation;
its own Wasm and workload performance remain separate root-owned gates.
Original6f source, patches and native evidence stay frozen. Shared-target native
executable paths are reused, so historical receipts must be interpreted by their
recorded binary hashes and captured DWARF, not current path contents.
