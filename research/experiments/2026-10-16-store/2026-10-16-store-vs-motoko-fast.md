# Store/CDK versus Motoko and mo:fast: access machinery

Research date: 16 October 2026. Five read-only investigators reviewed plugin/SDK
code generation, the Motoko runtime, RSX Store internals, CDK access and an
independent alternative design. The parent checked the findings, ran native
structural diagnostics and wrote this record. Neighbor repositories were read
only. **No production Store/CDK implementation changed in this investigation.**
The access APIs below are proposals, not delivered features or measured speedups.

## Main finding and a premise correction

mo:fast Map, Set, Queue and HistoryRing are not Rust collection runtimes. Their
OCaml compiler plugins emit Wasm over ordinary Motoko objects through a typed
compiler SDK. The Motoko RTS and several other plugins use Rust. Collection
registration declares `runtime = None; imports = []`:
[Map registration](../../motoko_experiments/plugins/plugins/mutable-map/compiler/register.ml),
[Queue registration](../../motoko_experiments/plugins/plugins/queue/compiler/register.ml).
Rust crypto plugins, by contrast, receive borrowed input/output spans and perform
ordinary statically linked Wasm calls; they do not explain these collection results.

The useful comparison is therefore **typed managed-object access versus repeated
access through a checked byte store**. Motoko's collections already operate on
application values. RSX repeatedly resolves identity and allocation metadata,
copies or decodes stored bytes, operates on temporary values, and publishes
metadata. This difference is present even for scalar values with no persistent
edges, before considering GC or different tree algorithms.

The [completed IC measurements](../../archive/benchmarks/reports/bench-2026-10-16-154217.md) establish the
current RSX costs. Historical mo:fast comparisons have different environment,
batching and output handling. Source traces identify work and design choices;
they do not assign a percentage of the instruction gap to each component.

## Source provenance

The plugin checkout is `d635e59a6dcb23f0ca7a89ddc12b6ec93845e1b3` and the main
Motoko checkout is `9f6ebeedc547e389a0529b4c91442e46b88fcbe0`. Source observations
use the actual files, not an assumption that HEAD equals a benchmark artifact.

Our imported Map reference is specifically
`plugins/benchmarks/results/comparator-dispatch/candidate`, whose recorded
compiler source is `92b1bde`. It is not the older mutable-map `final` archive.
Queue and HistoryRing round-two measurements also identify `92b1bde` and
PocketIC 10. The comparator SDK checkout currently has HEAD `27706ee`; review
found no diff from `92b1bde` in the cited compiler/SDK/RTS memory files. The main
compiler checkout and current delivered generators provide additional current
source evidence. Current generator details must not be attributed automatically
to every historical cohort.

For this particular imported Map cohort, both archived Map generator copies
match the current generator byte-for-byte. Its archived `build.json` records
compiler revision `92b1bde`, a dirty checkout, and the older version banner
`2.0.0-13-gfc7612098`; the banner alone is not the source revision. The archived
compiler SDK file hashes match the current comparator SDK files. These checks
support the access-mechanism comparison while leaving the benchmark environment
and harness differences explicit.

Relevant sources:

- [Imported Map reference provenance](../../../bench/reference/mo-fast/import.json).
- [Comparator compiler](../../motoko_experiments/comparator-sdk/src/codegen/compile.ml),
  [plugin SDK contract](../../motoko_experiments/comparator-sdk/src/codegen/plugin_codegen.ml).
- [Current Map generator](../../motoko_experiments/plugins/plugins/mutable-map/compiler/generator.ml),
  [Queue generator](../../motoko_experiments/plugins/plugins/queue/compiler/generator.ml).
- [Motoko value/object representation](../../motoko_experiments/comparator-sdk/rts/motoko-rts/src/types.rs),
  [heap allocator](../../motoko_experiments/comparator-sdk/rts/motoko-rts/src/gc/incremental/partitioned_heap.rs).
