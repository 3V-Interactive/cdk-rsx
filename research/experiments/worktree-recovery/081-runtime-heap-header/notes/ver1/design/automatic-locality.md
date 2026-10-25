# Automatic identity and locality

## Abstract

A shared persistence kernel must separate identity from placement. An application
attaches opaque module handles beneath one root and constructs typed collections;
it must not choose a
physical memory slot. Collection implementations decide which bytes are usually
accessed together, while the kernel automatically assigns storage and enforces
ownership, allocation lifetime and memory bounds. The representation must permit
search indexes to remain independent of large values.

This document covers physical placement and resource identity. The
[application memory layout and goals](memory-layout-and-goals.md) describe module
folders, opaque attachments, transient services and scoped access. The
[kernel whitepaper](kernel.md) specifies the complete implementation.

The separate [working-set placement proposal](../../memorywhitepaper.md) studies
compact allocation metadata, shared small segments and dense tree-node pools
under absolute 64 KiB charging. Its populated-ledger simulations are research; the policies below remain the implemented behavior until a candidate
passes actual safety and IC performance qualification.

The separate [closed static-root prototype](../../research/experiments/2026-10-20-minimal-runtime/README.md)
uses root-lifetime typed module slots and ordinary native containers in retained
slab allocations. It has no per-object identity/edge graph or dynamic detach.
The heap/free-list root survives startup, and only identical-artifact fully
drained KEEP is accepted. Its [actual IC gates](../../research/experiments/2026-10-20-minimal-runtime/RESULTS.md)
exercise retained native allocation reuse/rollback and drained root rebinding.
This is an isolated cost experiment, not the identity, placement or upgrade
contract specified below.

The next direct-runtime foundation separates native allocation domains through
`srrt-arena::Retained`: default Global stays transient; each persisted container
keeps its explicit allocator through growth/clone/drop. It reuses the platform
Heap's classes with separate retained page authority and no global mode switch.
The physical ABI recipe includes arithmetic-reached PageHeader as well as Heap,
Slab and FreeBlock; a stored-pointer graph alone is incomplete. Native contract
checks pass. The [nested IC fixture](../../research/experiments/2026-10-20-minimal-upgrades/README.md)
also preserves unchanged native payload addresses through root/child conversion
and restores the old allocator/state on a late trap. Module identity and binding
epoch separate owner identity from the current typed representation; module
create/attach/detach carries ownership accounting, while native values have no
individual Store identity. The composable foundation now has its own
[matched Heavy16 audit](../../research/experiments/2026-10-20-minimal-upgrades/heavy16-audit.json),
separate from the earlier all-retained control. Explicit allocation domains and
scoped ownership add measured page and computation costs; they do not inherit
the old control's numbers. Compact bound access and batched scheduling reads now
pass the [combined IC and Heavy16 gate](../../research/experiments/2026-10-20-minimal-upgrades/combined-access/heavy16-audit.json).
They reduce complete instructions while slightly increasing grown capacity; they
do not change allocation geometry or predict savings from colocating payloads.
Further work targets extra payload allocations without weakening the admitted
root contract.

## Native retained locality

The direct retained collection family uses the existing allocator for private
segments. One resource identity owns its directory and all payload blocks.
Map/Vec append segments without copying established payloads; HashMap rehashes
into a larger segmented table. Slots and nodes follow private segment addresses
after one scoped admission, with selected bounds checks and no full directory or
allocation-header scan. A segment address never becomes a public handle.

For wide records, `retained::IndirectMap<K,V>` keeps reference-free keys and
private addresses in the compact tree, with V values in fixed slots owned by the
same resource. `retained::NativeMap<K,T>` supplies domain-value lowering and
lifting on this layout. Searching does not stride over wide values; updates can
reuse their slots without allocating separately identified Cells. The complete
value graph still determines the collection's contract, ownership and bounded
retirement. This is a collection policy on the shared allocator, not a second
Store or application-visible address space. Independently shared mutable values
continue to use Cell identities.

