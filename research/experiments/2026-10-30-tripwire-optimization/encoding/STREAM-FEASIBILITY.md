# Read-only feasibility: outgoing argument parts — 30 October 2026

A parts-based send is feasible without changing the executor, futures,
callbacks, physical accounting or byte contract. It is worth a bounded later
experiment; naive per-field appends have a substantial known cost. No SDK or
harness source changed and no Cargo/build command ran for this investigation.
Factory width candidate `a1216972` remains frozen, with SDK `74b4e6c`.

## Current path and ownership

`rrt/crates/cdk-rsx-reactor/src/ic.rs:448` moves an owned Exchange into its
existing migratory task. That Exchange owns its SharedBatch, immutable retained
payload spans, and callback permit. No Store scope/loan/guard survives prepare.
The task allocates and fills one complete Global Vec through encode_batch,
then passes ownership to `Call::take_raw_args`.

SDK `ver1/crates/cdk-rsx/src/call.rs:170` stores one contiguous `Cow<[u8]>`.
`Call::perform` calls `call_new`, appends that slice once, configures cycles and
timeout, and calls `call_perform`. The existing first poll replaces Prepared
with Executing and drops the Call, including its argument owner, synchronously.
The IC has already copied those bytes at that point. A later reply/cancellation
needs the existing callback state and ExchangeGuard, not the argument buffer.

The same ownership works for parts: borrow checked immutable slices from the
Exchange's owned spans, retain any generated header/row buffer and part
metadata in the same task, and release them at the existing first-poll boundary.
Rust may conservatively keep their owners until await completion; no lifetime
extension, raw ownership conversion, or Store loan is needed. Already-owned
Nyxus spans are admissible ordinary immutable owners, not borrowed Store views.

## Minimal generic API

Add a validated raw-parts carrier consumed by an ordinary Call, for example
`RawArgParts::new(iterator_of_slices, max_bytes)?` followed by
`call.with_raw_arg_parts(parts)`. Construction consumes the iterator before any
IC call builder exists, caches the checked total, and stores only immutable
slice descriptors. This avoids running application serialization callbacks
between call_new and call_perform. Empty slices can be removed up front.

Internally the existing argument storage becomes contiguous bytes or validated
parts. get_cost uses the same exact total. Only the argument-append section of
perform changes; CallFuture/Executing/callback/executor logic stays intact.
Existing contiguous Wire and raw calls continue through their ordinary path.
This is one generic argument API, with no alternate decoder or wire fallback.

Reactor would construct only BatchPacket's header, segment table and packed row
table, then supply those bytes followed by operation/route/body spans in their
existing payload order. All current u32/2-MB sizing and conservative frame
admission bounds stay unchanged. Row cumulative ends and exact argument bytes
must equal the existing encoder for every batch. No new saved identity or retry
serialization occurs.

The initial minimal carrier costs an auxiliary descriptor Vec (typically two
native words per nonempty part, 16 bytes on wasm64). That cost matters for the
many small Heavy16 fields; it must be included in pages and instructions.
A callback/trait-object producer could avoid that Vec but is a broader API and
would execute user code inside the active IC call builder, so it is not the
first experiment.

## Exact captured pricing and break-even

The frozen binary `6a9a75ad…` catalog says **500 + 50 × input bytes instructions
per call_data_append**, excluding separate heap access/dirty fees. The IC
reviewer independently confirmed the same captured rule. Equal total bytes
keep the 50-byte term exact; K appends instead of one add 500 × (K−1)
instructions. One million additional pieces therefore cost 500 million
instructions before loop/code/page effects. Request-byte and call-count cycle
charges remain unchanged.

The same catalog charges an emitted bulk memory.copy its byte length plus a
100-instruction static weight. Incrementally copying B bytes into an already
open coalescing scratch block to eliminate one append therefore has a nominal
break-even near B < 400, before loop/branch and page effects. If several new
bulk copies are required, include 100 per emitted copy. Constant small copies
may lower to scalar operations; the selected Wasm decides their cost. A
256-byte small-part threshold with a bounded 4-KiB scratch is a reasonable
initial hypothesis, not a measured optimum: accumulate tiny parts, flush whole
blocks, and append larger spans directly after flushing. Never append empty
parts and never split one existing contiguous argument unnecessarily.

For an identical-byte serialization change, computation changes convert at the
captured 2 cycles per wasm64 instruction; the 50-per-byte append computation
and the separate 1,000-cycle peer-byte transmission fee must not be conflated.

## Expected page effects and required tests

A removed first-written 64-KiB heap region can save 160,000 instructions
(access plus dirty); removing only its extra dirtying saves 80,000. Those
amounts offset 320 or 160 additional append bases respectively, before other
work. Retained payload source pages were already read by the old encoder and
remain read by the host append. The potential saving is the removed complete
packet destination/zero fill and large-field copies, reduced by new metadata,
descriptor and scratch regions. No page saving is guaranteed: headers and part
descriptors can occupy the same or more regions than the old small packet.
Current Tripwire allocation zero-fills the entire output before encoding, so
removing a payload-sized destination also removes that fill work.

Native gates should compare concatenated parts with the existing encoder over
all row variants, segment orders, empty values, principal lengths, integer
extremes, maximum counts/bytes and exact retry bodies. Cover checked sum/caps,
empty pieces, coalescing boundaries, skipped first poll, failed perform, and
owner release. Compile-fail tests protect Store scopes/loans; immutable owned
spans remain allowed. Actual matching-target callback/retry qualification and
Heavy16 then decide total instructions, charged cycles, exact work, latency,
capacity, Wasm size and additional append/page counts. No microbenchmark alone
selects the change.

Pricing source: the captured
[complete 6a computation catalog](../../2026-10-29-tripwire-typed/apps/final-session-computation-catalog.json),
`system_api_costs.call_data_append`, `ic.api.bytes.v1`,
`ic.wasm.bulk_length.v1`, and the heap access/dirty rules. This uses the measured
binary's archived catalog rather than inferring prices from a current IC tree.
