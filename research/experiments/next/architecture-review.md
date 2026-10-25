# Architecture review: a typed persistent heap behind the existing module API

16 October 2026. Proposal and experiment review, **not implemented Store behavior**.
The current source and qualified format 6 remain described by
[the whitepaper](../../archive/docs/ver1/design/kernel.md). The user explicitly permits
changing internal requirements to obtain a fast solution. This review treats
public authoring and root ownership as the constraints, rather than treating the
current byte-store representation as a constraint.

## Recommendation

Build the next Store around **typed persistent objects with sealed private
allocation domains**, using separate retained and stable access implementations
behind the same application API. Generate explicit layouts from the versioned
memory declarations. Establish an object's dynamic authority once on entry to a
bounded operation, then let its collection implementation follow private links
and read known fields directly. Keep the existing rooted attachment semantics
and explicit composed upgrades while first replacing the costly access path.

Do not start by implementing a collector. Scalar Map, Queue and Cell operations
have no outgoing resource references to account for; their large cost therefore
cannot be explained by the absence of GC. A cheap object-access substrate and a
cheap reusable allocator are independently useful. Reconsider reclamation only
if handle-heavy measurements show that the remaining attachment protocol is a
material obstacle.

The [fresh matched cohort](matched-mofast/README.md) changes the diagnosis:
current RSX already wins some Map access cases. At 100,000 entries, retained
RSX's 32-distinct-key endpoint interval costs 176,860 instructions per lookup
versus 322,671 for mo:fast. Construction still costs 160,695 per entry versus
29,281, while the Queue endpoint intervals retain a much larger gap. These are
body counters, not whole-call costs; the Motoko boundary probe observes substantial
work before the source-level timer and possible heap warming. Preserve the Map's
useful locality while attacking construction, typed scalar/sequence access and
stable fetches. Do not describe the current Store as uniformly slower.

This recommendation is stronger than adding another cache to format 6. The
retained backend should act like a controlled object heap, not a stable-memory
serialization engine that happens to be backed by directly addressable memory.
Stable memory should use the same ownership and type model, but not be forced to
pretend that its copying API is a direct pointer.

## Keep the user contract; replace incidental machinery

The user needs:

- One actor root; only its reachable graph survives upgrades.
- Nested module memories and collections of opaque child memories.
- A module that uses its own memory without knowing the path from the root.
- Startup service composition and short read/write scopes; services call one
  another's public functions.
- Local `memory/v1.rs`, `v2.rs` conversions composed by the actor root, with
  compatibility failure before incorrect interpretation.
- Collections as independently implemented modules: Map is one implementation,
  and an R-tree is another.
- Safe growth, replacement, detachment, moves and reusable storage; a trap rolls
  the IC execution back.

None of these require a 32-byte resource identity in every stored handle, a
96-byte header on every private allocation, a 224-byte resource descriptor,
per-access codec framing, a general public byte-allocation API, arbitrary raw
stores with multiple named roots, or the same physical representation in both
backends. Those are current implementation choices. Some are useful diagnostic
features; they should not quietly become mandatory costs of every application
operation.

The [current source trace](../2026-10-16-store/2026-10-16-store-vs-motoko-fast.md) and
[completed shared optimization](../2026-10-16-store/2026-10-16-store-shared-optimizations.md)
show how much work remains in the current storage-engine boundary. The prior
optimization reduced a native 10k-map lookup from 77 logical reads to 16, but the
separate locality diagnostic did not reduce the involved 64-KiB regions. Fewer
calls and fewer copied bytes do not by themselves establish lower IC region
cost.

## Two classes of reference, with different proof obligations

**Exported object identities** identify a module, collection, Blob, Cell or a
NodeStore node that application code may retain and revisit. They need identity
and current liveness checks. A stale service instance must not silently access a
new object occupying its old storage. Generation and mutation-revision counters
never wrap into an earlier valid identity; exhaustion fails before mutation. The
root's static contract cannot prove
that a dynamically selected child is still live.

**Private structural links** connect a Map to its index nodes, a Queue to its
chunks, or an R-tree to its branches. They are created and modified only by that
collection implementation. Application code cannot decode, construct, free or
store these links independently. They are governed by the collection's
representation invariant, not by the general external-handle protocol.