Native HashMap groups hash/key/value spans into small tiles inside its existing
segments. For u64 keys and values, sixteen entries occupy one 384-byte tile,
bringing the three fields of a successful lookup close together. The tile layout
is compiled into the native ABI; it does not add directory entries or allocator
blocks. This is a proximity property, not a guarantee about IC tracked-region
alignment. HashMap/Vec iteration reuses each selected segment extent within its
immutable scope.

`retained::Map` and `stable::Map` choose both representation and backing in the
memory field's type. They share Store ownership and root upgrades. Placement is
still saved per resource. The current implementation lets module defaults place
encoded collections in retained memory, but that capability is deprecated and
will be removed after consumers migrate. The intended collection API offers
native retained and encoded stable representations only. No application slot
number or second Store is introduced.
See [the native authoring guide](../docs/retained.md) for the eligible values and
[the IC review](../../research/2026-10-18-retained-native-ic.md) for page-cost limits.

## Identity and discovery

Actor mode has one fixed root attachment, independent of Rust type names or
structural schemas. Child modules attach through typed `MemoryHandle` fields or
collection values; they have no catalog name, application-assigned owner number
or memory slot. A parent can attach many instances of the same child type.

The transient service declaration `memory: Memory<Mem::State>` does not create a
new attachment, owner or allocation group. Its generated constructor accepts the
module's saved opaque handle. Services and shared `Rc` dependencies form a graph
separate from persistent ownership, so a service can operate independently of
where its handle is attached. Creating its scoped view copies identity and access
capability without reading storage.

Owner roots use their saved direct slot/serial anchor; no general resource-kind
index or same-kind lists are maintained. The owner initialization mode preserves
root-before-resources admission and automatic disposal. Native roots and object
fields borrow bounded backing bytes; only decoded descriptor/allocation facts are cached.
Metadata misses decode fixed stack buffers without a raw-byte cache or write
patch index. Direct payload writes therefore need no root-copy refresh. These grouped Store
changes are experimental until the combined performance and lifecycle gate.

The kernel mints opaque resource identities. A handle identifies the kernel
namespace, descriptor slot and serial. Slot reuse never makes a committed old
handle current; execution rollback also restores identity counters. Handles
created only in an aborted execution must not escape its host boundary.
A handle from another memory domain is rejected before its
descriptor is interpreted. Block incarnations supply the corresponding guard
for reused allocations within a resource. The current format also records live
allocation starts in 512-byte bitmaps. This independent authority rejects stale
interior headers without walking the buddy tree on every block read. Allocation
and reclamation maintain it for every data structure in either backing. Retained
arenas use pinned 17-page provider runs: one 64-KiB metadata page containing the
live bitmap and 8-KiB buddy tree, followed by one MiB of payload. Runs need only
64-KiB alignment, so neighboring retained or runtime claims can use the physical
space without alignment gaps. Stable encoded arenas keep packed bands: 16 KiB
of live bits, the first 8-KiB buddy tree, the first one-MiB data arena, the remaining
248 KiB of buddy trees and the other 31 data arenas. The first stable data arena keeps initial
descriptor/root allocations near authority. Only data
arenas actually needed are grown. The first stable arena reserves the band's metadata,
trading unused capacity for nearby authority. This is not a promise that every bitmap band occupies one IC
mapping region: alignment and the actual retained base also matter.
Retained safe Region windows preserve their provider ownership checks through
all projections and exclude runtime/free holes and shared control bytes beyond
the Store's 512-byte root. Native private traversal retains direct physical
offsets. A wholly free retained arena returns its exact run after detaching all
free links and derived block/arena admissions. Native snapshot/reopen, mixed
runtime reuse, stale allocations and sparse-window tests pass; actual Wasm and
Heavy16 gates remain pending for the combined page-provider integration.
Shared allocator heads record a proven singleton in one unused address bit.
Claiming or merging that sole free extent can use nearby allocator metadata
without following its links into an otherwise untouched payload region. An
unmarked list still uses the ordinary path; it may also contain only one extent.
The allocator preserves eager coalescing and does not read an extra successor
just to improve this proof. Group-private heads stay untagged. This encoding
addresses allocator metadata locality rather than changing collection
algorithms or moving cleanup work outside the operation being measured.
The 64-byte allocation header keeps identity, extent and list/group membership;
compiled stable geometry and cached provider-admitted retained runs replace
per-arena magic reads. The provider owns the sole persisted extent directory.
Ordinary reads check live-start authority and full
header identity. An exact root from a freshly admitted descriptor reuses its
maintained allocation-start proof instead of rereading the bitmap: root setters
admit before publication and free clears the saved/cached root before reuse.
Header owner, incarnation, flags and extent remain checked. Nonroot and former-root
reads, new-root publication and free/reclaim retain bitmap admission. The root
shortcut does not extend resource lifetimes or admit external addresses.
Native images preserve their namespace
across reopen; copying an image preserves its identity and is not an independent
rekey operation. The IC host's retained and stable arenas share one Store
namespace and owner graph. Handles can cross those arenas in either direction;
independent Stores have distinct identities. Physical placement is stored in the
resource descriptor, not inferred from a service name or memory-folder path.

