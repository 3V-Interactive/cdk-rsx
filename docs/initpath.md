# Method entry and return path

A collection operation runs inside generated endpoint, executor and Store work.
This guide follows those SDK boundaries and identifies where memory can be
touched. It is a source map, without per-call cost claims. Use
[profiling](profiling.md) to attach instruction and page measurements to an exact
installed artifact; [runtime memory](runtime-memory.md) defines allocation and
control placement.

Wire endpoints use the published `ic-wire =0.7.21` codec; explicit Tripwire
endpoints follow the scoped source path below. Earlier measured baselines remain
historical evidence for their pinned SDK and codec revisions; their instruction
and page costs do not describe this implementation. No current codec cost is
asserted here.

[Persistence qualification](compatibility.md) resolves SDK implementation
identities during the build. Its compiler-emitted inventory stays in Wasm custom
sections, outside initialized heap data; ordinary calls neither read a registry
nor hash source files. Upgrade admission keeps its compiled contract comparison.

## One synchronous call, from entry to reply

1. The [endpoint macro](../ver1/crates/cdk-rsx-macros/src/export.rs) enters an
   update or query executor context, runs declared guards and invokes the handler.
   The [executor controls](../ver1/crates/cdk-rsx-executor/src/hot_control.rs) live
   in the build-reserved gap above the Wasm stack. The
   [method registry](../ver1/crates/cdk-rsx-executor/src/method_registry.rs) uses
   inline storage for the first live context; additional contexts use ordinary
   runtime allocations. Slot generations reject stale identities.

2. [Argument handling](../ver1/crates/cdk-rsx/src/wasm.rs) checks the request's
   byte allowance before copying IC argument bytes, then decodes the declared
   parameter tuple with the published native codec under Wire's allocation,
   node and depth limits. Small requests
   use [scoped scratch](../ver1/crates/cdk-rsx/src/memory.rs); larger requests use
   ordinary runtime backing. The [Wire wrappers](../ver1/crates/cdk-rsx/src/wire.rs)
   keep profiling scopes around direct codec calls. Decoded values are owned and
   may allocate independently through the ordinary runtime allocator.
   Raw methods instead copy bounded bytes for the handler's explicit protocol.
   See [Wire](wire.md).

   [Tripwire](tripwire.md) methods instead lend a scoped IC argument source to a
   generated request handle. After byte-limit and truncation admission they copy
   only the compiled fixed area of scalars and cumulative payload boundaries in
   one source read, or make no read when that area is empty. No framing or schema
   words are transmitted. The producer and consumer must share the exact
   positional contract; root persistence admission is independent. They do not
   allocate or decode a complete input buffer. Scalar accessors use the fixed
   area. Generated opening checks its complete cumulative-end directory for
   nondecreasing, in-range intervals before the handler runs, using those same
   fixed bytes. Selected payload ranges are copied only when the handler asks.
   `BytesView::read_in(allocator)` allocates the final owned field buffer using the selected allocator and lets the IC initialize it directly.
   Exact destination-span checks precede publication; custom sources may use a
   zero-initializing default. A generated typed child getter passes an exact
   by-value source window to its compiled `Message` factory after the field cap
   check, and copies only that child's fixed area. List selection checks bounded
   count/directory metadata with stack scratch; child headers open lazily from
   exact source windows. Neither path materializes a complete child frame or
   decoded collection. Native descriptor traversal is absent from the IC path.
   Repeated payload
   reads still copy; retain the first result and reuse its borrowed slice. It introduces no intermediate encoded or decoded
   payload Vec. The IC source cannot supply a native Rust pointer;
   reconstructing an application object from its bytes remains explicit work.
   These synchronous endpoints reply with explicit bytes and use raw-method
   metadata, without the Wire decode/encode stages described here. Admission
   errors use one shared cold rejection helper in the SDK facade; successful
   calls bypass its formatting and trap path.

   Generated Args can encode an owned `StackEncoded<CAPACITY>` reply through the
   same checked encoder. Its initialized inline array owns the bytes after Args
   and source borrows end; `AsRef<[u8]>` exposes only the completed prefix to the
   ordinary raw reply call. Construction allocates no heap output buffer.

   Generated `with_slice` entry points lend explicitly supplied owned bytes
   through the ordinary scoped `SliceSource`. Selected `BytesView` ranges can
   borrow original bytes through the source's optional `borrow_range` hook.
   Default custom and current-argument sources expose no native backing. Request
   and field handles keep their trait-object source, with no tagged carrier or
   automatic payload cache. The checked slice-source copier is inline-visible
   so known slice callers can optimize fixed-header reads without changing their
   range checks or scoped source lifetimes.

   Root initialization follows the same argument path with its compiled
   `request_limits` constructor budget. The generated native descriptor carries
   that same budget; the builder links it through the root's descriptor symbol
   independently of the enclosing Rust module.