A private link can therefore be an offset or slot index, without a separate
resource identity, incarnation, owner lookup and allocation validation on every
traversal. This is not a claim that a matching generation makes arbitrary bytes a
valid object. It is a change in which code is allowed to create such a link and
which capability is required to use it.

The corresponding trusted-code obligation is explicit: collection mutation must
remove every internal reference before returning a freed slot to its allocator.
An operation-local cursor cannot survive a free/reuse transition. Long-lived
iterators use the exported object's mutation revision plus a logical resume key,
or another explicitly checked cursor representation. Public NodeStore node IDs
remain exported generational identities; they do not become unchecked private
links merely because NodeStore is implemented with a tree.

The current raw Store API is already trusted infrastructure rather than a
sandbox against malicious code linked into the same canister. The new boundary
should express this honestly through sealed safe application APIs and a small
reviewed unsafe implementation contract for collection authors. Do not expose a
safe `from_offset` or arbitrary `free` operation that bypasses that contract.

## A concrete layout to prototype

This is a candidate geometry, not a proposed production format freeze.

```text
retained anchor                         stable anchor
  format / root contract / root handle    format / paired-store identity
  lifecycle state                         stable object-table root
  retained object-table root

object-control pages, separately allocated from ordinary payload
  hot slot[0] ... hot slot[n]
  cold ownership / retirement records

role- and size-class payload slabs
  private fixed-layout index nodes
  private sequence chunks
  separate value and byte-object allocations
```

A useful first hot control slot is 64 bytes: generation, object offset, logical
length, mutation revision, compiled layout ID and flags, plus allocation-domain
and cold-metadata references. Precise field packing is an experiment. Stable
control slots may live in stable memory; making all stable metadata retained
would impose the retained capacity limit on an otherwise much larger store.

Control pages are never recycled as arbitrary payload. A control slot's live
flag and generation are authoritative at that address even when its object body
has been freed. This eliminates the specific stale-interior-header problem of
searching for allocation authority inside arbitrary reused byte blocks. The
object table still needs a valid page mapping and checked bounds; a forged
address into a value slab must not be accepted as a control slot.

A practical first exported handle can retain today's full namespace identity.
Its lookup is amortized at object admission. A later 16-byte `(slot, generation)`
handle can make the single actor Store namespace implicit, but only after the
API prevents importing handles from another raw Store. Removing namespace bits
without establishing that boundary is not an optimization proof. Native hosts
that create multiple Stores need a brand or explicit host identity check.

Inside one collection, a private link needs only its offset or slot index. Its
backend is inherited from the collection's admitted allocation domain. Cross-
backend module and collection relationships continue to use exported handles.
An admitted direct view cannot survive body relocation. Growth may replace the
body only after previous views end, then re-resolve through the control slot. This
allows a body to grow without changing the exported identity; a schema conversion
must additionally invalidate old typed admissions.

Generated module records have fixed offsets for their scalar and handle fields.
Variable text and large variable values use a fixed descriptor referring to a
separate byte object; a small bounded string may instead have a fixed-capacity
inline representation. A Map's index stores key slots and compact payload
references, keeping large values outside the search path. The Store does not
require every collection to use Map's node format or key/value policy.

Allocator metadata should be cold on ordinary reads. Use fixed-size slots for
common object classes, with a bump frontier in an active slab and a free-slot
list or bitmap for reuse. Allocation slow paths obtain another slab or a large
extent. Bulk detachment must not require every ordinary read to touch an
allocation list, allocator tree or liveness bitmap for each private node.

The collection interface must request **exact layout size and alignment**, not
precompute the allocator's physical geometry. Current Map calls the global
`allocation_capacity()` helper, coupling value-slab requests to format 6's
96-byte block header and buddy classes. A replacement allocator that rounds
those already-padded requests again can lose the expected space benefit. Expose
a typed private slot/pool or an exact byte-layout request; let the backend choose
its class and return usable capacity only when the algorithm actually needs it.
A future R-tree should not know the Store's header size or buddy order either.

Align large slab boundaries to the IC regions under study and measure the
tradeoff. Packing small allocations from many tiny collections into shared slabs
avoids an eager 64-KiB tax per map. A growing collection can receive dedicated
index runs after a threshold; payload runs remain separate. Slab ownership is
not synonymous with module ownership: mixed slabs require slot-wise release,
while dedicated slabs can be released wholesale when their owner is retired.