Automatic allocation must not become automatic reassignment during an upgrade.
Installation constructs the actor root and stores the handles returned by child
and collection constructors beneath it. Upgrade opens the same root attachment,
checks its saved contract and runs the declared root conversion. Retained child
handles preserve their identities; changed children are converted explicitly.
Declaration order,
startup order and compiler/linker identity play no role. Allocator metadata and
counters are part of the durable image. A newly added module or collection
receives fresh state without renumbering existing state.

Opening verifies the structural contract, memory revision and active generation.
An incompatible installed root is rejected unless the build declares its
conversion. Conversion builds and validates the replacement graph before
publishing the root. Renaming a Rust type or moving its file does not rename a
saved attachment; changing persisted field names or types changes the structural
contract and needs explicit version review. Revision changes require conversion
even when the structural shape remains equal.

Low-level hosts outside actor mode may explicitly label additional roots in a
shared Store catalog. That catalog stores exact label bytes and rejects compact
lookup-hash collisions rather than opening another root. Changing such a label
changes discovery identity. This low-level facility is not registration for each
ordinary application module; actor mode requires its single marked root.

The host must preserve the underlying byte image: stable memory through its
normal upgrade contract, retained memory through the checked keep-memory startup
profile. Stable payloads in the hybrid Store still depend on retained metadata,
so the complete graph requires the keep-memory upgrade profile. Volatile services
and caches are rebuilt after upgrade. Root discovery cannot repair an erased
backing image or infer a semantic conversion.

The implementation's descriptor capacity is a kernel-format parameter. It is
independent of `ic-stable-structures`' 255 virtual-memory IDs. No fixed 8-MiB
reservation or one-library-slot-per-map rule belongs to this contract.

## Allocation groups

A collection may create opaque allocation groups under its existing resource
identity. Creating a group does not expose an address or a user-chosen number.
The runtime group handle carries its resource's qualified identity. Compact
local group words can be persisted inside a collection and reconstructed using
that collection's validated resource. The kernel validates membership and
incarnation on use and reclaims the group with
the resource. Checked partial reads and writes continue to operate on ordinary
allocated blocks.

Module constructors choose retained or stable placement; child construction
through bound module memory restores that saved placement. Both arenas use the
same resource/ownership interface. Neither the service graph nor the spelling of
`Memory<Mem::State>` determines a physical group or partition.

Groups express placement intent. A B+ tree can use an index group and a payload
group; an R-tree may group spatial nodes separately from object records. Group
identity is not itself a physical region, and a group may acquire multiple
extents as it grows. Small groups begin with small extents, and active groups
receive larger extents to concentrate future allocations. Freed space remains
reusable; explicit bounded trimming and retirement release group reservations.

V1 starts ordinary group extents at 1 KiB and increases refills through 4, 16 and
64 KiB with demand; an individual large allocation can require a larger extent.
Coalescing returns free extents of at least 64 KiB directly to the shared allocator,
without first linking them into the group. Only smaller free fragments remain in
group lists, bounding allocation's local head searches below that threshold.
This is allocator geometry, separate from 64-KiB Wasm growth units, operating
system pages and replica mapping regions. It does not reserve a full mapping
region for every tiny collection.