3. Generated root access borrows the bound application and enters its actor's
   read or write frame. [Store](../ver1/crates/cdk-rsx-store/src/backend.rs)
   borrows an attached Hylix provider when present; no provider means no such
   dynamic loan. A read frame excludes publication, while a write frame performs
   its finalization work before returning. Synchronous service dependencies
   share that frame.

4. The [service binding](../ver1/crates/cdk-rsx-store/src/binding.rs) resolves its
   admitted module identity and lends guarded access to owner-private Data.
   Namespace, generation, binding epoch and borrow checks protect live access.
   A pure read scope uses the private read carrier without changing module
   RefCell bookkeeping; it still validates identity and loans.
   Module creation pops a persisted vacant-slot head or appends; retirement
   returns slots to that list. Creation does not scan unrelated live modules.

5. The owner's collection runs within that guard. Nyxus directly accesses retained
   native values. Hylix reuses a validated header keyed by the complete block
   identity, or checks protected slab metadata and the allocation header on a
   miss. Free invalidates that entry before release; resize updates its bounds.
   Its bounded slab cache can avoid a repeated metadata load; cold admission may
   require another segment read. It then decodes
   stable values from coherent provider bytes. Minima borrows its provider and an
   initialized
   [NodeBuffer](../ver1/crates/cdk-rsx-engine-minima/src/workspace.rs), then reads
   the operation's exact stable spans. Request grouping, sorting, scratch and
   result allocation are caller or collection work, not free endpoint overhead.
   See [collections](collections.md) and [Minima](minima.md).

   A Tripwire byte field can select `nyxus::Nyxus` with `read_in`, then move the
   resulting buffer through `nyxus::Vec::from_std` into the owner's Data without
   another payload copy. Immutable shared payloads can fill their final
   `nyxus::SharedSlice<u8>` allocation directly with `from_reader`;
   `SharedString::from_utf8` validates and adopts that same allocation.
   `SharedBytes` and `SharedText` retain checked nested ranges on a shared packet
   without per-range payload allocations. The synchronous `SharedBytesBuilder`
   zero-initializes one bounded capacity, then fills disjoint unused ranges and
   publishes immutable spans after each accepted copy. Its exact-range
   projection never borrows the unpublished tail; the last span releases the
   complete allocation. Allocation, zeroing and reference-count writes remain
   part of this path's measured work.
   `read_in(std::alloc::Global)` instead supplies ordinary
   owned bytes for computation. Validate expected business rejection before
   allocating or publishing a replacement. Hylix
   [`Blob::from_reader`](../ver1/crates/cdk-rsx-collections/src/hylix/shared.rs)
   streams selected argument ranges through reusable 4 KiB linear-memory scratch
   into stable writes; IC argument copies cannot target stable memory directly.
   The stable engine's bounded heap cache is additional space. Source, frame,
   guard and scratch loans remain inside this synchronous operation.

6. The handler produces its result and releases memory guards, service views and
   the actor frame. [Frame finalization](../ver1/crates/cdk-rsx-store/src/scope.rs)
   checks loans, retires pending detached ownership and publishes write-frame
   changes. Hylix publishes dirty records, decoded slab changes and allocator
   control before flushing coherent dirty bytes.
   Its [provider finalization](../ver1/crates/cdk-rsx-engine-hylix/src/context.rs)
   traps on failure after the callback; pre-entry provider rejection may return
   an error. Queries discard without flushing. Returning a business error does
   not undo mutations; expected rejections must precede writes. A streamed Blob
   is published only after all spans succeed. Failures after stable allocation,
   including source fill or later publication failures, must trap for IC rollback.

