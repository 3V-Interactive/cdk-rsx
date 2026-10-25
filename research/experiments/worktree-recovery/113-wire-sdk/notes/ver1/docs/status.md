# Implemented scope and qualification limits

`ver1` is an executable prototype. The [whitepaper](../design/kernel.md) describes
its current architecture; [verification](verification.md) records the executed
checks and distinguishes historical measurements from the current revision.
The application SDK is cdk-rsx, a local wasm64 CDK fork using Store exclusively;
the old standalone host and CDK storage helpers are removed. All four ordinary
canisters use typed SDK endpoints and synchronous root access; the SDK owns
architecture gating. Optional root startup service graphs wrap the already validated Module,
with the exact memory type checked at build time.

The pinned compiler is `nightly-2026-10-15`; all crates use edition 2024 and
resolver 3. Applications mark `root::memory` with `#[cdk_rsx::root]`, use immutable
`root::read` for queries and `root::with` for updates. Typed native descriptors
generate bounded public Wire JSON and client codecs for each binary revision. Raw controlled methods emit a
separate inventory. The Rust `cdk-rsx-wasm` build tool validates the complete
final module, IC signatures, startup layout and public/raw export union.
SIMD128 is enabled in the controlled compiler profile; scalar builds exist only
as a benchmark control. The Store suspension lint supplements the runtime lease
guard; neither changes the persistence of ordinary Rust futures.

## Current implementation and qualification

The current Store format is 11, native Map format is 5, and native HashMap
format is 2. Ranked targets omit reverse cycle-check links; exact counted
ownership and bounded reclamation remain. Native collections support owning
handles and generated slots for records, variants and bounded dynamic values.
Small immutable values can use `ValueSlot` inside a containing head, with an
ordinary Cell fallback for larger slots. Reference-free Cell replacement skips
the unused old payload read while retaining admission and publication checks.

The selected [compact-value and Reactor-body composition](../../rrt/research/final-compact-body-qualification-2026-10-19.md)
uses ABI2 ValueSlot buffers and body-specific 256-byte inline storage, with wide
private Reactor records in IndirectMap. Full eight- and sixteen-canister workloads
use about 21.1% fewer instructions than the preceding pooled-outcome runtime;
Chat uses 10.1% fewer. Chat average latency rises 0.64 ms at the fixed offered
load; its aggregate logical Wasm high-water rises 23 MiB across 64 canisters,
while the heavy workloads use less. This is allocated address space, not live
payload size or resident RAM. Actual lifecycle gates cover compatible KEEP,
incompatible-layout rejection, large fallback, aliases, rollback, retained partial
joins and exact queued payloads.
The [populated SDK screen](../../rrt/research/qualification/final-compact-body-sdk-2026-10-19/README.md)
retains exact instructions, outcomes and reported memory across all 2,568 calls.
Component native checks and final focused checks have distinct source boundaries;
earlier broad receipts below are not reruns on this composition. None of these
results establishes complete Motoko feature parity or universal heap-speed access.

The [runtime heap](runtime-memory.md) now reserves 1 GiB, with one allocator managing the codec, lower and upper
ranges around the fixed bootstrap.
Retained data starts at 1026 MiB. Startup resets only the 2 MiB stack/static
range and rebuilds runtime ownership; old heap bytes are not securely erased.
The [qualification](../../research/2026-10-18-runtime-heap-1g.md) covers matched
application performance and actual large-allocation/async/KEEP/rollback gates.
The physical platform format is 2; the old geometry requires a fresh install.

Controlled RRT/HRRT communication and Rechain payloads use shared
[`cdk-rsx-wire`](wire.md). Public actor interfaces use bounded Wire argument
tuples and direct declared replies. Only fixed external protocols such as IC
management retain their required Candid codec. Raw methods have explicit
pre-copy bounds and Wire limits. Private init
and upgrade hooks select bounded decoders before Store initialization/reopen.
Semantic protocol markers reject roots containing old queued Candid bytes;
there is no old-format reader or conversion. The
[frozen RRT heavy comparison](../../rrt/research/ic-wire-heavy8-2026-10-19.md) and
[boundary audit](../../rrt/research/ic-wire-candid-boundary-audit-2026-10-19.md)
distinguish measured sources from subsequent example/lifecycle follow-ups.

The SDK uses a compact [runtime codec allocation area](runtime-memory.md) for
public typed calls/replies and its Wire facade. It preserves each codec's
validation and ordinary Rust lifetimes, falls back to general memory, and changes
no persistent format.
The [matched report](../../bench-2026-10-18-candid-allocation.md) records complete
endpoint costs and rejected allocator policies at its historical Candid source.
Those recorded codec/allocator policies are historical; their measurements do
not retroactively qualify the public Wire conversion.