Explicit group trimming drains only the eight possible smaller free classes,
largest first, once each. It does not repeatedly search the larger classes that
coalescing has already returned to the shared allocator. This preserves release
order, accounting and ordinary allocation policy without another metadata field.

Locality must also preserve useful allocation history. A sorted Map writer
reproduces compact promotion, payload growth and split-time capacities before
batching writes; matching final occupancy alone is insufficient. The IC can
charge different first-touch regions for identical byte counts at different
addresses. Source-block recycling therefore needs later-operation measurements
as well as a lower migration allocation peak. The
[bulk/migration experiments](../../research/experiments/2026-10-17-bulk-migration/README.md)
keep failed consuming policies separate from the accepted allocation path.

Module records and Cell share Object's header-aware growth policy. A new payload
reserves initialized space within the smallest physical class that holds its
actual encoding and the 64-byte header, capped at its compiled type maximum.
For example, 772 encoded bytes fit a 1,024-byte allocation with 960 usable bytes;
rounding the payload to 1,024 first would wrongly require a 2,048-byte block.
Later growth can reuse the declared initialized extent. Existing block slack is
not readable capacity, and opening an older oversized object does not compact it.
This is a shared allocation policy, independent of collection algorithms,
resource identity and retained/stable placement.

Small maps can use the shared allocator and delay creating private groups until
promotion. The existence of a module or map therefore does not imply an eager
group reservation. Locality is a collection policy over the shared allocator.

The Store owns allocation and reclamation correctness. The data structure owns
node format, search algorithms, grouping decisions, bounds and semantic schema.
These are separate crates: standard structures live in `cdk-rsx-collections`, and
independent crates receive the same public Store allocation, read-window, pool
and scoped-access capabilities. A crate boundary adds no placement group or
stored forwarding object. Neither layer assumes every persistent object is a map.
The shared object engine stays in Store because module records need it; Cell is
a collection facade over that engine. Placement still needs measurement on the
final cross-crate Wasm, even when requested reads and persisted layouts match.

## Searching without reading unrelated values

The selected ordered-map representation separates searchable key/index nodes
from value slabs. Index entries contain keys and payload locations. Branch
routing compares encoded keys without building owned branch vectors, using
binary search for compiled fixed-width keys and a bounded sequential pass for
variable-width keys. Fixed-key branches allow up to 128 separators within a
3,968-byte budget; variable-key branches and leaves remain limited to 32.
They use ordinary Store allocations. Structural fixed-key branch changes move
encoded separator/link ranges in one bounded buffer; variable-key branches use
owned vectors. Changed bytes still publish. Encoded comparison preserves the key
type's ordering. Fixed-width leaf keys use the same encoded comparison in a
binary search at their compiled entry stride; variable-width leaves retain
sequential parsing.
Comparisons, unsuccessful lookups and key-only cursors need only the index.
A successful exact lookup requests the selected value's byte range; it does not decode
or copy intervening values. Bounded ranges and allocated pages also fetch only
selected values. An entry stream with an unbounded end may instead prefetch at most
4 KiB of contiguous bytes from its
current leaf's payload allocation. Window bounds account for payload slots
whose physical order differs from key order. That owned window can contain neighboring
values and intervening reference-ledger bytes; only returned values are decoded.
It never fetches another allocation merely to fill the budget. Query cursors
reuse admission under an immutable scope proof; update and raw cursors check
identity/revision before using cached data. Public resource/root admission anchors
private internal traversal. Tagged links identify compiled node extents without
growing the links; leaf-owned ranges and stored slab capacity avoid repeated
descendant/payload allocation-header reads. The shared private decoding primitive
can lend a selected range directly from retained memory; stable memory reuses
scope-local scratch. Allocation/free and backing bounds remain checked. The result is
owned and cannot retain the lent slice. Reference ledgers remain available to
mutations and reclamation. Exact value reads exclude them; an entry cursor's
contiguous window may copy their bytes without decoding them. The byte budget
limits copying, not replica page faults.

