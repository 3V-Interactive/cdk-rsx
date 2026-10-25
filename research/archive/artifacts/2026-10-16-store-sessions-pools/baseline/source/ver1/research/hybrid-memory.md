# Hybrid memory: one namespace, two physical arenas

Recorded against the current prototype on 15 October 2026. The implementation is
in [memory.rs](../crates/cdk-rsx-store/src/memory.rs),
[storage.rs](../crates/cdk-rsx-store/src/storage.rs),
[ModuleRef](../crates/cdk-rsx-store/src/module/reference.rs) and the
[IC host](../crates/cdk-rsx/src/lib.rs). Executed qualification belongs
in [verification](../docs/verification.md); architectural claims below are tied
to those source contracts, not inferred from earlier benchmark snapshots.

## Why combine the backings

The earlier two-kernel design gave each module graph one physical backing. That
prevented a retained root from retaining a stable child directly, and a returned
error in one kernel did not undo a completed transaction in the other. Application
IDs could connect those graphs, but that lost the desired memory composition.

The implemented replacement is one `Store<HybridMemory<R, S>>`. The normal IC
alias is `CanisterMemory = HybridMemory<RetainedMemory, StableMemory>`; native
qualification pairs two independently observable `VecMemory` backings. There is
one resource namespace, descriptor directory, transaction marker, root-attachment
namespace and retention graph. Physical placement is an attribute of a resource,
not an alternate meaning of its handle.

## Placement and module boundaries

A resource descriptor persists `Storage::Retained` or `Storage::Stable`.
Allocations for an existing resource always use that choice. A transaction's
allocation scope only determines placement when creating a new resource.
`ModuleRef::new_in` establishes the scope for a child's constructor and stores
its bounded memory record as a typed version-checked cell. Its `update` restores
the saved scope for new descendants. Nested overrides restore the caller's
scope on return. `new` inherits; `Module::create_in` handles the outer root.

An inline record cannot move independently from its enclosing allocation. A
`ModuleRef` field supplies this boundary and fits into root fields, map values,
other child records or cells. No child name, numeric slot or catalog registration
is needed. The child shares the parent's owner and transaction; the wrapper is
not another independent root lifecycle. Handles may point across arenas in both
directions. Cross-owner and foreign-kernel references remain invalid.

A module's saved storage survives open and upgrades. Changing a constructor's
choice applies to new objects only. `upgrade_module` and `rebuild_map` preserve
their source resource's storage. They replace typed records/collections through
an explicit root conversion; they do not silently relocate live objects.

`ModuleRef<R>` incorporates the child's memory revision as well as its record
schema into its handle schema. That prevents opening the same bytes under a
wrong semantic child revision. Inline record schemas still exclude their
`MemoryContract::VERSION`. With either form, frozen parents pin exact child
versions and explicitly compose the transition.

## Format, routing and allocator state

The retained bootstrap is 16 KiB with magic `ICRMEM04` and format 4. It owns the
namespace, free-descriptor head, resource/allocation counters, command marker,
sparse owner/index anchors and allocator heads/counts for both arenas. Retirement
heads live in their indexed owner records. Descriptor pages remain retained;
opaque resource slots directly locate them without a descriptor index. A second 16-KiB anchor in stable memory records `ICRSTB01`,
format 4 and the same namespace. Format requires both backings fresh; open checks
the stored backing capabilities, both anchors and their identities. Earlier
prototype formats are rejected rather than migrated.

The high bit of an internal allocation address routes to stable memory; the
remaining 63 bits are the local byte offset. Resource handles retain their
namespace/slot/serial representation. Block handles add an allocation incarnation;
allocation checks verify the resource's placement and local buddy path. Raw
host pointers never define stored identity.

Each arena has independent 1-MiB allocation spaces with 12-KiB metadata prefixes.
Resource-owned group controls, allocation headers, payloads and retention-trie
nodes follow their resource's storage. Descriptor counters remain shared and
retained. Thus saying “all metadata is retained” would be inaccurate: the common
directory is retained, while local collection and allocation bookkeeping can be
stable. Root records and catalog allocations also obey their selected placement.

