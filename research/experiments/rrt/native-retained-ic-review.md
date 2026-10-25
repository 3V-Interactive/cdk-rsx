# Native retained RRT: IC and ownership review

This note reviews the change requested after the first RRT placement comparison:
use the specialized native retained collection representation, not ordinary
encoded collections whose allocations happen to live in retained memory. The
completed [placement comparison](rsx-placement-comparison-2026-10-18.md) remains
an encoded-only experiment. It does not qualify the native conversion below.

## Implemented native value boundary

The current implementation extends `Retained: Copy + 'static` from the earlier
reference-free scalar layout to explicit fixed slots with tracked owning edges.
Integers, floating-point numbers, bool, arrays, `repr(C)` records and typed durable
handles have native representations. An arbitrary zero-filled slot need not be a
valid value: collection code reads only initialized live slots. Cold conversion
bytes validate active tags and fields before constructing a Rust value. Normal
admitted collection reads do not repeat that validation.

`Native` separates an application's ordinary Rust value from its persistent
`Slot: Retained`. `#[derive(Native)]` generates pointer-free records and explicit
tagged unions for enums. The generated slot and union declarations live in a
private child module, so application code cannot alter a tag independently of
its initialized payload through safe Rust. This encapsulation closes a concrete
issue found during this review; hiding fields in documentation alone was not
sufficient when the fields lived in the application's own module.

Bounded text and bytes use a 40-byte slot: length plus up to 32 inline bytes, or
a typed immutable native byte resource for larger values. Empty bounded vectors
have no allocation; nonempty vectors use an immutable native slice whose elements
can themselves contain owning slots. Principals use a specified length plus 29
bytes, not the private representation of another crate's Principal type. Native
Cell lifts detached application values and lowers fresh slots on publication;
frequently edited metadata should hold immutable payload Cells rather than
repeatedly lifting and replacing a large snapshot.

Native Map, HashMap, Vec, Deque, HistoryRing, Log and Bytes use the same Store
namespace, root graph, allocation and retirement authority. Collection elements
are directly read or written within an admitted synchronous arena; a wire codec
is not invoked per element. Root/module envelopes and upgrade continuation
records still have their own compiled encoding contracts. Merely selecting
`Storage::Retained` on an encoded collection is a different, now-deprecated
representation and is not this native path.

No ordinary Rust Vec/String header, allocator pointer, reference or trait-object
vtable is persisted. KEEP preserves linear-memory bytes; it does not preserve
the validity of reset runtime allocator objects or authorize a different binary
to reinterpret an incompatible layout. Raw ResourceId is deliberately not a
Retained type. Only typed owning handles supply the referenced contract and
reference visitor.

Keep small hot fields together rather than making each scalar a resource. Store
identities occupy 32 bytes and resource descriptors 240 bytes, before payload
allocations and ownership edges. A shared immutable payload can save copying,
but its creation is not free. The implemented empty-vector and inline-byte paths
avoid several unnecessary small resources. Further layout choices still require
measurement; native does not mean that one resource per field is optimal.

## Ownership and upgrade review

The source review confirms the following shared protocol:

- Every owning type supplies a finite recursive contract graph, a reference-depth
  graph and a visitor. Native typed ModuleRef handles preserve opaque child
  modules and include their complete versioned contract. Stable parents can own
  native children; there is still one actor-root ownership graph.
- `ReferenceChanges` records logical edge occurrences during exclusive collection
  access. It coalesces changes to the same identity and applies positive totals
  before negative totals after the arena borrow ends. Reference-free types do
  not allocate a change list. This is ownership bookkeeping, not a rollback log.
- Replacing an equal key retains the actual stored key representative. Removing
  a key releases the actual stored representative, even if the lookup key has
  equal ordering but a different child handle. Map has a dedicated regression
  for this case. B-tree splits, merges and slot shifts do not change logical
  ownership; HashMap rehash likewise moves existing entries without new edges.
- Fresh children are pending disposal until attached. At the end of a rooted
  Store write scope, a child with no persistent incoming edge is retired. Thus a
  new child inserted and removed within one batch does not leak merely because
  its net edge delta is zero. Transient copied handles are not persistent pins.
- A native writer reserves capacity before borrowing. The callback cannot grow,
  free or reenter the Store while native pointers are live. Logical changes are
  published before the successful write scope ends; they do not rely on an
  application's guard destructor. A mutation failure aborts the execution and
  IC rollback restores the slots, allocation state and ownership metadata.
- Native upgrade continuation values now propagate the complete child graph and
  visitor, and validate cold slot bytes before reading them. They no longer
  incorrectly declare that all native values have zero references.

The shared native identity ABI now fingerprints ResourceId field offsets,
StoreId representation, scalar types, size and alignment. Typed native handles
and external-byte slots include it. This resolves another concrete review
finding: a codec contract for an explicit encoded identity was insufficient to
detect a same-size change in the raw native identity layout. Other native record
and enum contracts include their child ABIs and physical layout; recursive graph
anchors make the complete root contract finite.

