# Native retained RRT: extension audit

18 October 2026. This is an implementation checkpoint; actual IC qualification
and matched RRT measurements remain separate gates.

## Current boundary

`Retained: Copy + 'static` now describes fixed initialized native slots with
compiled ownership graphs and reference visitors. The record derive requires
`repr(C)` and writes fields independently so Rust padding never enters
initialized arena bytes. Typed native handles describe their descendants; raw
resource IDs and arbitrary allocator pointers remain ineligible.
`retained::Map`, `HashMap`, and `Vec` use direct typed loads/stores in private
resource-owned arena segments. They are distinct from encoded collections with
retained placement; changing `Storage` does not change an encoded algorithm.

The root contract includes native layout and collection geometry. KEEP preserves
the bytes, while startup reconstructs transient services and rejects mismatched
contracts. Direct native access does not persist arbitrary allocator pointers.
The ordinary Rust allocator's transient region is reset on upgrade.

Native Map uses compact direct links and three node pools; HashMap uses tiled
probing; Vec is segmented. The RRT conversion additionally needs owning
cells/bytes, nullable and enum fields, principals, variable payloads, queues
and indexed history. These are being implemented across the shared native layer
and collection modules; switching the import alone was insufficient.

## Minimal coherent extension

Keep the existing direct layouts and make native values ownership-aware. A first
bounded implementation can use explicit native Bytes, ArrayString/ArrayVec,
fixed principals, native Cell handles and tagged native records/enums. Large
request bodies remain out of line; an execution index stores a small Cell handle,
not an inline 64-KiB payload. No `Codec::encode` or `decode` occurs on these value
operations. A `Native` value lowers to an explicit fixed `Slot` and lifts through an admitted
Store scope. This preserves ordinary Rust records, options and variable input
values without persisting standard-library pointers.

The native trait carries a compiled reference graph and reference visitor alongside
its physical contract. Scalar values retain an empty visitor which the compiler
removes. Cell and collection handles expose only Store-issued resource identity;
they participate in the same automatic root graph and reference rank system as
stable children. No separate native GC, object registry or manual namespace.

Bool, Option and explicit tagged enums can be safe without requiring every
possible byte pattern to be valid: only fully initialized *live* slots may be
read. Creation must initialize discriminants and active fields before publishing
slot liveness. Derive-generated writes initialize padding and avoid inactive or
uninitialized Rust bytes. Native ABI and variant rules belong in the compiled
contract; a generic Rust `repr(Rust)` enum cannot silently become persistent.

## Ownership and borrowing

Existing Store capabilities provide allocation, retirement, retention and release.
One native collection admission may follow only its own live private blocks;
references into another resource require that resource's own admission. No view
or pointer escapes the scope, crosses await, or outlives allocator movement.

Logical insert/set/remove records new and old outgoing references. After the raw
arena borrow ends, retain new edges before releasing old ones, using existing
Store accounting. B-tree split/merge and physical slot moves do not change
ownership and must not add or remove edges. Unattached objects still obey Store's
end-of-scope retirement and reattachment rules.

A constant-time native clear is presently correct only for reference-free values.
Tracked collections must release their child edges. Either expose bounded clear,
or give contents a replaceable internal owner and retire the old generation
through bounded Store reclamation while preserving the public collection's
identity. Zeroing a length while keeping outgoing edges is a leak.

Variable arrays/bytes should allocate directly in the owning native arena or use
small opaque native Bytes resources, according to whether independent identity
is useful. Do not encode them into an old Cell or Blob implementation merely
because its allocation happens to use retained backing. Fixed typed cells need
in-place scalar/handle updates and explicit growth for out-of-line payloads.

## Operations required by RRT

- Ordered map: get, contains, put, remove, first/pop-first, bounded inclusive and
  exclusive seek/range. Existing range materializes a bounded Vec; a scoped
  cursor avoids repeated admission and allocations for scans.