- [Native diagnostic source/artifact hashes](../../archive/artifacts/2026-10-16-store-fast/provenance.json).
- [Verified plugin/compiler archive hashes](../../archive/artifacts/2026-10-16-store-fast/external-source-provenance.json).

## What the Motoko plugin SDK provides

The plugin runs during compilation. It receives Motoko types, generates Wasm,
checks the generated representation and shares helpers when requested. The
runtime does not discover plugins or interpret a schema on each call. Arguments
can be evaluated once into Wasm locals without a compulsory argument-tuple
allocation. Shared Map helpers use a common word representation; comparator
selection specializes proven orderings while preserving a callback fallback.
This is not simply separate monomorphization of every payload type.

The SDK checks record fields, mutability, assigned types and array element types
while generating code. Runtime work remains for actual array bounds, option
presence, overflow and forwarding/barriers. Queue's complete `assertValid`
traversal is an explicit diagnostic, separate from ordinary operations that
preserve private representation invariants.

A value slot is one machine word containing a tagged scalar or managed pointer.
Arrays/tuples expose word-sized slots, and the compiler emits ordinary Wasm
loads and stores. **Record access is not uniformly a single fixed-offset load:**
records use hash-ordered field layouts, field lookup can search from a compiled
lower-bound index, and mutable record fields have a `MutBox` indirection. Normal
access still does not consult a resource directory or buddy allocator tree.

Objects have a forwarding word. Pointer mutation uses a small phase-dependent
barrier, not a persisted resource revision and edge ledger per field. Large
objects can remain behind existing managed references rather than being
serialized when their containing node is rearranged.

Synchronous plugin traversal introduces no GC safepoint. The SDK can resolve an
array once and retain a cursor while traversing it, including across allocations
inside that synchronous contract. RSX needs an analogous explicit lifetime for
validated facts, not Motoko's exact pointer tags or GC protocol.

Useful source locations in the main `motoko_sha` checkout's `compile.ml`:
plain load/store helpers around 1376;
forwarding/sanity/barriers around 2022–2120; record layout/access around 4056/4177;
array traversal/index bounds around 4437–4507; typed SDK operations around
9791–9869. See also
[SDK lifetime contract](../../motoko_experiments/motoko_sha/src/codegen/plugin_codegen.mli).

### Two infrastructure traces

**mo:fast Map get:** evaluate arguments → select comparator path → read root
reference → read each node's count and keep its entries array in a local → load
selected key words → follow child references → return the matched value. It does
not first copy an allocated node into a byte Vec. Array/presence/forwarding checks
remain. Map's iterator contract also has fewer runtime safeguards than RSX:
mutation invalidates iterators and callbacks must not structurally mutate the
same Map. RSX must enforce equivalent restrictions with scoped borrowing before
removing its stronger runtime protections.

**mo:fast Queue push into a nonfull chunk:** read back-chunk reference → load
packed start/count → store one existing element word → update packed position
and queue size. Full chunks take a separate allocation/reuse path. Ordinary
pushes do not serialize an owned payload into a temporary byte vector.

Ordinary Motoko allocation bumps a pointer within a partition; partition changes
and large allocations take slow paths. Copying that allocator alone into RSX
would lose reclamation: non-GC analogues need owned extents, slab free lists or
another explicit lifetime mechanism.

## Current RSX call path and measurement boundary

1. Endpoint enters the SDK context, checks its guard, decodes Candid, calls the
   application and encodes the reply. Synchronous endpoints create no async
   future. This is outside both benchmark counters.
2. Generated root access borrows services that were bound at startup. It does not
   reconstruct the service/dependency graph.
3. `with_store` / `read_store` **reopen HostedStore on every scope**. They acquire
   the exclusive lease, validate the retained anchor and Store superblock/stable
   anchor, and start empty Store location caches. These are fixed checks, not a
   global descriptor/resource/backlog scan.