RTree applies the same collection-author boundary to fixed 400-byte nodes:
checked public resource/root admission permits private descendant reads and
writes. Its owned cursor retains a transient proof per visited frame while
identity, revision and query remain valid. Decoding clears every frame's proof;
each supplied frame must establish its own ownership, incarnation and extent
before private access. Untrusted continuation bytes cannot supply that proof;
decode also requires strictly increasing frame depths within the 64-frame limit.
Applications authorize the tree and query independently. Altered positions may
skip or repeat matching results; authenticity is needed only when the application
requires tamper detection. See the [cursor contract](../docs/spatial.md).
These checks preserve node placement and page budgets. Node decoding fills a caller-owned bounded
nine-entry array; search and root collapse reuse that buffer. Stored occupancy
remains at most eight. Removal fills caller-owned storage and reuses a child
buffer across candidate subtrees, consuming it only after a successful match.
Insertion and splitting still carry owned 448-byte node results. Bounded
recursion does not establish an exact transient stack peak.

HashMap/HashSet use local hash-trie growth and exact-hash collision chains.
Sixteen-way branches and 32-group leaves use uniform 776-byte nodes. A singleton
group stores its key and value directly when their combined compiled object
width is at most sixteen bytes and both reference depths are known zero. A leaf
bitmap separates these bytes from external links, including unit/all-zero pairs.
Eligible derived records use the same object ABI; canonical widths do not decide
eligibility. Full-hash collisions use external chains with the same selected
object encoding. Other profiles retain canonical external key/value/ledger
allocations. Point routing borrows encoded nodes rather than building vectors;
inline reads need no separate entry access. Contains avoids value decoding even
when the node fetch includes inline value bytes. External small fixed prefixes
can be read together; equality precedes requested-value decoding. Hash format 3
records geometry and the compiled object profile without a legacy reader.
Fitting inline mutations retain encoded leaf positions and publish the changed
pair or appended group/header together with resource metadata. Full leaves,
collisions and external entries keep structural mutation and reference handling.
Bounded Hash clear visits its directory directly,
releasing an entry per budget unit without key/value decoding or a keyed search.
It publishes surviving partial nodes and changed ancestors during the traversal
and frees emptied nodes; external entry references still use ordinary release
accounting. Inline pairs have no separate allocation or ledger to release.
This preserves the resource and unread suffix without a deferred logical reset.
Small external entries and descendants use private
pools; large entries remain ordinary
allocations. RadixMap places fixed object encodings through 16 bytes in its
existing node value area only when their compiled reference depth is zero.
A separate presence byte handles unit and all-zero encodings. Derived records
qualify through their object layout, independently of canonical wire width.
Radix format 4 includes the eligible object schema and full contract. Other values and
overflow prefixes remain separate. Complete external encodings through 1,024
bytes, including the eight-byte value header and reference ledger, use private
size classes with exact lengths; larger values retain checked block identities.
Prefix/range traversal prunes excluded subtrees. Value-only streams omit returned
key clones through a compiled projection while retaining the working bound key.
These policies belong to Collections, not Store dispatch.

Radix mutation routes through borrowed node bytes, materializing prefix/child
vectors only for structural changes. Terminal replacement and removal from a
node with at least two children write only the twenty-byte presence/value area.
Splits, child insertion/deletion and unary compression retain full repair.
Descent records the exact child slot. An unchanged complete
link requires no parent write; a changed link updates only its eight bytes.
Occupancy changes and compression retain full structural repair. This preserves
stored geometry and revisions, but removal uses a bounded 32-byte ancestor record;
committed memory does not measure its temporary vector peak.

BloomFilter groups split blocks in private pages behind a sparse directory.
Its checked logical epoch permits clearing membership without touching every
page. Old pages remain allocated and are reset on reuse; a clear benchmark is
not a memory-reclamation measurement. The filter retains neither keys nor their
resource references. Hash mapping and saved seed/shape determine where bits
belong; changing them requires replaying keys from an authoritative source.

Forward/reverse scoped iterators, projections and convenience helpers remain in
the Collections crate. A Rust iterator does not require a new allocation group
or persisted object. Bounded copying into an attached destination preserves that
destination's placement; synchronous independent copies use the source's
placement. Richer mutation APIs still touch bounded affected leaves and use
ordinary reference accounting. Their API shape is not evidence of equivalent
cost: the [API benchmark](../../bench/README.md) measures each operation and size. Bounded Map/Set clear batches a leftmost-leaf prefix,
publishing per batch while retaining ordinary reference cleanup. When repairing
a one-entry deficit from the right leaf, clear transfers enough available surplus
for the remaining deletion budget plus the repair entry. This avoids repeated
single-entry repairs without changing leaf links or moving references between
owners. Ordinary deletion and branch repair retain their existing rules.

