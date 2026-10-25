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

The kernel mints opaque resource identities. A handle identifies the kernel
namespace, descriptor slot and nonreused serial. Slot reuse never makes an old
handle current, and a handle from another memory domain is rejected before its
descriptor is interpreted. Block incarnations supply the corresponding guard
for reused allocations within a resource. The current format also records live
allocation starts in each arena's bitmap. This shared authority rejects stale
interior headers without walking the buddy tree on every block read. Allocation
and reclamation maintain it for every data structure, in either arena.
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
This is allocator geometry, separate from 64-KiB Wasm growth units, operating
system pages and replica mapping regions. It does not reserve a full mapping
region for every tiny collection.

Small maps can use the shared allocator and delay creating private groups until
promotion. The existence of a module or map therefore does not imply an eager
group reservation. Locality is a collection policy over the shared allocator.

The kernel owns allocation and reclamation correctness. The data structure owns
node format, search algorithms, grouping decisions, bounds and semantic schema.
Neither layer assumes that every persistent object is a map.

## Searching without reading unrelated values

The selected ordered-map representation separates searchable key/index nodes
from packed value slabs. Index entries contain keys and payload locations.
Comparisons, unsuccessful lookups and key-only cursors need only the index.
A successful lookup requests the selected value's byte range; it does not decode
or copy intervening values. The checked decoding primitive can lend that selected
range directly from retained memory; stable memory reuses scope-local scratch.
Index/node decoders can use the same lending path, with collection-specific
allocation bounds checked before any copy. The result is
owned and cannot retain the lent slice. Reference ledgers remain available to mutations and
reclamation without being part of the value-read path.

Values may be packed together within bounded slabs to avoid a minimum allocator
block per small scalar. Splits and merges can rewrite bounded affected slabs;
this tradeoff preserves lookup locality without claiming every mutation is a
single-field write. A collection can publish several checked byte windows and
its resulting metadata through one shared `write_blocks` batch. This avoids a
revision/descriptor update per window, while allocation and reference changes
retain their own publication requirements. IC rollback remains the only rollback
mechanism. Initialized allocation likewise writes a supplied prefix once.
The same allocation/read/publication primitives remain available to other
collection implementations with different tradeoffs.

Generated fixed-object module access requests the selected collection handle or
value at a compiled offset. Retained memory lends that window; stable memory
copies that window. A scope caches admitted identity and extent, never a pointer
or value snapshot. Scalar setters write the selected field; reference-bearing
setters preserve whole-record edge accounting. Records containing a variable
member still use the complete canonical encoding. These byte-range properties
are distinct from node locality: reducing metadata calls or copied bytes does
not by itself eliminate replica mapping costs.

Sequences use compact eight-byte private links and unframed fixed object slots.
Their private reads use the admitted collection's layout invariants, with backing
bounds enforced. Their current blocks still use the shared buddy allocator and
its headers; no independent slab allocator is claimed. External value allocation
identities retain public incarnation checks.

## Qualification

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

## Implemented representations and next experiments

The [next Store experiments](../../research/2026-10-16-next-store-experiments.md)
motivated the implemented object fields and compact sequence links. The existing
allocation groups remain active. Future private pools should accept exact layout
size/alignment; collection node sizing should not embed a particular allocator
header or rounding rule. Sequences request exact payload sizes, while Map still
has sizing policy coupled to the current buddy geometry. Read-hot authority and private nodes need
placement measurements independently of allocator-only metadata.

Backend policies may differ: retained access benefits from compact direct
layouts; stable access may benefit from a bounded combined fetch and reuse of
fetched bytes. Larger copying caches also dirty workspace and may read irrelevant
data. Compare first and repeated access, tiny and interleaved collections, misses
and variable values. Preserve existing useful locality while qualifying the
replacement, rather than inferring physical savings from fewer API calls.