The [qualified retained optimization](../../research/experiments/2026-10-18-retained-upgrades/selected-qualification.md)
is integrated into main: height-grouped native Map pools, tiled HashMap access,
segment-reusing iteration, fused admission and a bounded coherent control cache.
That qualification used Store format 10, native Map format 4 and native HashMap
format 2 with explicit startup/contract guards; these native formats are distinct
from encoded collection formats cited in earlier rounds below. That SDK passed 791 native tests and
ten fresh IC upgrade/failure artifacts. Performance and memory tradeoffs remain
in the dated report; the implementation does not establish universal heap parity.

The [direct retained family](retained.md) adds native Map, HashMap and Vec,
compiled `Retained` value ABIs, segmented access through the shared Store,
explicit stable facades, and ordered native Map conversion through the existing
root upgrade engine. Its initial qualification covered fixed, reference-free
values. Owning handles and generated native slots are now supported; arbitrary
Rust heap objects are still excluded. Changed
HashMap/Vec layouts still need a collection conversion adapter. These new paths
have a dedicated [PocketIC campaign](../../bench/retained-native/README.md);
older qualification below applies to the encoded implementations and is not
retroactive evidence for native access.
The earlier [initial run](../../bench/retained-native/benchmark-2026-10-18.md) passed
four fresh Wasms, actual KEEP/ABI-conversion/rollback/lifetime gates, and all
45 cohorts / 1,215 timed samples with matching source manifests. Its tables
separate single calls from warm batches and matching-core from standard-library
heap controls; direct access does not make every operation heap-priced.

`retained::IndirectMap` and `retained::NativeMap` add pooled wide values behind
the native ordered index. They retain the complete typed owning graph without a
resource identity per entry. Takt uses this representation for private execution
and node records; public mutable aliases still use Cells. The
[application results](../../rrt/research/takt-native-heads-final-2026-10-19.md),
[actual IC lifetime gates](../../rrt/research/native-map-lifecycle-ic-2026-10-19.md)
and [SDK regression screen](../../rrt/research/native-map-sdk-regression-2026-10-19.md)
qualify this increment. They do not establish universal heap or Motoko parity.

The [bulk-construction selection](../../research/2026-10-18-bulk-construction.md)
adds a bounded Map writer preserving actual payload growth and split history,
reuses it for ordered copies/Set merges, and simplifies allocation-group trim.
HashMap and HashSet accept owned arrays through `extend_batch`; input order and
ordinary insertion remain unchanged. Hash conversion reads its frozen source
directly and omits a redundant target membership probe. The grouped Hash writer
and source-consuming migration experiments failed later-operation gates and are
absent from the selected implementation. No format migration, reservation hint
or alternate runtime mode is introduced.

The selected bulk-construction SDK revision passed native/static checks, thirty fresh actual PocketIC
correctness artifacts, complete API coverage through disjoint verified evidence,
and dedicated conversion controls. [Verification](verification.md) and the dated report give exact source
and artifact boundaries. Normal source collections still coexist with their
replacements until activation and cleanup; no automatic multi-message consuming
fallback is implemented.

The preceding [Store follow-up](../../research/2026-10-17-store-next.md) qualified
streamed traversal, frame publication, installation progress, Principal object
fields, descriptor initialization and raw lifecycle fixes. Its native/static
checks executed 1,349 Rust tests; all thirty correctness Wasms passed. Its
[matched suite](../../bench-2026-10-17-225442-comparison.md) preserves its own
source boundary and is the current round's unchanged-workload baseline.

The preceding [populated-app trial fixes](../../research/2026-10-17-trial-fixes.md) add
header-aware Object headroom, post-finalization maintenance completion, Principal
persistence by default through the SDK, and coordinated canonical build capture
and publication. They add no ordinary-call status scan or runtime schema tracker.
Store format 10 also keeps a conservative singleton proof in existing shared
free-list heads, avoiding cold free-payload reads during unlinking without adding
metadata bytes or deferring coalescing. Final native/static checks passed with
1,329 Rust executions, and fourteen fresh format-10 application Wasms passed actual
PocketIC lifecycle checks. Concurrent real V1/V2 builds reproduce their qualified
serial artifacts exactly. The complete thirteen-family matched benchmark passed
with measured tradeoffs: some Cell operations improve, small instruction
increases remain, and no committed memory or capacity metric increases. Five
existing app retests and two large populated conversion runs also passed, with
no SDK correctness blocker. The [app record](../../research/2026-10-17-trial-app-retests.md)
preserves capacity gains, individual instruction increases and changed cleanup
work separately. [Verification](verification.md) records the exact source
boundaries, performance scope and research-wrapper retry.

The preceding [playground remediation](../../research/2026-10-17-playground-remediation.md)
adds independent-app builds, finite compile-time recursive type graphs and
stricter decoded RTree cursor admission. Recursive owned module types now retain
ordinary opaque handles and counted attachment lifetimes; their resource graphs
remain acyclic. The new contract identities replace earlier prototype identities
without compatibility adapters. Native/static checks and 29 fresh correctness
Wasms passed. The focused performance gate found exactly unchanged instructions
and committed memory across 1,092 cases; [verification](verification.md) records
the scope and remaining compile-time scaling limit separately from earlier runs.