The ordinary-heap benchmark constructors for Map/HashMap/Vec are restricted at
compile time to reference-free values. They have no Store in which to publish
ownership changes and must not silently accept owning application slots. Unsafe
read-only raw-image constructors remain trusted infrastructure, with explicit
intact-image preconditions.

Scalar collection clear can reset a logical header cheaply. Clearing an owning
collection while preserving its identity must release its children: Map now
provides bounded `clear_prefix(limit)`, Deque and HistoryRing expose bounded
clearing, and complete resource disposal uses Store's bounded retirement queue.
The unbounded owning Map/HashMap/Vec clear helpers still perform work proportional
to the contents. They must not be presented as constant-time bulk disposal.
A generation-based O(1) detach of all contents would be a separate design change,
not a reason to omit edges today.

This is an implementation review, not yet a final actual-IC qualification of the
new RRT artifacts. Native tests exercise recursive modules, aliases, cold byte
validation, growth, equal-key replacement and conversion contracts. The actual
upgrade/trap/application gates below still apply to the final compiled artifacts.

The [generic actual-IC fixture](../bench/native-safety/README.md) now passes
on pinned PocketIC 16, using three canonical Wasm artifacts with unchanged SDK
inputs. It exercises a 1,100,001-byte payload spanning native segments, a bounded
vector of externally stored strings, bool/Option/enum fields, opaque child aliases
inside Cell/Map/Deque, late normal-endpoint trap rollback, same-contract KEEP,
same-size nested signedness rejection and explicit root/child V1→V2 conversion.
The negative layout is independently installable and has the same 184-byte slot;
its incompatible KEEP rejects atomically with `SchemaMismatch`. The converted
root keeps its shared child's identity and supports subsequent updates and KEEP.
[Artifact hashes and checks](qualification/native-safety-ic.json) distinguish this
generic qualification from the still-separate RRT lifecycle/performance runs.

The fresh [native Reactor IC suite](qualification/reactor-native-ic.json) also
passes with immutable payloads spanning the native segment threshold and 1,024
small frames. Its two-peer fault leaves the unrelated live callback's two physical
permits intact across eight ticks, retries the original frame without duplicate
delivery, and drains all final inboxes, outboxes and permits. Failed-contact KEEP
and a separately proven never-sent outbox KEEP both recover. These are actual
transport/lifecycle checks; they do not establish Takt/Rechain application
throughput or replace those libraries' separate qualification.

## IC-specific performance constraints

Direct retained access removes copying and per-element codecs, but it does not
bypass the replica's memory tracking and instruction charging. Native tree node
layout, variable-payload locality, metadata admission and allocation traffic still
matter. On the pinned PocketIC 16 runtime, deterministic tracking charges are part
of the instruction budget; they are not merely cycle pricing. See the
[existing native IC review](../../research/2026-10-18-retained-native-ic.md) and
[asynchronous measurement boundaries](workload-instruction-observation.md).

The current native Map is a degree 8 B-tree with at most 15 entries per node.
Its node representation must fit in approximately 64 KiB, and its compact private
links address the current IC retained arena range. Inlining a bounded maximum
message or workflow snapshot into every node is therefore both infeasible for
large bounds and wasteful for typical small values. Compact fixed indexes plus
separately owned variable payloads preserve fast search and avoid touching every
payload while searching for a key. Small inline payload optimization is possible,
but its exact tag, length, representation and external ownership need one frozen
contract; it must not turn every record into its worst-case payload size.

Small nested collections also need a small first allocation. The reviewed
format-5 native B-tree now starts node pools geometrically: the first u64/u64 leaf
requests 244 payload bytes, compared with 62,464 in the preceding layout, while
its directory remains 144 bytes. This addresses the thousands-of-tiny-maps shape
identified by Takt's audit without adding a new per-lookup decoder or changing
private direct links. It is an allocation-shape improvement, not yet an RRT
throughput result. Preserve ordered indexes for actual predecessor, range and
earliest-deadline contracts; exact-key-only indexes may use native HashMap.

One admitted reader/writer can amortize Store admission across a batch, as the
native scalar collections already demonstrate. Batching must preserve the
existing Reactor prefix acknowledgement, backpressure and message budget rules.
Do not retain a borrowed pointer/view across an await, callback or Store scope.
Detached transient handles are not ownership pins after their execution scope.

Wasm memory growth cannot shrink the IC's committed logical Wasm size. Retirement
makes allocations reusable; it does not promise to lower `memory.size` or the
management memory report. Distinguish live application payload, allocator live
bytes, reserved capacity and logical Wasm size. Root's current SDK reserves a
1 GiB runtime address prefix; the older general native review's 16 MiB historical
profile is not the current RRT artifact profile.