4. Actor read/update creates a fresh access frame and checks the root catalog.
   Updates run bounded `reclaim_step(8)`. This is inside the body counter and
   outside the operation-loop counter.
5. Bound collection operations borrow the shared frame and perform Store work.
   This is inside the loop. Service bindings use generic dispatch; they do not
   allocate boxed services or clone the dependency graph per operation.
6. Scope exit finalizes touched pending disposals and destroys caches. Descendant
   cleanup remains bounded. No journal, savepoint or undo copy is present.

Sources: [root generation](../../../ver1/crates/cdk-rsx-macros/src/root.rs),
[HostedStore](../../../ver1/crates/cdk-rsx/src/wasm.rs),
[Actor/Access](../../../ver1/crates/cdk-rsx-store/src/binding.rs),
[Store opening and scopes](../../../ver1/crates/cdk-rsx-store/src/storage.rs).

The original Map report's “Store reopening” wording was accurate. Startup-bound
services and reopened storage access coexist. Later wording suggesting that
startup binding removes reopening should not be interpreted that way; this is a
documentation clarification, not a behavior change. Current report templates and
benchmark README make both explicit; immutable old reports/raw manifests remain
unchanged.

At 100,000 Map entries, retained construction costs 187,806.6 body instructions
per entry versus 187,696.4 inside the loop: only 0.06% is outside the loop. For
32 hits, the difference is 3,275.6 instructions per operation, 1.58% of body cost.
A single hit pays 101,237 outside-loop instructions, 12.52% of its body cost.
Removing fixed opening work would help small calls, but cannot explain or remove
the large loop-cost gap. These comparisons are from the same completed IC run.

The local `with_block_bytes` callback is type-erased as `dyn FnMut`; it is not
boxed and may be devirtualized. It is inaccurate to call the whole Store either
fully dynamic or entirely free of dynamic dispatch. Builds use release mode,
thin LTO, one codegen unit, wasm64 and SIMD; there is no debug-build explanation.

## Shared costs underneath collections

### Allocation validity is encoded in allocator topology

A cold block access validates resource identity/owner/storage, resolves arena
geometry, reads the **96-byte block header**, and checks every ancestor state in
the buddy tree. At minimum block size, that is 13 individual ancestor-byte reads,
plus arena fields and the block header, before the payload. The resource
**224-byte descriptor** is additional work.

This check has a concrete purpose: after a small block is freed, coalesced and
reused as part of a larger allocation, its old header can remain inside the new
payload. Its old incarnation may still match a stale handle. Removing the
ancestor walk without another authority would revive that stale allocation.
See `raw_block` around lines 840–915 in
[storage.rs](../../../ver1/crates/cdk-rsx-store/src/storage.rs).

Proposal: separate allocation authority from buddy placement policy. A live-start
bitmap needs 4096 bits, **512 bytes per 1-MiB arena**, at the current 256-byte
minimum granule. Allocation marks the exact start, release clears it before reuse;
a read checks that bit, then compares the handle against the current allocation
header's generation/owner/length. Every ordinary, group, control-block and
reclamation allocation/release path must maintain this authority. Buddy
metadata can remain for splitting/coalescing. This is a format change requiring
proof and tests, not an implemented shortcut. A slab slot-generation table is
another shared primitive with similar aims.

### Validated facts are repeatedly looked up

Per-scope descriptor and block caches are BTreeMaps with auxiliary FIFO storage
on reads. Write caches clear entirely at 64 descriptors or 128 block entries.
`free_raw` also clears the whole checked-block cache. A hot write-side block
access still resolves/checks its descriptor and searches a cache keyed by the
full resource/block identity. Cold reads populate transient allocator objects.
Read-side descriptor access still clones full descriptors; the recent field
projection optimization exists on Write only.