The preceding qualified [round-8 source](../../research/2026-10-17-round8.md) adds packed Hash
mutations, exact fixed-slot Map edits, caller-owned RTree removal results and
borrowed Radix mutation routing with narrow terminal writes. Fresh combined
native/static checks, all 27 actual qualification Wasms and the repeated benchmark
passed. The [141508 comparison](../../bench-2026-10-17-141508-comparison.md) preserves
all 92 instruction residuals and unchanged observed memory.
That round left Store behavior, public APIs and persisted formats unchanged; Map keeps
canonical wire keys and values. The preceding records qualify their own sources.

The qualified [round-7 source](../../research/2026-10-17-round7.md) adds inline
Hash object pairs in 32-group leaves, object-based Radix values, lazy sequence
cursor byte windows, caller-owned RTree working buffers and compact immutable
admission facts. Hash format 3 and
Radix format 4 include their compiled object profiles; Store format 9 and
application/root APIs are unchanged.
Fresh native/static checks, all 27 actual qualification Wasms and the repeated
full suite passed independent review. The [114639 comparison](../../bench-2026-10-17-114639-comparison.md)
preserves all 154 body-or-inner residuals. Preceding checkpoints retain their own
source boundaries.

The qualified [round-6 changes](../../research/2026-10-17-round6.md) reuse initialized
scratch, batch private-slot release during Hash clearing, keep eligible Map leaves
encoded, narrow Radix parent writes and reuse exact current-root allocation-start
proofs. Stored formats and application methods stay unchanged; trusted collection
authors gain an explicit bounded slot-release API. Fresh native/static checks,
all 27 actual qualification Wasms and independent source/evidence reviews passed.
The [matched result](../../bench-2026-10-17-055802-comparison.md) retains workload
tradeoffs. Earlier records keep their own exact source boundaries.

The implemented [round-5 changes](../../research/2026-10-17-round5.md) extend cold
fixed-object reads to Write scopes, add bounded structural Hash clear, batch
right-leaf surplus borrowing during Map/Set clear, and return large coalesced group
extents directly to the shared allocator. Grouped allocation's free-head searches
are bounded below the shared-return threshold. These changes
introduce no persisted format, application API or field-value cache. Fresh
native/static checks, all 27 actual IC qualification Wasms and independent
source/evidence reviews passed. The [matched result](../../bench-2026-10-17-045958-comparison.md)
records combined costs and residuals. Earlier records retain their own frozen sources.

The qualified [round-4 changes](../../research/2026-10-17-round4.md) add
inline fixed reference-free values, compile-time value-cursor projection and
shared private-pool control identity reuse. Release still checks the current
resource, slab and free bit; no new cache fields or public API are added.
Fresh native/static checks and all 27 actual IC qualification Wasms passed.
[Verification](verification.md) records coverage and provenance; the
[matched result](../../bench-2026-10-17-041451-comparison.md) preserves residuals.
The earlier records below retain their own frozen inputs.

The qualified [round-3 changes](../../research/2026-10-17-round3.md) add lean
allocation release, paired counters, immutable Object read fusion, fixed-layout
Hash point reads and Radix value pooling through 1,024 complete encoded bytes.
Independent source, native/build and all three actual-IC campaigns passed.
[Verification](verification.md) records their coverage and lineage; the
[matched benchmark](../../bench-2026-10-17-032600-summary.md) records measured
costs and residual tradeoffs.

HashMap, HashSet, RadixMap and BloomFilter are integrated through the common
Store author and scoped field interfaces. Source review, native/build checks and
both existing and dedicated IC lifecycle suites passed. Their
[integration record](../../research/2026-10-17-new-collections.md) links the
qualification and limits; the [expanded benchmark](../../bench-2026-10-17-022339-summary.md)
provides the separately audited absolute performance baseline.
The shared additions expose existing private-slot alignment and size conversion
frames from compiled cursor bounds.

The qualified [round-2 source](../../research/2026-10-17-round2-optimization.md)
adds smaller immutable admission facts, shared helper inlining and private RTree
descendant access. Format 9 and stateless sequence views remain unchanged.
Its [correctness qualification](../../research/artifacts/2026-10-17-round2/qualification/qualification.md)
passed native/static contracts and all 13 freshly built PocketIC artifacts.
[Verification](verification.md) records exact counts, coverage and provenance.
The [preceding round](../../research/2026-10-17-optimization-round.md) retains its
own frozen source and evidence. The new collection qualification reran the shared
lifecycle suite and added dedicated collection/conversion cases.