The platform maximum is also distinct from the canister's configured growth
limit. A separate empty-canister probe on the pinned benchmark PocketIC 16
observes the default `wasm_memory_limit = 3,221,225,472` bytes (3 GiB) and
`memory_allocation = 0`; see
[the actual settings receipt](qualification/pocketic16-default-memory-settings.json).
The existing workload harnesses do not override these defaults. At that default,
the 1 GiB runtime prefix leaves roughly 2 GiB rather than 5 GiB for retained
allocation, before current data and metadata. Larger qualification can select a
higher shared limit explicitly, but it must record the same setting for both
controls. The shared resource observer now includes actual settings in its
existing outside-measurement status calls; it adds no call or workload change.
Earlier frozen runs did not record this field and are not retroactively edited.

## Upgrade and actual-IC qualification

The root signature must include the complete native collection layout, nested
slot/payload representation and referenced child contracts. A changed physical
ABI needs an explicit typed conversion; KEEP alone is not compatibility. Static
layout and eligibility checks belong at build time. Runtime liveness, actual
saved layout and current bounds still cannot be inferred from source code alone.
No full scan of 500 GiB stable memory is necessary merely to establish compatibility.

Reuse existing frozen V1/V2 root mechanisms and qualify the new path directly:

1. Persist native rich records and variable message bytes across separate calls;
   verify content and aliases after mutation, growth and reuse.
2. Exercise repeated owning handles, replacement, move-before-scope-end, final
   detach, bounded clear/disposal and stale-handle rejection. Test both retained
   and stable parents referring to native children.
3. Trap after native slot writes, payload allocation and edge changes, then
   verify the entire old graph and allocator counters. Verify query discard too.
4. KEEP the same representation, allocate and mutate afterward, and verify
   preserved exact queued request bytes and sequence identities.
5. Reject an incompatible native representation atomically; test a successful
   explicit conversion and a late conversion failure with old-state recovery.
6. Run the original application correctness and matched workloads. Use the same
   frozen semantic revision for competing placements/representations, and record
   the actual source and artifacts. Do not compare a fixed native revision only
   against an older semantically different stable build.

Complete asynchronous instruction totals remain unavailable until timer and
callback observation is qualified. Phase timers are useful attribution, not a
substitute for total workflow instructions. Report full-drain counts, simulated
elapsed time, real operation semantics, cycle debits and memory categories
separately. The initial high-load Motoko control later failed during post-drain host memory
observation because the filesystem filled; its exact failure and incomplete
measurement status are preserved in
[the receipt](matched-large-2026-10-18/motoko-chat-100k-3000-host-failed-receipt.json).
No encoded-retained high-load run is planned after the native-representation steering.

## Source evidence

Reviewed evolving local source on 2026-10-18:

- `ver1/crates/cdk-rsx-store/src/retained.rs`: native contract, recursive graphs,
  shared identity ABI and ownership deltas.
- `ver1/crates/cdk-rsx-store/src/retained/{cell,value,dynamic}.rs`: rich slots,
  private tags, immutable variable payloads and native Cell publication.
- `ver1/crates/cdk-rsx-store-derive/src/{retained,native}.rs`: generated layouts,
  encapsulation and nested cold validation.
- `ver1/crates/cdk-rsx-store/src/{storage,module/reference}.rs`: scoped borrowing,
  typed module handles, retain/release and bounded reclamation.
- `ver1/crates/cdk-rsx-collections/src/retained/`: format-5 Map, HashMap, Vec,
  Deque, HistoryRing, Log, Bytes and owning native continuation state.
- `ver1/crates/cdk-rsx-collections/tests/retained_{map,composition,contracts,bytes,log,upgrade}.rs`
  and `ver1/crates/cdk-rsx-store/tests/native_values.rs`: source regressions.

The implementation lanes remain active. Test sources and another lane's reported
native pass do not substitute for a frozen source receipt and actual IC artifact
qualification. No native RRT performance claim follows from this review.


### Extended actual IC qualification: numeric slots and mixed domains

The five-artifact [native safety suite](qualification/native-safety-ic.json)
passed on PocketIC 16 with 334 unchanged source/build inputs and archived source.
Besides the original segmented bytes, vector/enum/bool, opaque aliases, late trap,
KEEP and explicit conversion cases, it verifies numeric inline/external values
across both directions of trapped replacement and upgrades. BoundedNat<64> to
BoundedNat<32> rejects even though its physical slot size is unchanged.

The mixed-domain fixture stores the same `Persistent + Retained` record encoded
in a stable module envelope and directly in a native Cell. Reordering its repr(C)
fields preserves the stable codec contract and total native size while changing
native ABI. The independently installable altered artifact rejects KEEP before
saved values are interpreted, and the previous module hash/data are restored.
Both domains therefore participate in this actual root contract. The separate
SDK regression also covers recursive native Cell/NativeSlice graphs; the IC
fixture does not claim that recursive graph shape or large DTS migration coverage.
The initial earlier qualification remains archived separately. These safety
checks do not establish RRT throughput or complete application migration coverage.