- Deque: append, front removal, length/empty, owned-value release; segmented
  cyclic indexing with bounded segment reclamation preserves monotonic heads.
- Append log/history: monotonic u64 positions, first position, get by position,
  next/oldest sequence, bounded front prune, optional trace ring capacity.
- Cell: direct typed read/update, native owned children, matching compiled ABI.
- Raw bytes: exact range reads, append/replace as required, no value codec pass.

Rechain keys are fixed u8/u64/pairs/digest arrays; replay records are two u64s.
Takt's hot maps store execution/node/result cells, wake keys and physical call
identities. Reactor requires fixed principals/byte keys and tracked frame payload
handles. Each lane supplies its detailed operation inventory separately.

## Qualification gates

Keep the proven POD fast path tests and matched timings. Add owning-value tests
for replacement, aliases, detach/reattach, clear and bounded reclamation; native
trap rollback; growth while another view is active; rejected ABI changes; unchanged
KEEP; explicit changed-value migration. Actual IC runs must use native retained
algorithms, distinguish setup from measurement and retain complete-endpoint
instruction accounting. Source compatibility tests do not justify calling
encoded-on-retained state a native retained implementation.

## Ordered native Map implementation

The Map now offers first/last, inclusive or exclusive lower/upper bound,
predecessor/successor, and an allocation-free double-ended cursor scoped to a
single reader admission. Cursors retain a bounded tree path and lazily seek
each end, so forward traversal does not touch the far end. Existing point
lookups still follow direct node links. In-place update/upsert use one search
for existing entries; pop-first/pop-last rebalance during one descent.

Each leaf/bottom-branch/upper-branch pool begins with one node, then appends
2, 4, 8, … nodes until the existing segment limit, then equal-sized segments.
No live node moves. Directory lookup is still allocation-only; locating an
index in the geometric prefix is constant-time integer arithmetic. A first
u64/u64 leaf requests 244 payload bytes, versus the previous 62,464-byte pool,
plus its existing 144-byte directory. This matters for Takt's many tiny per-job
node/result maps. These are requested payload sizes, excluding Store headers
and allocation granularity; they are not measured whole-canister memory costs.

Map writers collect logical reference changes and apply them after the native
borrow. Equal-key replacement retains the stored key. Splits, merges and node
reuse do not add or remove logical edges. Owning clear releases each live
key/value; reference-free clear stays constant-time. `clear_prefix(limit)`
provides bounded ascending removal within one writer for large owning maps. A Store-free heap Buffer
intentionally accepts only reference-free values. Native upgrade continuation
values carry their typed graph and visitor and validate bool/tagged bytes
before constructing a value; normal initialized arena reads do not repeat
those codec-boundary checks.

Native qualification for the ordered-map work: 13 integration tests pass,
including 100,000-entry growth/reuse, bounded mixed-direction cursors, tracked
child aliases, equal-key representative ownership and bounded prefix clearing.
Two native upgrade tests pass, including owned children with one-unit migration
steps and reopening after every step. Fifteen retained safety/continuation unit
tests and the iterator borrow-escape compile-fail example pass. These establish
native correctness for the tested cases; rich-value IC rollback, KEEP and
incompatible-schema rejection remain actual-artifact qualification work.

## Typed workflow migration

Migration preflight now reads native execution/node Cells into transient converted
payloads before allocating any destination resources. Only after every typed
conversion, participant carry rule, branch mapping and destination payload bound
passes does materialization create native Cells, maps and queues. Exact saved
transport request Cells can be shared by the new task; migration does not prepare
a replacement request. Source state stays immutable until root publication.

A regression caught an earlier omitted destination-size check for completed
parallel branch errors. It now rejects that case before allocating destination
state and proves the old waiting workflow still finishes with its original error.
The test drains prior retirement before comparing allocation statistics. It passes
in the final 39-test native Takt suite, alongside typed source migration and
no-recopy payload tests; actual Wasm lifecycle qualification remains separate.