The [API expansion](../../research/2026-10-16-collection-api-expansion.md) added
fallible scoped Rust iteration, ordered navigation, richer mutation, bounded
clear/retain and missing views across the standard collections. See the
[application guide](collections.md). Correctness checks and the
[complete API measurement matrix](../../bench/README.md) provide separate evidence.
Historical format-8 reports apply to their frozen sources; they do not establish
the performance of this implementation.

## Crate boundary

`cdk-rsx-store` owns shared memory, typed objects, codecs, root/module lifetimes,
scoped capabilities and generic conversion. `cdk-rsx-collections` owns standard
structures, views and the `UpgradeCollections` extension. It depends on Store;
Store and the SDK do not depend on standard collection implementations.
Independent crates use the same `CollectionAccess`, `MemoryField` and
`CollectionConversion` interfaces. There is no runtime loader or privileged
built-in path. The [independent example](../examples/custom-collections/README.md)
uses Store alone. These interfaces are trusted implementation boundaries, with
sealed scope authority and explicit representation/reference obligations.

The [extraction record](../../research/2026-10-16-collection-crate-boundary.md)
records the preceding qualification. Fresh native/build, independent-collection and
actual-PocketIC checks passed for the extracted implementation, with independent
source/artifact review complete. [Matched final-artifact results](../../bench-2026-10-16-201108.md)
preserve the measured ordinary-operation performance and memory snapshots; old
reports describe their frozen sources. Custom algorithms and temporary upgrade
bookkeeping need their own workload measurements.

## Ordinary access and allocation

One logical kernel combines retained and stable arenas in the IC host. Resources
have persisted placement, one namespace and one owner-scoped reference graph.
Resource handles carry a 128-bit kernel identity, reusable slot and nonreused
serial; allocation handles also have an incarnation. Cross-arena handles work in
both directions. Foreign kernel/owner handles remain invalid.

Each resource slot directly locates an immutable descriptor page and its
record; descriptor lookup does not traverse an index. Sparse exact-u64 Patricia
indexes locate owner/kind metadata in at most 64 branch decisions plus a leaf.
Owner metadata indexes catalog kinds and stores the retirement head. `Store::open` checks fixed anchors/geometry; it scans no
resources, descriptor pages or retirement backlog. Later operations check only
the metadata paths they access. No authoritative cache must survive between
messages. The SDK keeps the existing Store in transient TLS between exclusive
scopes; binary startup resets it. Actor bindings reuse a catalog lifecycle proof
only while its admitted descriptor revision remains unchanged. A changed revision
takes the full check. This is not a comprehensive corrupted-image validator.

The old 65,536-descriptor table is gone. Physical memory, checked counters and
arithmetic constrain capacity. Descriptor pages and owner/kind index metadata
remain at their high-water mark; freeing application resources reuses those slots
and allocator blocks. Practical qualification is smaller than the addressable
limit and is reported explicitly.

Buddy arenas and automatic allocation groups serve independently implemented
collection layouts. Maps keep key indexes separate from value slabs: misses,
membership and key-only traversal request no value payload; hits request the
selected encoded value. Branch routing uses encoded comparisons without building
owned branch vectors. Structural mutations keep fixed-width branches encoded
and move their separator/link ranges; variable-width branches retain vectors.
Compiled fixed, reference-free values reuse slab slots;
other profiles, capacity growth and cross-slab rebalancing can still repack.
Small maps delay group allocation. Allocation headers occupy 64 bytes, and live
bitmaps for 32 arenas share one 16-KiB authority band. Its first buddy tree and
data arena precede the other 248 KiB of buddy metadata; other data arenas grow on demand.
A 512-byte bootstrap keeps initial descriptor/root allocations nearby. Compiled geometry and two
admitted arena counts replace per-arena magic checks and location caches.
Live-start authority validates block identities without walking buddy ancestors.
An exact current root from an admitted descriptor can reuse the maintained root
proof instead of its bitmap lookup; header identity, flags and extent stay checked.
Nonroots, proposed roots and free/reclaim retain bitmap checks. Scope-local descriptor and
block caches keep their first entry inline, and checked byte callbacks borrow
retained payloads or reuse scratch for copied backings. Copying scratch retains
its initialized high-water length but reads and exposes only the requested range;
nested loans remain independent. Explicit payload batches
publish their changed metadata and revision together; a complex collection
mutation can still require several such batches. Compiled object access admits
fixed Cell/module records once per valid scope. Cold stable reads in either scope may
combine the allocation header and a bounded prefix ending at the field, exposing
only that field after validation. Retained, warm and far-field access stays
narrow; payload writes keep their existing path. Allocation release publishes only revised head/root
fields and keeps cached facts coherent. Adjacent count/byte counters share one
read/write while preserving both checked arithmetic operations.
The cache holds offsets and authority, never native pointers or payload snapshots.
Immutable resource entries retain only resource metadata, placement, inbound
count and reference depth after full descriptor validation. Cache keys include
the complete resource identity, and immutable scope lifetime fixes Store/owner
state. Misses retain full admission; mutable scopes keep complete descriptors.
This changes transient bookkeeping, not persistent read ranges or cache policy.
Immutable allocation entries keep only admitted length and control flags under
the complete resource/block identity; misses still validate the complete header.
Map cursors use read-only leaf metadata and owned payload windows of at most
4 KiB. Query scopes reuse admission under a sealed immutability proof; raw/update
cursors check revisions before each use. Exact lookup and bounded ranges retain
selected-value reads, and key-only traversal requests no payload. The new public iteration API is described in the collection guide; these
admission and payload rules remain internal access-path guarantees.
Map, sequence and RTree internals use private links after public admission; Map checks
its root, then uses tagged compiled node extents and leaf-owned payload ranges.
RTree checks its root and uses exact 400-byte private descendants. Every decoded
cursor frame must independently establish admission before using that proof.
They share Store's private decoding/publication interface. Public handles keep
their full identity, generation and ownership checks; allocation/free remain checked.
Shared resource-private pools pack sequence structure and selected Hash/Radix/Bloom
nodes, pages and small external entries into bitmap
slots within 4-KiB backings. One empty slab per used size class remains for reuse;
extra empty slabs return to the buddy allocator. This introduces first-use
reservation costs and does not change other collections' allocation policy. The
physical ABI remains explicit bytes, not persistence of native Rust structs.
The unsafe author API supports explicit bounded private-slot release batches.
Every slot's admission, bitmap and slab/list transitions remain current; aggregate
counters and revision publish before return. Hash clear flushes a bounded address
buffer after releasing references, without an end-of-scope queue or journal.