The missing abstraction is a private **checked resource/block access scope**:
validate once, then preserve the proof for a lifetime in which free, reuse,
retirement or incompatible mutation cannot invalidate it. This can eliminate
repeated lookups rather than merely make each lookup cheaper. Targeted cache
invalidation and a bounded replacement policy are smaller independent changes.

### Small mutations write much more than their payload

Every `write_block` stores the payload and an eight-byte resource revision.
`set_meta` increments the revision again and serializes all 224 descriptor bytes.
That descriptor includes fields unrelated to a scalar value change.

For existing capacity with no allocation or persistent references:

| Mutation | Actual backing writes |
|---|---|
| Cell<u64> set | 8-byte payload + 8-byte revision + 224-byte descriptor = **240 bytes / 3 writes** |
| Deque<u64> push into existing chunk | 16-byte framed slot + revision + 96-byte header + revision + descriptor = **352 bytes / 5 writes** |

The native diagnostic below confirms these source-derived totals. We can provide
narrow field writes and one resource revision publication per observable
collection mutation. This is combining ordinary writes under exclusive access;
it does not need undo storage, journaling or a second atomicity protocol. Essential
publication must finish explicitly, never depend on a destructor.

### Copying and temporary allocation remain in the common path

Retained memory already offers safe byte lending. Cell/Map value/sequence decode
uses it, but Map index reads still query capacity, allocate and zero a Vec,
copy the entire allocated node, and truncate to used bytes. **Ordinary lookup
then decodes keys directly; per-key byte Vecs belong to mutation `load()` paths,
not every scalar lookup.** The distinction matters when attributing cost.

`read_block_with` creates a fresh scratch Vec for each call. Retained lending
leaves it empty; stable decoding allocates/resizes it. Collection initialization
also often follows allocation-time zeroing with another initialized buffer that
overwrites the same bytes.

The codec already has `FIXED_SIZE`, `compare_encoded` and `encode_fixed`. Scalar
`encode_fixed` implementations write into caller storage, but several insertion
paths still use temporary Vec encoding. Some useful machinery is underused,
rather than absent.

Sources: [block lending](../../../ver1/crates/cdk-rsx-store/src/storage.rs),
[Map lookup/load](../../../ver1/crates/cdk-rsx-store/src/collections/map.rs),
[codec capabilities](../../../ver1/crates/cdk-rsx-store/src/codec.rs).

### Backend and temporary allocator work

StableMemory calls `stable64_size` for every read/write through `self.len()`.
Because the host lease owns the stable address space, it could cache length on
acquisition and update it after successful growth. Growth failure, bounds,
query snapshots and reopening still need checks/tests.

The canister's transient allocator uses one address-sorted free list in a fixed
14-MiB zone. Both allocate and free scan the list; no custom realloc fast path
exists. Many short-lived vectors and BTree nodes can expose fragmentation and
search costs. **Their share of IC instructions has not been measured.** The
native System allocator counts below do not measure these Wasm free-list scans.
Profile that allocator before selecting segregated free lists or another design.
Scoped scratch must remain separate from service objects and futures that can
live across messages; resetting the entire transient arena is not valid.

Source: [platform memory and allocator](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs),
StableMemory around 221–249; RuntimeAllocator around 258–368.

### Ordinary applications have another record-selection cost

`self.memory.collection(|m| m.listings)` obtains the module record through
`ModuleRef::get` / `Cell<Versioned<R>>::get`, then selects the handle. This decodes
the complete record. Collection microbenchmarks bind the collection identity
once and omit that cost. The parent/root ancestry is not traversed.

Generated field selectors or an operation-local revision-keyed record cache
could remove this work. A startup-only cache is insufficient if the owning module
later replaces the handle. Keep opaque child boundaries and observe current
resource retirement/replacement correctly.

### Reference accounting is not the scalar benchmark explanation

Scalar keys/values create no durable resource edges; the static leaf proof
already removes some old-value reference discovery. The large u64 benchmark gap
cannot be assigned to graph traversal or GC replacement.