7. For Wire methods, [reply handling](../ver1/crates/cdk-rsx/src/wasm.rs)
   encodes the declared return value under the response budget before appending
   bytes and replying. The upstream encoder measures its bounded size, then
   writes the encoding; allocation admission also charges visited input values.
   Scratch output avoids a codec output allocation when it fits but retains
   both passes and the configured allocation allowance. Raw and Tripwire methods
   instead pass the returned `AsRef<[u8]>` prefix to
   [the raw reply call](../ver1/crates/cdk-rsx/src/api.rs), without a codec pass.
   Result destruction, temporary buffer release and executor-context removal
   also belong to complete-call cost. A body counter around the collection
   excludes some or all of this work.

The precise instructions and memory regions depend on target, generated code,
record layout, allocation history and request shape. The sequence above does not
assign a fixed charge to any stage.

## Placement and page attribution

[Platform geometry](../ver1/crates/cdk-rsx-platform/src/profile.rs) reserves
separate typed partitions for executor, runtime allocator, root App header and
Hylix frame controls above the stack. Canonical preparation checks initializer
bounds and resets that gap before Rust startup. An App header that does not fit
uses ordinary backing. Payload containers and overflow allocations keep their
normal allocators; co-locating controls reserves no application payload capacity.

Other Store descriptors and collection allocations retain their own placement.
Touching a saved allocation in a fresh execution is not evidence of allocating
it again. Allocation order, sizes and reuse can change which objects share a
charged region. Moving one control cannot remove a fee while another accessed
object still occupies that region. Source constants may also compile into loads;
inspect installed instructions before claiming that a source edit removes an
access.

A first-fault location identifies the instruction opening a region, not every
object subsequently using it. Net byte differences do not capture same-value
writes or write-then-restore. Keep read coverage, dirty tracking, first-fault
attribution and the complete instruction ledger separate. Refresh them after a
source, compiler, target or server change rather than transferring old costs to
a new artifact.

## Async calls and callback entry

An async endpoint runs under executor ownership, but no Store scope, memory guard
or workspace may cross `await`. Carry owned values and reacquire a fresh actor
frame in the continuation. Each reply/reject callback is a new physical
execution with fresh page tracking.

Outgoing calls normally hold one contiguous argument buffer. The explicit
`RawArgParts` path validates immutable slice descriptors and their total byte
cap before opening the IC builder. First-poll submission appends large slices
directly and coalesces pieces up to 256 bytes through 4 KiB of stack scratch.
Only the initialized scratch prefix reaches `call_data_append`; the IC copies
each append synchronously. Neither scratch nor its loans enter callback state.
The parts carrier has its own small boxed header; contiguous borrowed/owned
arguments remain direct enum variants. Multipart append is a separate function
so its scratch frame is entered only for parts. Compiled layouts and allocator
costs still need qualification on the selected target.
The first poll releases Call's prepared owned prefix and argument descriptors
on successful or failed `call_perform`. Borrowed owners remain in the task
until its continuation. Store scopes and guards still end before awaiting a call. This
adds descriptor preparation and append bases; page and instruction effects
require measurement of the selected artifact.

The [call implementation](../ver1/crates/cdk-rsx/src/call.rs) bounds successful
response bytes before copying them, stores the callback result and wakes the
owning method context. Wire decoding is a separate operation on the owned
response. An oversized or undecodable successful response does not prove the
remote effect failed.

For a small bounded reply, `Call::into_future_with_response_buffer::<CAPACITY>()`
keeps owned response bytes inline in the call state. Its compile-time capacity
is at most 2 KiB and supplies an additional pre-copy byte limit. The state keeps
ownership through cancellation and callback cleanup; returning the reply moves
those bytes to the waiting task. This explicit path avoids the separate payload
allocation, while ordinary calls retain their owned Vec response. It does not
establish a page-fee reduction without a matched artifact profile.

Cleanup after a trapped callback marks its synthetic rejection with
`CallRejected::is_cleanup()`. Its placeholder code and message are not evidence
of the original reply/reject disposition. Preserve that distinction in
application recovery, release transient response state, and obey the normal
[upgrade barriers](upgrades.md) before replacing the executable.