## Compile-time contracts and graph lifetimes

All application modules, schemas, collection code and converters are compiled
into the canister. There is no hot plugin loader or runtime schema discovery.
Derives/const evaluation establish field identities, collision checks, canonical
order, encoded bounds, collection profiles, boundary revisions and plan identity.
`Codec::VALIDATE` and actual-build compile-fail fixtures verify static contracts.
A release may compile exactly V1 → V2; saved root version/phase checks confirm
that expected deployment or resumed job. Current module/collection accesses still
compare saved kind/schema/version headers with compiled constants. Actual input
length, stale handles and allocation bounds retain their local runtime checks.

`MemoryContract` generates typed field getters and `set_<field>` methods for
scoped service views. `self.memory.entries()?` projects that collection; scalar
fields return owned values. Fixed fields have build-computed offsets, including
fields in a mixed record's fixed prefix. Getters expose only the requested
field: retained reads lend it, while cold fixed-object reads in either scope on stable
memory may first copy a bounded header/field prefix into private scratch. Warm
reads and mixed-record projections remain narrow. A fixed setter writes the
field slot and resource revision;
reference-bearing replacement accounts for that field's changed reference
multiplicities, preserving occurrences held by other fields.
Small bounded strings/bytes with bounds at most 256 reserve their capacity in the
object. ABI version 2 places a mixed record's fixed fields and variable offset/
length descriptors in a prefix, with packed canonical tails in the same
allocation. Variable-field getters/setters still decode/repack the complete
object; they do not receive independently allocated storage. Full-record `get`/`edit`
remain available; custom collections participate through `MemoryField`.

`Codec::CONTRACT` is a 32-byte, domain-separated SHA-256 identity of the canonical
value encoding. `OBJECT_CONTRACT` separately incorporates explicit object width,
alignment, offsets and recursive representation contracts. Both are computed
during compilation from finite descriptor graphs with structural backreferences
for recursive types; `ModuleRef` also includes the child revision. The 104-byte
root catalog stores `OBJECT_CONTRACT` beside compact `SCHEMA` and explicit
revision. Binding compares saved bytes with compiled constants, without runtime
schema hashing or graph traversal. A changed object ABI is rejected even when
canonical bytes happen to be unchanged. These digests do not prove custom codecs
truthful or mathematically collision-free. Custom composites must identify the
child representations they store. Canonical framing and migration aliases retain
compact `u64 SCHEMA`; Cell's value schema also incorporates its object identity.

`Codec::REFERENCE_DEPTH` uses a separate graph to prove finite static depth where
possible; recursive ownership paths return `None`.
Ranked resources may point only to known strictly lower-depth resources; actual
handle publication checks that local descriptor relation without traversing the
graph. Unknown-to-known links are also safe without traversal. Recursive and opaque/custom
unknown-to-unknown links use the exact reverse-ancestry fallback when needed,
with limits of 1,024 distinct visited resources, including the source, and 4,096
edges. Exhaustion rejects publication;
it is not an unlimited arbitrary-graph rewiring API.

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at commit, makes
it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Commit examines only touched candidates.
`Module::update` performs up to eight reclamation work units before the user
operation; installation drains its root's retirement queue before returning.
Physical cleanup follows counted edges in bounded steps, without decoding
application values or tracing the Rust heap. Idle canisters may retain queued
physical garbage until another update or optional reclaim operation; it is not
an additional application root. Raw unrooted owners retain explicit lifetime
APIs. Actor mode rejects other owners and independent named roots.

