# Collections, allocation and actual workloads

This note preserves the source observations and design implications recorded on
15 October 2026, before the implementation benchmarks. Revisions are listed in
[the research index](README.md). The collection candidates and experiment list
below record that stage of the design; current implementations, APIs and measured
limits are in the [collection guide](../../archive/docs/ver1/docs/collections.md),
[whitepaper](../../archive/docs/ver1/design/kernel.md) and [verification record](../../archive/docs/ver1/docs/verification.md).

The implemented Store owns shared allocation, resource identity, ownership and
generic upgrades. Standard structures live in the separate
`cdk-rsx-collections` crate; independent collections use the same public Store
interface. The actual IC host combines retained wasm64 and stable64 arenas in
one Store. Native `VecMemory` diagnostics are not the retained IC backend. See
[the implementation overview](../../../ver1/README.md) and
[backend contract](../../../ver1/docs/backends.md).

## The application graph is the workload

[Takt's memory contract](../../../../takt/src/memory/v1.mo) owns execution, visit/task,
history, revision, scheduler, event and coordination state. Nested maps are
ordinary working state: an execution contains nodes and queues, nodes retain
payload/result data, and the engine changes small status/attempt fields. The
important performance requirement is that a small update not traverse or encode
an execution's immutable payloads. Independently addressed control records and
immutable byte references can satisfy this even if the storage implementation
changes substantially. See [Engine](../../../../takt/src/Engine.mo) and
[storage policy](../../../../takt/storage.md).

[Reactor's contract](../../../../reactor/src/memory/v1.mo) contains peer/lane state,
retry cursors, exact frames, inboxes, subscriptions and publication work.
[Events.publish](../../../../reactor/src/Events.mo) captures publication state without
walking every recipient immediately. A Rust port must preserve bounded capture,
then fan out over scheduler turns. Holding a blob reference in one publication
scope is insufficient if deliveries outlive that scope: delivery retention tokens
or an equivalent explicit ownership model must keep those bytes alive. The default
cross-owner boundary copies exact bytes once into Reactor ownership; arbitrary
cross-owner mutable object references are not needed for the initial port.

[Transport](../../../../reactor/src/Transport.mo) reconstructs scheduling work from
durable state. A Rust implementation can improve startup by maintaining counts
and ready/due indexes with mutations, or rebuild them incrementally while gating
readiness. Requiring a complete backlog scan in post-upgrade would undermine
bounded recovery. Scheduler registrations are transient; physical remote handlers
must drain at the proper lifecycle boundary. Logical request identity survives
independently of those runtime handlers.

[Rechain V2](../../../../rechain/src/memory/rechain/v2.mo) already demonstrates shared
storage with independently addressed chains: one page pool, per-chain arenas and
logs. [Arena](../../../../rechain/src/storage/Arena.mo) and
[RegionLog](../../../../rechain/src/storage/RegionLog.mo) provide useful allocation and
prefix-deletion models. Their loops are source behavior, not proof of bounded
kernel maintenance. A port needs resumable page-release work and must handle a
retained tail sharing an allocation with a deleted prefix.

The [idempotency reducer](../../../../rechain/src/reducers/idempotency/lib.mo) needs
bounded expiry even when many entries share a timestamp. A cursor inside a large
expiry bucket is necessary; treating one bucket as one constant-cost item is
incorrect. Financial replay expiry and Reactor's indefinite delivery retry are
different policies. Storage changes cannot replace an uncertain effect identity.

The [mosup shell](../../../../takt/.mops/mosup@0.1.1/src/lib.mo) is small because Motoko
already persists its graph. Rust needs named durable roots, checked interpretation
and graph storage underneath a similarly small module-facing API.

## What stable structures actually constrain

A custom [Storable](../../../../../stable-structures/src/storable.rs) can serialize
nested records and vectors. Thus “Rust cannot nest data” is inaccurate. The
limitation is the access model: a serialized nested value is replaced as a value,
with decode/copy work and no automatic shared mutable identity.

The inspected [BTreeMap](../../../../../stable-structures/src/btreemap.rs) owns an
[allocator](../../../../../stable-structures/src/btreemap/allocator.rs) that assumes
exclusive use of its backing memory. Its public API cannot simply accept our
shared allocator without adaptation. Its
[V2 node representation](../../../../../stable-structures/src/btreemap/node/v2.rs)
loads and saves entries within a node, including variable-length data. Returning
old values and scanning values can incur decoding even when the caller only needs
membership or deletion. The local tree also has a
[node cache](../../../../../stable-structures/src/btreemap/node_cache.rs), so comparisons
must not treat it as an uncached baseline.

The [MemoryManager](../../../../../stable-structures/src/memory_manager.rs) offers a
limited namespace of virtual memories; this is a namespace of physical backing
allocations, not a limit of 255 logical maps. Its bucket assignments do not flow
back between independent virtual memories after their clients delete data. One
or a few permanent virtual memories with a shared allocator can host hundreds or
millions of logical collection roots without one slot per map. Capacity and
metadata costs, rather than the slot namespace, become the practical limits.

The evaluated [ic-memory contract](https://github.com/dragginzgame/ic-memory/blob/2c4a6871a805214628b35a634fba65e968e7e1ee/crates/ic-memory/README.md)
and [ledger](https://github.com/dragginzgame/ic-memory/blob/2c4a6871a805214628b35a634fba65e968e7e1ee/docs/current-ledger.md)
can inform a qualified backing-allocation adapter. They do not provide application
schema migration, owner authority or the complete nested-collection model. Pin
and validate the actual ledger format; the older local checkout is not the API
baseline, and an upstream format change cannot be silently applied to live data.

## Original collection candidates

Use empty/compact representations for tiny maps and independent ordered tree
roots for larger maps, all over one reusable allocator. A B+ layout is a candidate
because bounded leaf/internal nodes and out-of-line payloads can separate
structural mutation from application-byte copying. A B-tree with payload handles
or a shared composite-key table may win on actual traces. This original study
measured no performance ranking; later measurements are linked from the current
verification record and apply to their frozen sources and workloads.

A page/slab allocator should pack small maps, reuse freed pages across collections,
and avoid one cache per map. A resource descriptor identifies owner, kind, schema,
scope and representation. Separate a reusable descriptor slot from its never-reused
resource serial: otherwise a monotonic resource-ID-indexed array leaks metadata
under create/delete churn. Slot lookup needs a concrete bounded directory, not an
unspecified global map search hidden in every operation.

For resource cleanup maintain scope-to-resource and resource-to-allocation
membership. Persist reference-edge metadata at write time so reclamation does
not require linking every historical application decoder. Metadata has a real
write and locality cost; include it in measurements. First release edges for an
exclusive retired subtree while referenced descriptors remain valid, then release
allocations/descriptors. A stale cache entry must not survive physical reuse:
cache identity includes allocation incarnation and decoding interpretation.

An execution scope naturally groups nodes that die together. A long-lived map
of independently dying objects needs more than whole-scope retirement. Current
rooted resources use counted persisted handles: removing the last persistent
reference makes a resource eligible for bounded retirement, while moving a
handle within one write scope preserves it. Transient handle copies do not pin
it. There is no tracing GC, and persistent resource cycles are rejected. Tests
must exercise churn inside one permanently live module, not just whole-module
deletion; see the [current lifetime model](../../archive/docs/ver1/design/kernel.md#9-codecs-aliasing-and-lifetimes).

## API cost is part of the data structure

Provide membership/key-only lookup, metadata counts, key/range cursors, deletion
that discards the old value, replacement that discards the old value, and separate
operations that return the old value. Expose bounded edits or generated field
projections for small control records. Immutable blobs are chunk-addressable;
count/contains/phase updates do not implicitly decode them.

Prepared search tokens can reuse a validated path within synchronous dispatch.
Structural invalidation may require re-seeking. A semantic-state change requires
revalidation before mutation; repairing a tree path cannot repair a stale business
decision. Reentrant owner mutation and duplicate-owner dispatch must be controlled.

Queues, rings, append-only peer lists, deadlines, dense descriptors and logs
need suitable structures, rather than forcing each through the same ordered map.
A shared allocator is compatible with specialized algorithms.

## Original experiment agenda

Compare mo:fast, raw stable structures, a kernel over shared tables, independent
stable trees, generated retained trees and hybrid storage. Keep the logical
semantics and workload trace identical; also compare equally optimized payload
layouts and equal cache budgets. Include:

- Tiny maps, one large map, and many independently accessed maps.
- Constant local map size while unrelated state grows.
- Hot control updates beside large immutable payloads.
- Publication capture followed by complete fanout and reclamation.
- Expiry buckets with huge equal deadlines and bounded partial progress.
- Long mixed-size churn, descriptor reuse and cold reopening after upgrades.
- Cold/warm updates and independent queries under pinned IC configurations.
- Complete GC/reclamation work, fragmentation, code size and maximum turn cost.

The [current kernel](../../archive/docs/ver1/design/kernel.md) separates implemented mechanisms, measured
evidence and remaining proposals. The agenda above does not assert that every
comparison has been run or that all of its original alternatives are supported.