## Access path

Application code can stay as it is:

```rust,ignore
impl<A: MutAccess> InventoryView<'_, A> {
    pub fn add_stock(&self, id: u64, count: u64) -> Result<()> {
        let listings = self.memory.listings()?;
        listings.edit(&id, |listing| listing.stock += count)
    }
}
```

The `edit` spelling is illustrative; this proposal does not claim that this exact
method exists today. The important point is that the memory representation stays
below the service API.

Conceptual generated and collection-internal code becomes:

```text
admit_module(memory_handle, scope):
    resolve its authoritative control slot
    check live generation and expected compiled layout
    obtain a scoped typed module view

module_view.listings():
    load its known handle field at constant offset
    admit that collection once for this operation or cached valid scope

map_operation(collection_capability, key):
    node = collection_capability.root_offset
    while node is a branch:
        view = private_node_view(node, compiled_node_layout)
        node = view.child_for(key)
    return view.selected_value(key)
```

For retained memory, `private_node_view` performs direct byte/scalar access at
known offsets. The generated layout uses integer storage representations and
explicit byte operations, not an unchecked `&RustStruct` over persisted bytes.
For stable memory, it reads the bounded required node into reusable workspace
once, then performs the same typed field operations locally. A single stable
fetch should include any needed framing/control bytes that share its source
page; do not first fetch a header and then independently refetch the same page
for payload merely because the old API split those requests.

A write operation obtains an exclusive collection capability. It performs
narrow stores, allocates or frees private slots through its allocation domain,
updates ownership only when a reference-bearing field changes, and publishes one
externally visible mutation revision before returning. Revision batching is a
clean validity boundary, not itself a demonstrated major optimization; the
isolated next-round publication and proof-reuse experiments did not improve the
representative operation costs. Do not ship those patches merely because they
remove a write or lookup in a source-level trace. This is not a local
transaction: a failing persistent mutation traps, and the IC restores the entire
execution. No undo buffer, destructor commit or journal is introduced.

A service facade is still just a handle plus the shared root access capability.
Constructing `self.memory.listings()?` must not hold `&mut Heap`, a mutable payload
slice, or a long-lived exclusive Store loan. Acquire the short object/byte borrow
inside a method, release it before the method returns, and keep physical views
out of ordinary application values. An endpoint can retain an Inventory facade,
call a second injected service, then call Inventory again in the same root scope.
The direct-access prototype's exclusive whole-heap borrow is an implementation
fixture, not the target service API. Simultaneously held private byte views or
callbacks need explicit disjointness/exclusion; sequential composed service
calls do not.

The operation scope is the validity boundary. It prevents incompatible reentry,
retirement or movement of an admitted object while its direct view is active.
Enforce exclusivity by canonical object identity, including aliases passed to
other services: either an operation-token borrow structurally excludes reentry,
or admission checks a shared active-capability guard. A shared `root::with` scope
or an `&self` service method alone does not establish this property. Do not call
application callbacks while holding private node views unless this same exclusion
is enforced.
Rust borrows alone do not prove correctness of arbitrary unsafe collection code;
that code must uphold the contract. A node free consumes or invalidates its
cursor. A reusable index must not be reached through an old cursor after reuse.
A view never crosses `await` or upgrade. IC deterministic time slicing is not a
new application access scope.

Do not hold a Rust slice across an allocation that can relocate its backing
buffer. Wasm offsets remain the useful address representation; a native Vec
backend can reallocate. Use short lends, re-resolve after growth, or a genuinely
nonmoving native backing. Private cursor identity is not permission to keep an
invalidated Rust reference.

## The generated ABI is the upgrade contract

A fixed layout is not the ordinary Rust ABI. Derives generate a versioned byte
layout with explicit field offsets, widths, alignment, integer endianness, enum
discriminants and referenced layouts. Its contract hash includes these choices,
the versions of reachable module contracts, and the exact retained/stable
collection ABIs: private node, chunk, value-slot and allocator-control formats,
plus the generated-layout algorithm version.
Changing private Map storage cannot silently preserve the same contract merely
because the application still writes `Map<K, V>`. Algorithm-only changes that
preserve the stored ABI need not force a conversion. Stored bytes never contain Rust
references, Vec/String headers, vtables, function pointers or transient futures.