`NodeStore<T>` supplies typed recursive logical data with nonretaining `NodeId<T>`
links. Logical cycles are allowed inside its explicitly owned node set. NodeIds
are store-qualified; committed removed identities are not reused. A trapped
execution restores counters with the image, so its unpublished IDs must not
escape the host boundary. NodeIds do not keep nodes alive.
Explicit node removal, store retirement or disposal through the containing module
determines their lifetime. Recursive owned schemas instead use normal counted
attachments; cyclic resource retention remains unsupported in either model.

## Collections and values

Map/Set bounded clear can borrow a right leaf's surplus in one repair, bounded
by the remaining removal budget plus the deficit entry. Moved entries preserve
reference counts; only removed entries release their saved occurrences.
Fixed, reference-free point edits retain the selected payload/key ranges instead
of materializing unrelated leaf entries. Callbacks finish before mutation;
`edit` preserves the stored key and replace/upsert keep supplied-key semantics.
NodeStore delegates only for the selected compiled profile.

Implemented collections include Map/Set, HashMap/HashSet, RadixMap, BloomFilter,
Cell, Blob/BlobBuilder, indexed Deque/Queue and HistoryRing, AppendLog, NodeStore
and RTree. Hash tables grow locally through a hash trie; full-hash collisions
remain equality-checked chains and can take linear work. Sixteen-way branches
and 32-group leaves use 776-byte nodes. A singleton pair is inline when fixed
object widths total at most sixteen bytes and both reference depths are known
zero; derived records qualify automatically. A bitmap supports zero-width and
all-zero pairs. Full-hash collisions retain the selected object encoding in
external chains; other profiles use canonical external entries and reference
ledgers. Hash format 3 includes geometry and eligible object contracts.
Hash clear directly
drains a bounded cursor-order prefix, without key/value decoding or repeated
keyed deletion; entry budgets remain unchanged, and inline pairs require no
separate entry free. External reference accounting remains. RadixMap orders bounded
byte keys. Compiled fixed object encodings through 16 bytes with zero
reference depth occupy the existing node value area; a presence byte separates
absent, unit and all-zero values. Other encodings through 1,024 bytes, including
the eight-byte external value header and reference ledger, use private pools;
larger values retain ordinary checked identities. Radix format 4 includes the
inline profile, object width/schema and recursive contract; derived records can
qualify without a fixed canonical wire encoding. Value-only cursor projection omits returned
key clones, preserving the working key, order and revision checks. Hash point
reads borrow routing bytes; inline pairs need no entry read, while external
small fixed key/value prefixes can be fused. Values decode only after key
equality; contains can fetch inline bytes without decoding the value. Fitting
inline mutations publish encoded pair/group/header ranges and metadata together;
full leaves, collisions and external entries retain structural paths. Radix
mutation routes through borrowed bytes, materializing nodes only for structural
repair; terminal replacement and removal from branching nodes write the narrow
presence/value area. RTree removal reuses caller-owned child buffers, while
insertion/splits retain owned results. Bloom membership is
approximate, has no exact item count or individual deletion, and logical clear
retains backing capacity. Its keys cannot be recovered from stored bits.

`StableHash` pins the hash projection in the collection contract. Equal keys must
hash equally; changing projection requires rebuilding from authoritative keys.
Custom projections are trusted code, not validated by an expensive equality scan.
See [hash, prefix and membership APIs](hash-and-prefix.md) for module composition,
method semantics and upgrade choices.

Sequences use a lazy
radix-32 chunk index; cursors seek once and follow links. AppendLog supplies
absolute positions, bounded pages and prefix pruning with allocator reuse.
The common sequence engine now uses eight-byte private links, a 56-byte header,
256-byte radix nodes and 16-byte chunk links. Fixed object values up to 64 bytes
need no per-slot length; a 32-entry `u64` chunk payload is 272 bytes. Variable and
larger external values remain supported through canonical encodings. Public
resource/cursor checks and reference accounting remain. Chunks and radix nodes
use private pools; headers and external values remain checked buddy allocations.
The compiled sequence policy shares a chunk's pool class with logical 256-byte
radix nodes when that chunk is 256 through 512 bytes; other profiles keep compact
256-byte index slots. It applies to Deque, HistoryRing and AppendLog.
The tail position is derived from the first slot and resource length; a
nonstructural tail push/pop publishes metadata without rewriting that header.
Front movement, structural changes and full-ring overwrite still publish it.
Ordinary cursor steps lazily fill a live chunk-suffix byte window, reuse its
initialized storage and decode only the requested value. At most 32 slots and
2,304 logical bytes are prefetched; external payloads remain demand-read. Short
iteration can therefore copy unread neighbors. Revision admission precedes
cached-byte use; pages retain their exact selected ranges and invalidate the
window when advancing. These bounds do not establish physical heap peaks.
Prefix removal batches header
work and publication while preserving external allocation and reference cleanup.
RTree deletion condenses underfilled paths and charges search/reinsertion/root
collapse against a node-load budget. It is still a quadratic-split R-tree, not
an R*-tree or a guarantee of logarithmic queries for arbitrary spatial data.
Its decoded node is a 448-byte bounded array filled in the caller. Search and
root collapse reuse one buffer; removal reuses a caller-owned child buffer across
candidate subtrees. Insertion and splitting still carry owned node results.
Persisted nodes remain 400 bytes with at most eight entries, and cursor encoding,
admission and budgets remain unchanged. Temporary stack costs require separate
measurement from committed-memory snapshots.

