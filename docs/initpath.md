# Method entry and return path

A collection operation runs inside generated endpoint, executor and Store work.
This guide follows those SDK boundaries and identifies where memory can be
touched. It is a source map, without per-call cost claims. Use
[profiling](profiling.md) to attach instruction and page measurements to an exact
installed artifact; [runtime memory](runtime-memory.md) defines allocation and
control placement.

Typed query and update methods use sparse tuple roots for requests and replies.
The IC method name routes these payloads. Measured costs belong to the exact SDK
sources and pinned Wire revision recorded in the benchmark receipts. Explicit
Tripwire endpoints follow the scoped source path below.

[Persistence qualification](compatibility.md) resolves SDK implementation
identities during the build. Its compiler-emitted inventory stays in Wasm custom
sections, outside initialized heap data; ordinary calls neither read a registry
nor hash source files. Upgrade admission keeps its compiled contract comparison.

## One synchronous call, from entry to reply

The bounded IC argument copy hands bytes to the generated Wire projection. The
request and reply tuples each have an extension block. Use `#[evolve]` on an argument or the `evolve_reply` method option to
project a nested Wire declaration. The other tuple fields use their Serde
layouts inside those roots. Wire manages temporary storage for reply extensions
under the response allowance. The generated reply first tries stack output.

1. The [endpoint macro](../cdk-rsx/crates/cdk-rsx-macros/src/export.rs) enters an
   update or query executor context, runs declared guards and invokes the handler.
   The [executor controls](../cdk-rsx/crates/cdk-rsx-executor/src/hot_control.rs) live
   in the build-reserved gap above the Wasm stack. The
   [method registry](../cdk-rsx/crates/cdk-rsx-executor/src/method_registry.rs) uses
   inline storage for the first live context; additional contexts use ordinary
   runtime allocations. Slot generations reject stale identities.