Values share bounded slabs to avoid a minimum allocator block per small scalar.
When key and value codecs prove zero reference depth and values have a nonzero
fixed encoded width, Map reuses payload slots. It derives occupancy from leaf
offsets, keeps unchanged values in place, and writes a new value plus the leaf
index. No persisted slot bitmap or free list is added. Growth, splits and
cross-slab rebalancing can still repack; variable and reference-bearing profiles
retain packed payloads and their ledgers. If both key and value are fixed-width
and reference-free and the leaf/slab has room, insertion or replacement edits a
bounded encoded index buffer and only its selected value slot. Zero-width Set
values need no payload write. General split/growth and reference-bearing paths
remain; unchanged stored geometry does not imply unchanged transient traffic.
Fixed-profile `edit`, `replace` and existing-entry `upsert` instead retain the
selected slot and key offset, decode only the old value, and publish their exact
changed ranges after the callback succeeds. `edit` preserves the stored key;
replacement/upsert preserve their supplied-key semantics. NodeStore delegates
only for this compiled profile. Map keys and values keep canonical wire encoding.
A collection can publish several byte windows and
its resulting metadata through one shared batch, using checked `write_blocks`
or the private-range interface when its ownership/range proof holds. This avoids a
revision/descriptor update per window, while allocation and reference changes
retain their own publication requirements. IC rollback remains the only rollback
mechanism. Initialized allocation likewise writes a supplied prefix once.
The same allocation/read/publication primitives remain available to other
collection implementations with different tradeoffs.

Eligible fixed-value slabs reserve a full leaf's slots when they fit within
3,968 bytes; compact roots reserve only their smaller capacity. Larger profiles
grow on demand. This uses spare storage to avoid intermediate slab growth, while
preserving key-only search. Subsequent payload writes cover live bytes; fresh
allocation still zero-initializes its reserved capacity.

Generated fixed-field module access requests the selected collection handle or
value at a compiled offset. Retained memory lends that window. Cold stable reads
in Read or Write scopes may copy the allocation header and bounded prefix ending at the
field together, then expose only the selected field after admission. Warm and
distant-field accesses stay narrow; payload writes keep their existing path. Fewer
early source reads can move a mapping charge to a later access rather than
eliminate it. Fully fixed objects cache admitted identity and extent within
the scope, never a pointer or value snapshot. A mixed record stores fixed fields
and variable-field descriptors in a prefix, followed by canonical variable tails
in the same allocation. Its fixed fields use checked narrow access; variable
fields still require complete-object decoding/repacking. Fixed setters write the
selected field and account only for that field's changed reference multiplicities.
These byte-range properties
are distinct from node locality: reducing metadata calls or copied bytes does
not by itself eliminate replica mapping costs.

Sequences use compact eight-byte private links and unframed fixed object slots.
Their 56-byte header omits the tail position, which follows from the first slot
and resource length. Nonstructural tail push/pop therefore avoids a header write;
front movement, structural changes and full-ring overwrite still update it.
Their private reads use the admitted collection's layout invariants, with backing
bounds enforced. Chunk and radix-node links now address slots in resource-owned
fixed-size pools. Each 4-KiB backing has one buddy header, local slab metadata and
a free bitmap; its slots have no individual allocation headers. Classes arise
lazily from requested sizes. A class's active allocation slab remains outside
its available list, preventing unrelated front frees from rewriting the active
tail's list links. One empty slab per used class remains for reuse,
while further empty slabs return to the buddy allocator. Header and external
value allocations retain public incarnation checks. Ordinary cursor steps lazily
copy a live chunk suffix into an owned byte window, then decode one requested
value. The logical window is bounded by 32 slots and 2,304 bytes; initialized
workspace is reused across chunks. This may copy unread neighbors when iteration
stops early. External descriptors may be prefetched, but payloads are fetched
only when requested and keep individual checked reads. Mutation/revision
admission precedes window reuse. Pages retain exact requested slot-run reads and
invalidate the window when advancing. These bounds do not measure allocator
capacity or heap peaks. The sequence's compiled policy shares the chunk class for logical
256-byte radix nodes only when the chunk payload is 256 through 512 bytes.
Other profiles request compact 256-byte index slots. Sharing this bounded class
permits related index/data slots in one slab stream without inflating indices to
the width of large chunks. These choices preserve collection ownership while
reducing per-node bookkeeping, with first-use reservations requiring measurement.