BoundedVec, finite BoundedNat/BoundedInt and an optional codec for the Candid
Principal type supplement existing scalars, bounded strings/bytes and typed
handles. Large values require handles/chunks. There is no blanket persistent
String/Vec/native-pointer codec or unbounded Motoko Nat implementation. AppendLog
is not the complete Rechain byte-addressed block/archive/certification stack.

## Modules and upgrades

One actor root contains inline child records, ModuleRefs and collection handles.
The `#[cdk_rsx::root]` marker generates the one root attachment. Type/file/field names do not locate data;
children need no catalog registration or memory slot. Frozen `memory/vN.rs`
contracts pin exact child versions, and `memory/mod.rs` selects the compiled
current version. Structural codecs and explicit memory revisions remain separate.

`UpgradePlan` composes child conversions and supplies atomic `apply` or persistent
`begin/open/step`. Typed helpers rebuild maps, dynamically upgrade ModuleRefs and
Cells inside map values, add tracked new resources and rebuild NodeStores while
preserving namespaces. A durable source-to-target mapping preserves aliases
across entries/reopen. The first conversion defines a shared replacement;
subsequent aliases must request compatible contracts and semantics.
The private alias index is reclaimed with the upgrade engine, but contributes to
temporary conversion capacity. Its new representation is separate from the moved
collection algorithms; ordinary operation benchmarks do not qualify upgrade
peak-memory or instruction parity.

Persistent collection frames resume only active ancestor entries. Completed entry
contexts are freed and not replayed. There is no global 128-declaration cap.
Root and individual entry converters/constructors must still be deterministic,
bounded and fit one invocation; work budgets charge entries, not arbitrary Rust
instructions. Each adapter's frame is sized from `56 + 2 * Cursor::MAX_SIZE`,
with compile-time overflow/allocation-limit checks and no stored capacity field.
Both cursor windows use that bound. Map, HashMap and RadixMap use logical keys;
hash collision-heavy resumption can make complete conversion quadratic. Saved
progress/target bytes are checked during replay, independently of compiled schema
contracts. Custom Queue/History/RTree traversal and changed-key conversion need an authored
`CollectionConversion` adapter or the low-level Migration API. The collection
author owns semantic validation.

`create/create_in` supply a birth-only write capability, save its returned value
once and reject unreachable births. `cx.read()` is read-only; typed constructors
cannot mutate source resources or resources born in earlier invocations. Abort
cleans target births while preserving source authority. Cleanup requests disposal
of obsolete roots/resources, preserves adopted pins and does not wait for shared
aliases to disappear. Explicit discard handles detached sources. Newly created
owner/kind metadata can raise an immutable high-water mark on the first attempted
conversion, even after all application births are reclaimed.

The whole source root is frozen for ordinary writes until activation; sibling
modules are not independently writable during this composed conversion. The advanced staged API allows new-root
operations during cleanup; actor installation finishes cleanup before returning. Raw same-owner maintenance capabilities remain
trusted and can bypass startup service graph gates if misused. There is no inferred semantic
migration, arbitrary persistent Rust continuation or automatic live relocation.

## Actual canisters and platform boundary

Quickstart, shop, workflow and world are self-contained Wire canister crates.
Shop places inventory retained, settings stable and new V2 pricing stable;
workflow has a stable child. Quickstart/world use retained defaults. Controller
checks and finite admission bounds belong to these example apps.

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

The driver loops the bounded migration engine inside one synchronous
installation: at most 128 copy items and 64 KiB of logical encoding work per internal
step, followed by physical reclamation in sixteen-unit write scopes. The first
item may exceed that logical byte allowance so a valid compiled independent
collection can progress; this consumes the allowance and raises neither IC nor
transient-memory limits. Explicit staged budgets remain strict. Each scope
releases its transient caches before the next begins. The generated
hook returns only after conversion, activation, job cleanup and reclamation
complete. Any error traps installation; the IC rolls back earlier successful
internal write scopes together with executable replacement. Native callers that
merely return `Err` do not have this enclosing rollback guarantee.