2. [Argument handling](../cdk-rsx/crates/cdk-rsx/src/wasm.rs) checks the request's
   byte allowance before copying IC argument bytes, then decodes the declared
   parameter tuple with the bounded codec under Wire's allocation,
   node and depth limits. A shared cold trap helper reports which of those
   allowances was exceeded and keeps a generic diagnostic for malformed
   requests. Small requests
   use [scoped scratch](../cdk-rsx/crates/cdk-rsx/src/memory.rs); larger requests use
   ordinary runtime backing. The [Wire wrappers](../cdk-rsx/crates/cdk-rsx/src/wire.rs)
   keep profiling scopes around direct codec calls. Decoded values are owned and
   may allocate independently through the ordinary runtime allocator.
   Raw methods instead copy bounded bytes for the handler's explicit protocol.
   Typed methods default to a 2 MiB encoded frame in each direction.
   Request and response limits can be set independently. The allocation
   allowance meters traversal work without preallocating that much memory.
   [Wire limits](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

   [Tripwire](../cdk-rsx/crates/cdk-rsx-tripwire/docs/guide.md) methods instead lend a scoped IC argument source to a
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

   A custom synchronous handler can use the bounded argument source with an
   explicitly selected codec. The [PQ benchmark](../benches/crypto/pq/canister/src/scratch.rs)
   copies the complete Wire tuple once into a
   [platform workspace](runtime-memory.md#temporary-buffers-with-explicit-restoration),
   borrows its record bytes through verification, then returns owned
   verdicts. The grant is restored before reply encoding. This path uses
   raw method metadata and its own checked Wire limits. The ordinary typed
   path above retains its existing allocation and lifetime rules.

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

   The generated `set_dispatch_paused` update follows the same bounded Wire
   path with a controller guard. It switches a transient dispatch flag that
   SDK calls and the timer driver read before submitting a physical call.
   [Upgrade dispatch control](../cdk-rsx/crates/cdk-rsx/docs/dispatch.md)

3. Generated root access borrows the bound application and enters its actor's
   read or write frame. [Store](../cdk-rsx/crates/cdk-rsx-store/src/backend.rs)
   borrows an attached Hylix provider when present; no provider means no such
   dynamic loan. A read frame excludes publication, while a write frame performs
   its finalization work before returning. Synchronous service dependencies
   share that frame.

4. The [service binding](../cdk-rsx/crates/cdk-rsx-store/src/binding.rs) resolves its
   admitted module identity and lends guarded access to owner-private Data.
   Namespace, generation, binding epoch and borrow checks protect live access.
   A pure read scope uses the private read carrier without changing module
   RefCell bookkeeping; it still validates identity and loans.
   For a [composed action](../cdk-rsx/crates/cdk-rsx-store/src/reducer.rs),
   each bound leaf retains its read loan through preparation. Rechain
   may admit history before application. Each leaf then releases its
   read loan and takes a write loan on the same binding. Both dispatchers
   trap on a failed commit. All of this runs in the current actor frame.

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
   [NodeBuffer](../cdk-rsx/crates/cdk-rsx-engine-minima/src/workspace.rs), then reads
   the operation's exact stable spans. Request grouping, sorting, scratch and
   result allocation are caller or collection work, not free endpoint overhead.
   See [collections](../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md) and [Minima](../cdk-rsx/crates/cdk-rsx-collections-minima/docs/guide.md).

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
   [`Blob::from_reader`](../cdk-rsx/crates/cdk-rsx-collections/src/hylix/shared.rs)
   streams selected argument ranges through reusable 4 KiB linear-memory scratch
   into stable writes; IC argument copies cannot target stable memory directly.
   The stable engine's bounded heap cache is additional space. Source, frame,
   guard and scratch loans remain inside this synchronous operation.

6. The handler produces its result and releases memory guards, service views and
   the actor frame. [Frame finalization](../cdk-rsx/crates/cdk-rsx-store/src/scope.rs)
   checks loans, retires pending detached ownership and publishes write-frame
   changes. Hylix publishes dirty records, decoded slab changes and allocator
   control before flushing coherent dirty bytes.
   Its [provider finalization](../cdk-rsx/crates/cdk-rsx-engine-hylix/src/context.rs)
   traps on failure after the callback; pre-entry provider rejection may return
   an error. Queries discard without flushing. Returning a business error does
   not undo mutations; expected rejections must precede writes. A streamed Blob
   is published only after all spans succeed. Failures after stable allocation,
   including source fill or later publication failures, must trap for IC rollback.

   Hylix [temporary owners](../cdk-rsx/crates/cdk-rsx-collections/src/hylix/ownership.rs)
   check their loans before retirement. With
   `cfg(all(target_family = "wasm", panic = "abort"))`, their drop guards skip the
   thread panic-state read: a panic cannot resume the invocation, and IC rollback
   discards its writes, including retirement from an explicit drop inside a panic
   hook. Native and unwinding builds retain `std::thread::panicking` quarantine
   guards. Loan, generation and retirement checks remain in both paths.

7. For Wire methods, [reply handling](../cdk-rsx/crates/cdk-rsx/src/wasm.rs)
   encodes the declared return value under the response budget before appending
   bytes and replying. The upstream encoder tries writing into a stack
   output buffer for short replies. A larger reply uses the owned encoder, which
   measures the size before writing under the same traversal allowance.
   Allocation admission charges visited input values in either destination. Raw and Tripwire methods
   instead pass the returned `AsRef<[u8]>` prefix to
   [the raw reply call](../cdk-rsx/crates/cdk-rsx/src/api.rs), without a codec pass.
   Result destruction, temporary buffer release and executor-context removal
   also belong to complete-call cost. A body counter around the collection
   excludes some or all of this work.

The precise instructions and memory regions depend on target, generated code,
record layout, allocation history and request shape. The sequence above does not
assign a fixed charge to any stage.

## Reactor peer calls

The raw Reactor receive method copies the bounded IC argument, then projects
the [peer frame and its open payload cases](../cdk-rsx/crates/cdk-rsx-reactor/src/wire/peer.rs)
under one Wire budget. The decoded route, operation, and body slices borrow
the argument until Reactor retains the accepted prefix. Known fields and
extension extents are validated before the receive core changes delivery state.
The acknowledgement encodes stable decision tags and sparse prefix records.
For Tripwire, materializing a retained frame returns a codec error for a
route with invalid UTF-8. At dispatch, unmatched responses and events leave
the inbox without waking or replacing a live completion.

On send, Reactor stages each case in reusable scratch and writes it to the
bounded batch output. Nested reply cases require their own staged extent.
Typed route dispatch decodes and encodes the DTO's
[evolution projection](../cdk-rsx/crates/cdk-rsx-reactor/src/typed.rs).
The exact heap-page and instruction measurements belong to the installed
Heavy16 artifact and its complete trace.

## Placement and page attribution

For [direct stable Rechain history](../cdk-rsx/crates/cdk-rsx-rechain/README.md#direct-stable-recording),
install formats the actor's Hylix arena once. Restore opens it before
binding the history owner. On update, dispatch checks the prepared record,
appends blobs and an absolute index through the Hylix working set and
updates the Nyxus chain metadata in the same frame. Frame completion
publishes dirty segments. Payload preparation and segment buffers may
still touch heap pages. Trace both memories for the full execution.

[Platform geometry](../cdk-rsx/crates/cdk-rsx-platform/src/profile.rs) reserves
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

The executor keeps a protected task's method binding in its slot while it
polls the future. A self-wake stays in the method's queue and can run again
before the Wasm entry returns. A composite query can also resume through the
callback of a call made during that evaluation. [Executor convention](../cdk-rsx/crates/cdk-rsx-executor/README.md)

The [call implementation](../cdk-rsx/crates/cdk-rsx/src/call.rs) bounds successful
response bytes before copying them, stores the callback result and wakes the
owning method context. Wire decoding is a separate operation on the owned
response. An oversized or undecodable successful response does not prove the
remote effect failed.

Reactor applies its ACK and continuation frame limits at the
[outbound call sites](../cdk-rsx/crates/cdk-rsx-reactor/src/ic.rs), before the
callback can copy the reply into Wasm memory. A successful peer reply that
exceeds its ACK limit retires the physical delivery reservation. Reactor still
needs a valid ACK before it can acknowledge the delivered frames.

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
[upgrade barriers](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md) before replacing the executable.