A resource's blocks currently stay in one arena. A retained index with stable
values uses separate resources—for example, `Map<Key, Blob>` with stable blobs.
Allocation roles still separate index and payload locality inside an arena, but
roles alone do not move blocks between physical memories.

## Failure and lifetime rules

The byte-range undo journal records tagged addresses from both backings. A
returned error, poisoned operation or native unwind reverses both stores and
shared metadata. Physical growth may remain, and consumed identity counters are
not reused. Failed undo poisons the whole kernel and prevents reopening through
the in-progress marker. This is not a native power-loss/fsync protocol.

Retention edges and cycle checks form one graph. Source-owned trie blocks route
to their selected backing; target inbound counts are shared descriptor fields.
Reclamation follows the saved resource placement and can release cross-arena
edges safely in bounded steps. Ordinary reference removal does not request
disposal. Explicit `dispose` records sticky cascade intent, preserving shared
children while pinned and checking newly unpinned disposal candidates at command
commit. A remove-and-reattach within one command does not prematurely retire a child. Typed resources use
compiled reference-depth proofs; opaque unranked links have a bounded reverse-
ancestry fallback. See [scalability findings](scalability-and-build-contracts.md).

Both physical images must be snapshotted/restored consistently. A matching
namespace proves membership, not a shared snapshot epoch: images taken at two
different times in the same graph retain the same ID. The current anchors do not
detect every such mixed-time restore. IC rollback and keep-memory upgrades
provide the execution boundary used by this profile.

## IC implications and performance interpretation

The hybrid graph always requires keep-memory upgrades. Stable payloads depend
on retained descriptors and can reference retained resources. This is not a
stable-only recovery scheme after discarding the retained image. Controlled
startup rebuilds transient Rust state and preserves the durable retained arena;
the stable adapter supplies ordinary stable64 byte reads/writes. The memory
manager introduces no new async executor or callback semantics.

The current host reopens once per entrypoint under one exclusive lease. Open
reads the 144-byte stable anchor prefix to validate format and namespace. Thus a
retained-only call has a fixed stable-read cost before doing application work.
After open, purely retained resource operations need no stable reads or writes.
A retained parent that intentionally follows a stable child naturally incurs the
stable path. Host caching across messages would need separate qualification.

Stable read byte counts are not IC page-fault counts. Wasm memory grows in 64-KiB
units; allocator regions, touched host pages and collection nodes are different
granularities. A stable read may copy a subrange, and the execution environment's
page mappings determine additional costs. The [IC research](../design/research/ic-execution.md)
records the inspected implementation boundary. Neither byte-routing correctness
nor an empty stable-operation count proves a universal speed advantage.

The new hybrid benchmark separates per-arena operation counts for retained and
stable map lookups/replacements. Untimed checks cover cross-arena references;
mixed-transaction failure behavior is exercised by core and IC tests. Its precise scope
and results belong in [benchmarks](../docs/benchmarks.md). The low-level IC
comparison places the scores map in retained or stable memory while keeping
shared kernel metadata retained on both paths. It is no longer a comparison of
two independently backed kernels. Historical native/locality snapshots remain
labeled with their measured source manifests.

The first hybrid write path repeated descriptor validation within one operation.
A focused review removed redundant reads by passing the already validated local
descriptor into subsequent checks, without caching it across mutations or dropping
ownership/placement checks. The final actual-IC rerun preserved all correctness
probes. Against the immediately preceding hybrid build, sampled retained insert
instructions decreased by 13.81%, hot replacement by 15.54% and varied replacement
by 15.17%; sampled reads were unchanged. This isolates that local optimization,
not the overall cost of hybrid storage relative to the earlier single-backing
kernel or another persistence library. Final counters and artifact hashes are in
[the IC measurement record](../tests/ic/measurements.json).