Nested handles do maintain edge multiplicities, reverse links and disposal work.
Some graph paths repeatedly bypass the write cache. These need separate
handle-heavy diagnostics after the shared access primitive is established.
Compile-time rank proves acyclicity, not the current count of aliases. Removing
the edge ledger would require a different ownership/reclamation design and would
not be a transparent scalar optimization.

## Native structural evidence gathered in this investigation

These are **native raw-Store microbenchmarks, not IC metering**. The Store stays
open across setup/samples; Store-level location caches are warm and Read/Write
scope caches start fresh. They use VecMemory and the native System allocator.
Counters include logical lent/copied ranges, not necessarily byte copies or
physical page accesses. No source mutation changes the production hot path.

### Read amplification

The existing locality probe alternately builds three maps with 10,000 entries
each, then checks 32 separate read scopes. With 16-byte values and automatic
allocation affinity, each hit averages:

| Requested work | Calls | Logical bytes |
|---|---:|---:|
| Metadata | 71 | 839 |
| Index | 4 | 3,376 |
| Selected value | 1 | 16 |
| Total | **76** | **4,231** |

`contains` makes 57 metadata requests and four index requests, with no value
read. The test checks every result and confirms zero requested bytes belonging
to other maps. Thus useful value locality does not imply cheap metadata access.
The 4-KiB/64-KiB range columns are region accounting, not observed IC page faults.
Raw [locality table](../../archive/artifacts/2026-10-16-store-fast/locality/summary.csv).

### Tiny values and temporary allocations

The new [store_trace diagnostic](../../../ver1/crates/cdk-rsx-bench/src/bin/store_trace.rs)
counts complete raw Store access scopes. The fixture includes one 10,000-entry
u64 Map, Cell and Deque, so it differs from the locality fixture above.

| Operation | Backing reads / bytes | Backing writes / bytes | Native allocation requests / bytes | Realloc requests / new-size bytes |
|---|---:|---:|---:|---:|
| Empty Read or Write scope | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Cell<u64> get | 18 / 357 | 0 / 0 | 4 / 5,544 | 0 / 0 |
| Cell<u64> set, existing capacity | 17 / 349 | 3 / 240 | 3 / 3,648 | 0 / 0 |
| Deque<u64> push, existing chunk | 32 / 568 | 5 / 352 | 3 / 3,648 | 0 / 0 |
| Map single get | 77 / 4,224 | 0 / 0 | 8 / 8,920 | 1 / 384 |
| Map 32 gets, whole batch | 1,579 / 120,721 | 0 / 0 | 147 / 144,464 | 5 / 11,904 |
| Map scalar replacement | 78 / 4,392 | 5 / 736 | 70 / 10,856 | 7 / 912 |

Allocation bytes are cumulative requested sizes, not live heap. Reallocation
bytes sum the new requested sizes, not bytes actually copied. Optimizers may
produce different native/Wasm events. Scope teardown is counted, whereas Store
opening, fixture construction, value checks and formatting are excluded. No
backing growth occurs in measured operations. Raw [trace CSV](../../archive/artifacts/2026-10-16-store-fast/store-trace.csv).

These counts confirm shared overhead even for a Cell, where tree algorithm
choice is irrelevant. They do not prove that allocating a particular byte costs
a fixed number of IC instructions.

## Proposed shared machinery and safety contract

A private resource operation should contain already checked identity, placement,
descriptor location, current metadata and bounded workspace. A block view should
carry an allocation validity proof and expose explicit layout-aware accessors.
Retained backing lends bytes; stable backing fetches bounded windows into
reusable buffers. Both share layout and semantics without forcing a copy on the
retained path.

Generated persistent layouts can provide scalar offsets, bounded spans, reference
positions and field selectors at build time. Start with fixed layouts and scalar
fields/handles, keep an explicit variable-size path, and use existing codec
capabilities where they suffice. This is not persisting native Rust Vec/String,
references or arbitrary repr(C) values. Fixed offsets and a safe Rust `&T` are
different claims: alignment, padding and invalid enum/bool representations matter.