Release uses the existing scope-local class-control identity cache when resource,
stride and complete block identity match. A nonempty batch admits the live
resource once, while each slot still checks its slab and current free bit. Only immutable control authority is reused; mutable
control bytes and slot state remain current. Cache misses admit the live-start
bit and header/class prefix. Explicit private-slot batches keep bitmap/list
transitions immediate and publish aggregate counters and revision before return.
Hash clear buffers at most 64 addresses after reference release and flushes
explicitly; ordinary allocations retain checked frees. This changes repeated
metadata work, not placement or persistent cleanup scheduling.

Copying backends retain scratch's initialized high-water length across shorter
reads. They still fetch and expose only each requested range; the unused suffix
is private workspace. Nested callbacks use separate loans. Direct retained lending
is unchanged, and this does not reduce the requested backing-byte ranges.

The same pools serve Hash, Radix and Bloom's selected private structures. The
public `PRIVATE_SLOT_ALIGNMENT = 8` promises actual payload alignment through
compiled geometry. Collections may tag those low bits while retaining their
private ownership/liveness proof. The separate `ALLOCATION_ALIGNMENT = 256`
promise applies to ordinary block offsets, not every payload address.

Immutable Read admission keeps resource metadata, placement, inbound count and
reference depth after full descriptor validation. Complete resource identities
and the immutable scope authorize reuse; misses retain every admission check.
This compacts transient cache values without changing backing reads or allocation
placement. Mutable scopes still need complete descriptors.

Store retains at most 64 decoded write descriptors across successfully finalized
scopes. A slot-indexed table uses eight lazily allocated groups, avoiding a full
table allocation for a small working set. Identity, incarnation, owner and
liveness checks still execute on hits; metadata mutations keep entries current.
These transient entries neither own resources nor change persistent placement.
Startup drops installation/conversion admissions, and fresh binary startup
rebuilds runtime state. The transient allocator's control object has no forced
page alignment or page-sized padding; it uses 1,304 bytes with natural eight-byte
alignment on wasm64. Its members need no stronger alignment. Linker placement
can still straddle tracking regions, so final-artifact addresses and actual
touches determine locality; natural alignment makes no co-location guarantee.

## Qualification

The qualified round-8 packed Hash/Map edits, caller-owned RTree removal results
and borrowed Radix mutations retain current formats and allocation policies.
Fresh native/static checks, all three actual IC campaigns and the repeated full
suite passed; [the round record](../../research/2026-10-17-round8.md) separates
combined evidence from standalone results and rejected experiments.

The preceding round-7 inline Hash/Radix objects, sequence byte windows, caller-owned RTree buffers
and compact immutable admission passed native/static checks, fresh actual IC
campaigns and the repeated operation suite. The [round record](../../research/2026-10-17-round7.md)
separates standalone and combined evidence. Committed-memory results do not
establish transient peaks; first-item prefetch and recursive working buffers
retain their documented costs and limits.

Round-6 scratch reuse, private-slot batching, packed Map leaves, Radix parent-link
publication and exact current-root admission passed native/static checks, all
actual IC campaigns and independent source/evidence reviews. The
[round record](../../research/2026-10-17-round6.md) links lifecycle and mutation
qualification; the [matched report](../../bench-2026-10-17-055802-comparison.md)
preserves residuals and distinguishes committed memory from transient peaks.

