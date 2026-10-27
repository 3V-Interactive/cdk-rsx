# Minima: collection-controlled stable access

Minima is an implemented experimental stable-storage foundation for fixed-width
collections. It gives each collection control over byte layout, fetch spans and
borrowed workspace. `cdk-rsx-engine-minima` owns storage and fixed encodings;
`cdk-rsx-collections-minima` owns the algorithms. It uses the existing Store tree:
scalar control fields, `Root` and collection descriptors are retained Nyxus Data,
while payload nodes live in stable memory. It is not a third Memory selector.

Exact relationship collections include mutable `PackedGraph`, `PagedGraph` and
`DeltaGraph`, plus frozen CSR/CSC `FrozenGraph`. The [shared graph guide](graphs.md)
owns their API, record-ID mapping and bounded traversal contracts. These store
exact adjacency, separate from the approximate cutset sampler. The
[collection guide](collections.md#graphs) summarizes graph choices and tradeoffs.

The current collections include mutable sequences and slots, exact bitmap
membership, frozen hash/sorted indexes and prefix sums, membership filters and
approximate summaries. Thirteen additional paper directions cover static
retrieval/perfect hashing, range/adaptive filters, set reconciliation, cutset
sampling, distinct/weighted/multidimensional summaries and relative-error
quantiles. The
[collection crate API](../ver1/crates/cdk-rsx-collections-minima/README.md)
owns the complete collection list, concrete algorithm variants and caller
contracts. Use [matched measurements](benchmarks.md) to compare equivalent
logical work, including preparation, construction, verification and retirement.

## Fixed records and physical ownership

Each collection exclusively owns whole, absolutely aligned **64 KiB stable
blocks**. Blocks contain sixteen aligned 4 KiB node positions; no other
collection or allocator metadata shares them. Allocation and reclamation use
whole blocks. Empty collections can remain unallocated, but a small populated
collection still pays the block minimum. Retained authority metadata is separate
from stable payloads, so reading a node does not first read its stable header.

`Fixed::WIDTH` determines encoded widths at build time: `u64` is 8 bytes,
`FixedBytes<10>` is 10 bytes and `FixedText<10>` is exactly 10 UTF-8 bytes.
Arrays, tuples and fixed records concatenate known field widths. There are no
per-entry lengths, field tags, varints or dumps of Rust padding and pointers.
Integers use little endian. Text width counts bytes, with no truncation or
implicit padding; arbitrary text up to a bound is a different representation.
Structural counts and links belong to node/collection layouts.

`FixedKey` additionally pins canonical identity bytes and a total comparison
consistent with equality. Numeric comparison need not equal lexicographic
comparison of little-endian bytes. Custom encoding/comparison sources and the
concrete collection contracts belong in the owner's admission dependencies.
Source-known geometry is checked at compilation. Runtime checks retain facts
not proved by private capabilities: exact provider Root, raw-block owner
generations, dynamic bounds and external input.

## Fetches and workspace

Choose the span the operation needs. A known fixed slot can use one narrow
read: for example an 8-byte vector value, one bitmap/register byte or a 32-byte
Bloom block. A hash bucket or sorted directory/leaf uses one complete 4 KiB
node. Grouped APIs reuse one bounding span per node for their batch; preparation and sorting
are explicit work. Several scalar reads of the same logical 4 KiB source page
can consume first-read eligibility, so fewer copied bytes alone do not prove a
lower complete-call cost.

When the selected execution environment supplies an eligible first-read path,
a direct read can avoid mapping untouched stable source pages. It still pays
API/copy work and can access or dirty its heap destination. Measure those costs
through request handling, lookup, reply and cleanup; see
[method entry](initpath.md) and [profiling](profiling.md).

Prefer scalar access when already distant requests offer too little source-page
reuse to repay grouping, scratch and sorting. Contiguous slice writes and shared
prefix, slot or quantile scans serve different access patterns; include their
caller preparation in the complete operation being compared.

[FrozenHashMap::get_many and FrozenHashSet::contains_many](../ver1/crates/cdk-rsx-collections-minima/src/frozen_hash.rs),
like [FrozenSortedMap::get_many](../ver1/crates/cdk-rsx-collections-minima/src/frozen_sorted.rs),
accept arbitrary keys and restore original result positions. Hash batches group
primary buckets and then backup misses with transient sorting scratch.
Singleton hash and sorted batches need no heap allocation for request grouping
or permutations.
[Graph sample_prefixes](../ver1/crates/cdk-rsx-collections-minima/src/graph_sketch.rs)
uses sorted vertices and nondecreasing prefix requests.
[SetSketch::observe_many](../ver1/crates/cdk-rsx-collections-minima/src/set_sketch.rs)
and [QSketch::observe_many](../ver1/crates/cdk-rsx-collections-minima/src/qsketch.rs)
reuse caller-owned entry scratch and preserve scalar intermediate increase
counts. Each API owns its length, ordering and scratch contract; include caller
preparation, sorting and output allocation in complete-call comparisons.

[SetSketch::joint_many](../ver1/crates/cdk-rsx-collections-minima/src/set_sketch.rs)
compares one reference cohort with up to 4,096 peers, preserving their order,
duplicates and scalar estimator results. It reuses the reference registers and
cardinality calculation; `joint_many_with_scratch` accepts reusable transient
reference bytes. A singleton uses the scalar path. The normal first-read and
mapped-read rules still apply; include any separate reference estimate in the
caller's measured work.

[CountMinSketch::estimate_many](../ver1/crates/cdk-rsx-collections-minima/src/count_min.rs)
preserves arbitrary input order and duplicates. It partitions requested counters
by logical source node, reads one bounding span per active node, and skips
later counters for keys whose minimum is already zero. Its explicit
`estimate_many_with_scratch` form reuses caller-owned transient entries; neither
form caches stable counters between calls. The convenience singleton uses the
scalar path without grouping allocation. Grouping can copy more bytes and do
more preparation than independent scalar estimates; choose it by the complete
workload, including scratch and output allocation.

Range filters stream selected metadata and payload spans rather than decoding
whole runs into temporary containers. Memento and Aeris keep metadata in
separate source nodes so a metadata lookup does not consume a payload node's
first-read eligibility. Aligned metadata words decode directly from the borrowed
span. Batch APIs still need to account for repeated source granules within the
same execution.

Memento scalar edits scan compact quotient metadata, then decode the selected
run and relocate only its affected displacement cluster. They do not decode or
validate unrelated payloads; `check_integrity` explicitly checks the complete
filter. This is payload-local mutation, not constant-time metadata lookup.

Grouped writes retain each collection's mutation contract. SlotArena slice
allocation preserves input order, scalar free-list choices and handle
generations. Eligible Counting Bloom batches and Bloom builds stage bounded
proposed images without sorting; counting changes preflight arithmetic before
publication. Dense Counting Bloom batches reuse initialized backing, refresh
selected populated pages and reuse a small counter mask per block. Frozen
hash/sorted indexes and ZOR omit zero tails using
zero-initialized block acquisition, including reuse. SetSketch and QSketch use
conservative bounds to skip noncandidates while preserving scalar
register ranks and intermediate increase counts; their estimators are unchanged.
Aeris streams payload nodes through the shared workspace for its complete
preflight check. Removal and refinement still validate the complete authoritative
backing set before publication. Compare complete scalar and grouped operations,
including their preparation and verification, before selecting either path.

The caller constructs `NodeBuffer::new()` once and borrows it with
`buffer.workspace()`. The buffer contains initialized bytes and needs no special
destination alignment or heap allocation. Stable source nodes remain aligned;
aligning the destination does not enable the IC first-read helper. `Workspace`
is a thin synchronous loan, shared sequentially by collections. Node views end
before its next overwrite. Return owned results or visit them synchronously;
no provider loan, node view or workspace may cross `await`.

A bound service can own initialized scratch between calls and lend it
synchronously, avoiding repeated buffer initialization. This is transient
workspace, not a stable-data cache. Its allocator and placement must earn their
page cost: moving scratch to another heap region can cost more than clearing it.
Drop any service-owned scratch pool during root teardown before KEEP. Compare
stack, inline and ordinary-heap placement with the same operation; initialized
scratch and its borrow state still contribute memory accesses.

First-read eligibility is local to each physical execution. An earlier header
read in a source page can change a later node's path. Repeated reads may use
native fallback, and heap scratch/control placement also affects charged
regions. There is no automatic Minima cache. Preserve exact workload and page
tracking boundaries when [measuring](profiling.md); exclusive blocks are a
layout guarantee, not a universal performance result.

## Root, Drop and restoration

Keep the retained `Root` and move-only collection descriptors in private
root-attached Nyxus Data. Owning descriptors cannot be cloned or decoded from
external bytes. Nonowning IDs do not grant ownership; slots also check their
collection identity and live generation. Collection Drop returns only its own
whole blocks through retained authority without a stable read or write. Reuse
changes generations and initializes the acquired bytes.

Each collection embeds one private `BlockAuthority` containing its retained
`Root` and owner identity. Its `PageDirectory` stores 16-byte physical-page and
generation pairs: the first sixteen are inline, with a scalable retained Nyxus
vector for overflow. Inline capacity is not an ownership limit. This reduces
per-block metadata but enlarges the collection descriptor, so placement still
needs complete-call measurement.

An opaque 16-byte `CollectionBlockRef` borrows the whole move-only collection
and carries a block base from its private admitted directory. The borrow excludes
Drop, retirement and truncation, proving live owner generation and physical
ownership. `Storage::read_collection`/`write_collection` retain exact provider
Root and byte-bounds checks without consulting the owner table again. Decoded
identities cannot construct this capability.

Raw `Block`s instead lend a 16-byte `BlockRef` to `Storage::read`/`write`, which
retain exact root, domain, live owner generation and bounds checks. A raw block
can outlive its collection, so collection retirement still invalidates its
access. Allocation transfer verifies the destination root and owner before
admitting a page. Release checks physical generation; Collection Drop returns
its owned blocks, then retires its owner. Storage wrappers forward both typed
access paths and their instrumentation without converting capabilities.

Growth can borrow the live collection through `CollectionAllocation`, avoiding
an extra retained Root reference per acquired block. `grow_collection` and the
virtual Hylix image use the same bulk acquisition path. It preflights the consumed
free-list prefix, reuse generations and exact fresh extent, reserves retained
directory/slot capacity, then grows physical memory once if fresh blocks are
needed. Reused blocks receive a new generation and are cleared before admission.
No spare payload blocks are acquired. Storage wrappers forward collection growth
to retain bulk acquisition, or use its default to preserve individual allocation
and fault hooks. Byte-access authority is unchanged.

Construct one `Arena` around the sole physical stable provider. If Hylix is
also needed, pass `arena.hylix_memory()` to its existing arena: this virtual
contiguous image maps to disjoint blocks under the same authority. Never
independently acquire a second stable domain. Provider/image leases exclude
duplicate bindings. Image growth acquires only missing whole blocks; an already
satisfied request returns without borrowing the physical provider. Existing
virtual-page mappings remain fixed across growth and reopening.

Retained admission includes each selected carrier's required interpretation
proof: its production implementation, relevant helpers, base engine and logical
fixed-value contracts. Owner-specific encoding, comparator, weight and
configuration inputs remain explicit. Physical admission follows the retained
descriptor and private allocator graph. Before KEEP, release transient Arena/Hylix
providers
and borrowed workspace. Reopen the admitted saved `Root` with `Arena::open`,
then recreate and open the same Hylix image if present. See the
[foundation setup](../ver1/crates/cdk-rsx-engine-minima/README.md),
[conventions](convention.md) and [upgrade rules](upgrades.md).

Expected rejection is checked before mutation. Backend mutation failures abort
the execution and use IC rollback; there is no local journal. Changed codecs,
hashing, ordering or geometry require explicit owner conversion rather than
opening existing bytes under a different interpretation.

The [foundation tests](../ver1/crates/cdk-rsx-engine-minima/tests/foundation.rs)
and [authority tests](../ver1/crates/cdk-rsx-engine-minima/tests/authority.rs)
exercise the storage boundary. Collection tests remain with their algorithms.
Native behavior, actual canister lifecycle and performance are separate checks;
a later algorithm or source change needs its own applicable verification.

## Approximate structures

Count-Min estimates supplied keys' frequencies; HLL estimates distinct counts.
Neither enumerates its original keys. Positive Count-Min weights and compatible
merges preflight overflow before writing. Dense batches stage a bounded proposed
matrix; that is not an undo journal.

SetSketch adds cardinality and similarity estimates; QSketch estimates the sum
of immutable positive weights over distinct keys. ExaLogLog uses the paper's
maximum/history registers and likelihood, and DDSketch estimates quantiles over
an explicitly supported positive range plus zero. OmniSketch S1 estimates
conjunctions from bounded per-attribute samples of unique append-only records.
These algorithms have separate statistical models, finite ranges and merge
requirements; the [crate API](../ver1/crates/cdk-rsx-collections-minima/README.md#caller-contracts)
owns their complete caller contracts. Payload size, register count and a nominal
error formula do not establish total physical space or complete IC cost.

OmniSketch packs complete fixed cells into aligned 4 KiB nodes. A cell uses a
16-byte header plus eight bytes per configured sample; cells never cross a node
boundary. Queries group selected cells by source node, fetch their bounding span
once and inspect only selected cells. Cell geometry belongs to the pinned
interpretation contract. A layout change requires the normal contract admission
decision; an earlier prototype image is not silently decoded as the new format.

Counting Bloom and cuckoo filters require an authoritative exact set. Mirror
successful insertions and deletions exactly once; a filter-positive result never
authorizes removal. Trap if a filter rejects after the exact set changed.
Cuckoo's finite search can return unchanged `Full` below its nominal capacity.
Binary fuse instead builds a verified immutable replacement from the complete
set. Choose filters by the required error rate, build/update pattern, reserved
space and measured exact lookups avoided, not scalar probe counts alone.

Memento and Aeris support bounded integer range queries; Breadcrumb supports
fingerprint counts and enumeration. Their changes need authoritative exact
state. Aeris refinement additionally needs complete backing keys and a committed
update after a confirmed false positive. Static Ribbon retrieval and PHOBIC
indices do not establish membership. Rateless IBLT sessions preserve immutable
snapshot/version identity, and external graph cut sampling requires authorized
simple-graph changes and a completed buffer flush. An incomplete decoder or
`NoSample` graph result is inconclusive.

The [collection API](../ver1/crates/cdk-rsx-collections-minima/README.md) owns
method names, scratch options and limits.

The [algorithm inventory](minima-todo.md) summarizes the additional variants.