IC deterministic time slicing can suspend this synchronous work across rounds.
Other replicated calls wait until installation succeeds or fails; nonreplicated
queries may observe the previous committed snapshot. No partial conversion is
published. Internal write scopes do not replenish the finite whole-install
instruction budget. Source-plus-target storage, per-item work and the 1-GiB
runtime allocator remain limits. Exceeding installation limits fails the upgrade.
There is no automatic public staged fallback. Store has no undo journal; root
conversion remains synchronous and independent of the async executor.

The controlled wasm64 profile has a 6-GiB total address limit, reserving the
first 2 MiB for statics/stack and the next 1 GiB for runtime allocation. Retained access lends bounded
Rust windows. Stable offsets remain 64-bit. Saved ABI/profile checks reject
incompatible images before runtime reset. The 1 GiB runtime address span includes codec allocation and a protected fixed
bootstrap; startup clears only the 2-MiB static range. The runtime allocator uses
segregated size bins and a two-level bitmap, boundary-tag coalescing and in-place
reallocation where space permits. The free end extent stays outside bins so
common allocation/free can move its frontier directly. Allocations survive message boundaries until
released. Stable backing capacity is cached under the host's exclusive lease and
updated after successful growth, avoiding a size query on each read or write.
Sustained fragmentation and large concurrent workloads still need further
qualification. The pinned compiler/linker/startup transform is one specific
supported profile, not arbitrary Rust binary compatibility.

Both arena images are required. Stable payloads depend on retained metadata,
so the whole hybrid graph requires keep-memory upgrades. Namespace pairing does
not prove that independently restored images came from the same commit; paired
snapshots must be restored together. Addressability and sparse high-address probes
do not prove fully populated multi-GiB capacity.

cdk-rsx supplies the shared Wasm async runtime and enforces a drained callback/task
boundary in the generated pre-upgrade hook. Future allocations survive ordinary
message boundaries; they are not upgrade-persistent. Root runtime restoration
re-registers transient timers after installation. Synchronous Store closures and
call-boundary lease checks keep mutable Store access out of IC suspension.
The SDK bounds public Wire bytes/traversal/allocation before copying or emitting
payloads; application result bounds still control the work of constructing values. Persistent mutation failures trap; the IC owns execution rollback.
Store does not undo ordinary domain errors. There is no native process-crash durability or
returned-error transaction spanning independently formatted stores.

## Performance interpretation

Current scaling workloads vary resource count, retirement backlog, typed/raw
attachment, interleaved placement, dynamic child upgrades and disposal. Counted
bytes reveal algorithmic work. IC samples measure their stated entrypoint bodies,
not complete replicated-message cycle cost or post-return work. Historical native
matrices retain their source/artifact provenance and do not measure the current
format. No universal speedup over Motoko or another Rust memory library is claimed.

Format 9 adds compact allocation authority, compiled Map slot/routing paths and
private node access after public admission.
Private structural pools, ABI-2 fixed-prefix/variable-tail objects and field-local
reference accounting remain. Bounded owned read windows and
sealed immutable-scope admission remain beneath the expanded scoped application
API. The [qualified current source](../../research/2026-10-17-round8.md) and
[verification](verification.md) identify fresh native/build, independent-author
and actual PocketIC qualification. Mixed objects, reference replacement, pool
reuse, cached SDK growth, whole-execution rollback and upgrades passed on newly
built artifacts. A committed Hash32 collision/split, full-and-tail slot batches,
packed Map mutation and dense Radix parent changes passed late rollback/retry and
KEEP probes. Ordinary derived values passed typed Hash/Radix conversions.
The [matched matrix](../../bench-2026-10-17-141508-comparison.md) records 524
improvements, 2,324 ties and 92 losses in both instruction intervals. The largest
relative loss is retained 100-entry Radix population; all residuals remain
reported. Available committed-memory metrics tie. These snapshots do not measure
sequence-window, RTree working-node or Radix removal-path peaks. The historical
Hash partition probe inserts into a nonfull leaf and is not current split
performance. Rejected hint, Map object-value and admission experiments remain
separate from the selected collection changes.
Historical [format-8 API](../../research/artifacts/2026-10-16-collection-api-expansion/qualification/qualification.md)
and [format-7](../../research/artifacts/2026-10-16-typed-rooted-production/qualification.md)
records retain their own source/artifact provenance. Matched performance results are reported separately;
earlier format results do not establish this revision's performance. Remaining
opportunities include independent variable-field access, workload-driven pool
placement, further metadata reductions, locality policy and identity-preserving
relocation. Full production capacity,
exhaustive async cancellation/recovery, long-run fragmentation and actual
Takt/Reactor/Rechain ports remain separate work.