Source-known shape checks execute during the build. Installation and upgrade
compare the actual saved root contract and lifecycle phase with the compiled
source/target contract before admitting typed views. Normal field loads do not
rehash the schema. Changing a field in the frozen V1 layout without advancing the
root's declared upgrade remains a compatibility error. A published V1 source
contract must retain its collection-layout definitions as well as its application
fields; importing a newly changed live Map ABI into both V1 and V2 does not freeze
V1. A declared future conversion needs an explicit frozen source reader/manifest
or must fail the build. There is no promise of automatic interpretation of an
old collection format. Our unreleased prototype still needs no adapters for its
abandoned formats.

V2 imports V1's generated source layout, constructs the target root and delegates
to child converters. Unchanged child objects keep their identities. Changed
objects get new bodies or identities according to the explicit conversion;
shared children require the existing conversion memo so two parent attachments
do not independently duplicate or convert one child twice. Source and target are
internal upgrade roots until publication, after which only the activated root
owns the application graph. IC installation/DTS supplies the atomic visibility
and rollback boundary.

A compiler fork is not the first requirement. Rust const evaluation, derives,
monomorphized accessors and a controlled allocator can express these layouts and
produce ordinary Wasm loads/stores. Inspect optimized Wasm and measured results
before adding a compiler plugin or post-link generator. The mo:fast source shows
that compiler integration can be valuable; it does not prove that Rust needs a
new compiler to remove this particular storage-engine protocol.

## Ownership and reclamation: keep the useful part first

Keep generational exported identities and automatic root attachment accounting
in the first replacement. Maintain durable edge counts for reference-bearing
application fields and collection values; scalar keys and scalar values take no
edge-maintenance path. Internal nodes do not become independently reference-
counted application objects. Reference counting here assumes an **acyclic
exported attachment graph**. Preserve compile-time strict reference-rank descent
where the types prove it, with a checked acyclic fallback for relationships the
types cannot prove. Checks occur when creating/changing attachments, not when
following every internal tree pointer. Arbitrary persistent cycles require a
different ownership/reclamation decision; cycles in transient service dependencies
are a separate issue.

Detached objects enter bounded retirement at the end of the outer write scope,
allowing detach/move/reattach in that scope. Transient service `Rc` values do not
pin objects. Physical reclamation later releases the object's private slots and
decrements its outgoing exported references. Persistent metadata needed by
reclamation must survive binary replacement independently of obsolete Rust
layout code. Retaining a compact outgoing-edge ledger is one valid way to do
that and is preferable initially to inventing an unqualified persisted destructor
bytecode interpreter.

Region-only ownership is attractive but insufficient as the sole mechanism:
shared child attachments can outlive a parent's region, and long-lived modules
can repeatedly replace values. A bump-only module arena leaks its churn until
module deletion. Use reusable slabs plus exported-object ownership instead.

A general tracing collector would make cycles and arbitrary sharing easier,
but adds root enumeration, barriers, phase persistence, bounded scans and
reclamation work. It can be a good later decision if the desired graph semantics
or measured edge costs warrant it. It is neither logically required for direct
typed access nor free because Motoko has one. Likewise, removing automatic
retirement to win a benchmark would abandon a user-visible semantic requirement.

## Review gates for the experiments

A raw dense-heap experiment can establish an attainable access cost. It cannot
by itself qualify the rooted Store. Report the omitted guarantees beside its
numbers, rather than presenting it as an equivalent replacement.

For each candidate, separate these comparisons:

| Comparison | What it answers |
|---|---|
| Existing algorithm, different Store substrate | Whether shared access machinery is responsible for the measured gain |
| Cold persistent object, first operation | Region access and admission cost in an ordinary message |
| Repeated same object/key in one message | Remaining CPU and warm metadata cost |
| Distinct keys and multiple modules | Whether cache/locality claims generalize |
| Variable values and handle-bearing values | Encoding, growth and ownership costs omitted by scalar maps |
| Delete/reinsert and allocation reuse | Whether a bump-only win survives a real lifetime workload |
| Actual V1-to-V2 retained/stable upgrade and late trap | Whether fast access preserves the required persistence boundary |