The round-5 mutable-scope read fusion, Hash structural clear, Map/Set surplus
borrowing and direct large group-extent return passed fresh native/build checks
and actual IC campaigns, with independent source/evidence reviews. The
[round record](../../research/2026-10-17-round5.md) links their lifecycle, ownership
and clear/KEEP evidence. The [matched report](../../bench-2026-10-17-045958-comparison.md)
keeps measured costs and residuals separate from preceding results.

The round-4 inline-value, cursor-projection and pool-control reuse paths passed
native/build and fresh IC qualification. The [round record](../../research/2026-10-17-round4.md)
links boundary, lifetime and conversion receipts; the [matched report](../../bench-2026-10-17-041451-comparison.md)
keeps measured workload tradeoffs separate from the earlier evidence below.

The round-3 read and pooling paths, including the 1,024-byte Radix encoded-value
cutoff, passed source review, native/build checks and fresh IC lifecycle suites.
The [round record](../../research/2026-10-17-round3.md) links the tested ownership,
rollback, conversion and pool-boundary behavior. The [matched performance report](../../bench-2026-10-17-032600-summary.md)
keeps measured costs and residual tradeoffs separate from correctness evidence.

Logical byte separation does not prove zero physical read amplification. Node
headers, descriptors, allocation metadata, runtime buffers and IC mapping regions
also contribute. Small unrelated objects can still share a mapping region.

Measure alternating insertion into multiple maps followed by single-map lookup,
single-map key scans and mixed-map lookup. Hold keys constant while changing
value sizes. Distinguish logical byte requests from actual copies: diagnostic
wrappers must forward the lending API rather than force a copying fallback.
Record selected payload bytes, metadata bytes
and unique 4-KiB/64-KiB regions separately. Region unions are layout diagnostics,
not measurements of actual replica faults or total instruction charging. Report
allocation overhead and reuse alongside locality benefits. The implementation
status and executed measurements remain authoritative about delivered behavior.

Map performance qualification includes operations on a map that already holds
100,000 records: one exact hit or miss, one new-key insertion, and a lower-bound
seek followed by bounded entry or key-only iteration. Sample multiple positions
and interior gaps; restore the populated state before each independent mutation.
Report single-operation cost separately from batch amortization and construction.
A generic predicate find is a linear traversal and must not be labeled an indexed
lookup. These workloads are required evidence for future shared allocator and
access-layer changes, alongside sequence and module-field measurements.

The accepted [round-2 read/access changes](../../research/2026-10-17-round2-optimization.md)
retain this format-9 placement. Their
[qualification record](../../research/artifacts/2026-10-17-round2/qualification/qualification.md)
identifies fresh native/build and actual PocketIC ownership, reuse, rollback and
upgrade checks. This correctness result does not imply uniform locality
improvements: slot placement, first-use reservation and source-page overlap
remain workload-dependent. The round record links separately measured
performance, rejected variants and independent review. Historical
API and extraction results retain their own artifacts; prior results do not
automatically cover changed traversal or mutation paths.

## Implemented representations and next experiments

The [next Store experiments](../../research/2026-10-16-next-store-experiments.md)
motivated the implemented object fields and compact sequence links. The
[preceding implementation pass](../../research/2026-10-16-shared-store-performance-pass.md)
extended them with bounded owned read windows, mixed object prefixes and private
structural pools. Existing allocation groups remain active. Pool slots accept
exact requested lengths with eight-byte alignment, a 64-byte minimum stride and
a 3,968-byte maximum; this is current geometry, not a universal node-size rule.
Sequences request their payload sizes without a per-slot buddy header. Map still
has sizing policy coupled to buddy geometry and does not use these pools.
The [compact Store/Map pass](../../research/2026-10-16-compact-store-map.md)
adds packed authority bands, smaller block headers, encoded branch routing,
fixed-value slot reuse and shared private node access. Read-hot authority and private nodes need placement
measurements independently of allocator-only metadata. The reservation overhead
and both storage placements belong in those measurements.

Backend policies may differ: retained access benefits from compact direct
layouts; stable access may benefit from a bounded combined fetch and reuse of
fetched bytes. Larger copying caches also dirty workspace and may read irrelevant
data. Compare first and repeated access, tiny and interleaved collections, misses
and variable values. Preserve existing useful locality while qualifying the
replacement, rather than inferring physical savings from fewer API calls.