The application contract can stay unchanged: one root, opaque module attachments,
versioned memory, startup dependency wiring and scoped service methods. Collection
authors receive more capable low-level primitives. A future RTree or custom index
can choose slabs, blocks and windows without inventing ownership or allocation
validation again.

Mandatory conditions for this design:

- Build time proves layouts, field types, reference class and declared upgrade
  contracts. Current generation, liveness, bounds and alias counts remain dynamic.
- A validated allocation cannot be freed/reused/retired while its view remains
  usable. Enforce this through borrow lifetimes, consumed capabilities or checked
  invalidation epochs. Do not keep a raw pointer across calls or upgrades.
- A resource operation must keep descriptor/graph changes coherent. A retained
  reference update or internal allocation must not silently invalidate cached
  mutable metadata. Private capabilities do not justify ignoring internal mutations.
- No borrowed view permits user callbacks that can reenter incompatible mutation.
  Preserve existing nested-edit protection and release all views before await.
- One revision per collection mutation must invalidate cursors before the mutation
  returns, including two mutations in one message. One revision per message is
  insufficient without an equivalent per-operation logical revision.
- A new allocation initializes every readable byte before publication, including
  slack that callers can observe. IC rollback handles a trap; it does not make an
  exposed uninitialized byte safe during successful execution.
- Stable scratch cannot be overwritten while a view borrows it. Nested reads need
  bounded separate frames or a defined non-reentrant view API.
- Temporarily detached handles may be reattached in the same outer scope. Transient
  Rc/handles do not own persistence, and reference multiplicity remains authoritative.
- Essential writes finish explicitly. No journal, undo buffer, transaction staging
  layer or destructor-driven publication is introduced.

## Implementation order and acceptance criteria

1. **Add attribution to IC probes.** Measure raw descriptor access, block validity,
   eight-byte read/write, Cell and Deque, plus allocator allocation/free-list steps
   and metadata publications. Keep single and batch cases, retained/stable, leaf and
   handle-bearing values separate. Native evidence identifies work, not its IC cost.
2. **Remove bounded repeated work.** Cache stable capacity per lease, use immutable
   descriptor projections, target free invalidation, use fixed encoding and reusable
   scratch, and measure a cache representation that avoids kilobytes of transient
   allocation for tiny scopes. Each change keeps required dynamic checks.
3. **Introduce one shared resource/block access and mutation API.** Validate once,
   expose typed byte fields/windows, write only changed metadata, and publish one
   revision per collection mutation. Adopt it beneath Cell and a sequence first,
   then a tree to check that the design is collection-neutral. Keep the same app API.
4. **Separate liveness from buddy ancestry.** Prototype live-start/generation
   metadata or common slab slots. Test stale interior headers, cross-resource
   handles, same-offset reuse, retirement, allocation failure and trap recovery.
   No compatibility adapter is needed for this unreleased format.
5. **Generate module-record field projection and richer persistent layouts.**
   Preserve exact schema/version checks at attachment and upgrade boundaries;
   avoid whole-record decode for a selected field. A compiler plugin is an option
   if derives/ordinary Rust cannot express the necessary proof or code quality,
   not a prerequisite established by this investigation.
6. **Then profile collection algorithms.** Encoded-key search and tree packing
   remain opportunities, but should consume the shared access primitives rather
   than grow independent fast/unchecked memory managers.

For each stage, preserve native identity/lifetime/codec tests and run actual
new wasm64 artifacts through PocketIC, including upgrade and rollback. Compare
matched original/current workloads, then add application memory selectors and
nested handles so a microbenchmark optimization does not hide costs elsewhere.
Keep measurement overhead distinct and do not remove defenses based only on a
large benchmark ratio.