Use the same pinned PocketIC executable, memory64 artifacts, keys, input order,
message batch size and counter intervals for a new mo:fast comparison. The old
archive's one-message construction and locally built/warm point fixtures cannot
be used as the baseline for a cold rooted RSX object populated over many messages.
Neither counter interval is automatically total billed work; record GC and
message-finalization exclusions.

The [region probe](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md)
justifies combined stable reads and region-conscious layout experiments. It does
not establish a universal per-read fee, nor imply that copying complete 64-KiB
regions is optimal. Destination dirtying, workspace pressure and cache invalidation
must remain in the measured operation. Stable first-read behavior may make a
small one-shot stable fetch competitive with direct retained access for some
cold workloads; backend choice should follow the actual workload evidence.

## What this round changes in the decision

The completed isolated experiments support the direction, with different levels
of comparability:

| Experiment | Architectural consequence |
|---|---|
| [Matched rooted mo:fast](matched-mofast/README.md) | Preserve the current Map's favorable point-access locality; construction and small sequential operations remain targets. Body intervals are not whole-message costs. |
| [Dense adapter, unchanged Map/Deque](direct-store/README.md) | Metadata representation and allocation matter even with the old collection byte layout. Its transient controls, omitted graph/lifecycle and allocation-geometry leak prevent treating it as a replacement Store. |
| [Typed retained fields](typed-access/README.md) | A retained scalar need not pay the generic codec/block protocol. With 1,024 reads, repeat-pass instructions fall from 897,076 to 7,871 with scope admission, or 49,427 with admission on every operation. The cold single-read change is only 85,020 to 80,333. This is the clearest shared-access opportunity. |
| [Stable bounded fetch and node cache](stable-fetch/README.md) | A copying backend can benefit from retaining a fetched bounded object within its valid scope. Fetch coalescing without caching can move cost to the repeat access; copying whole source pages was worse in the raw fixture. The [full Store trials](stable-fetch/store/README.md) confirm gains and regressions, so the combined patch is not ready for unchanged adoption. |
| [Retaining the Store host](host-lifetime/README.md) | Useful lifecycle cleanup, but not a major collection speed solution. First single-Map reads barely improve, and some batches regress. |

The typed sequence has fewer features than current Deque and changes its
representation, so its large improvement does not isolate a Store-only gain.
Its real chunk reuse does, however, show that cheap direct access need not imply
an unreclaimed bump-only leak. The scalar comparison is stronger evidence for
generated fixed-field access. These prototypes omit marked-root/lifetime/upgrade
integration, and their microbenchmark ratios must not be promised to applications.

## Decision order

The matched mo:fast cohort now establishes that the largest shared-access target
is scalar/sequence work and Map construction, while several Map lookup intervals
are already competitive. The unchanged-algorithm Dense experiment and the typed
Cell/chunk experiment distinguish allocation/control metadata costs from the
remaining collection serialization path; keep those controls when evaluating
the integrated replacement. A resource-operation capability matters
as the proof boundary for direct access; merely batching a revision is not a
substitute for it.

The next production-sized experiment should be a typed Cell/module-field and
sequence vertical slice: retain root attachment, mixed backend handles, scoped
service composition and a real V1-to-V2 conversion, while replacing their access
representation. Require allocation reuse, detach/move/reattach and late-trap
rollback. Measure it against current code before migrating all structures.

Then adapt Map/RTree to private typed slots and allocator-independent requests,
retaining separate index/value placement and imposing a cold-footprint regression
gate. Do not discard the current locality advantage for a warm-loop result. Once
the replacement is qualified, remove the superseded prototype path rather than
keeping it as a second supported runtime. A scoped-capability implementation may
be the smaller implementation of this direction if it actually removes the
per-node protocol; batching revision writes alone does not.

Keep backend-specific physical access under the common typed object contract.
Treat host lifetime caching and combined stable fetches as complementary changes,
not substitutes for removing repeated per-node admission. Then measure realistic
nested modules and reference-bearing data before choosing a more radical
ownership or collection redesign.

The matched-cohort observations above come from the complete three-trial report.
The proposed layout and replacement access paths remain experiments. Review their
final provenance and omitted guarantees before selecting production work; the
numbers from a minimal engine are not a qualification of rooted upgrades.
