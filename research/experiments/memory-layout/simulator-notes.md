# Compact allocation model

This Python model implements the combined placement experiment described in
[memorywhitepaper.md](whitepaper.md). It is not production Rust,
a complete Store model or an IC throughput benchmark. Three policies share one
allocator, metadata format and logical trace; only segment geometry differs.

| Policy | Geometry |
| --- | --- |
| `dense` | Dense 64 KiB size-class segments for all ordinary objects. |
| `segmented` | Shared 4 KiB segments for strides through 1 KiB, 16 KiB through 8 KiB, and 64 KiB above that. |
| `hybrid` | Dense tree-node segments; shared small segments for other objects. |

Segments of at least 64 KiB start on absolute 64 KiB boundaries; smaller
segments are sequentially eight-byte aligned. All padding is counted. Pools
share by `(arena, stride, segment capacity)`, not owner or collection. Thus a
`tree` request does not split pools when it produces the same geometry.
Large objects reserve sufficient multi-region extents. No explicit 64 KiB
backing container, cohort hash, mirrored backing summary or collection-private
region is retained. These three are experimental controls for the current
kernel, not compatibility implementations. Historical source and results are
identified in [the research index](README.md).

## Address spaces and charges

Every address is an absolute Wasm linear-memory byte offset. The default model
reserves distinct address extents for transient storage (16–256 MiB) and
retained storage (256 MiB–6 GiB). These are explicit experimental limits, not a
claim to reproduce the current production runtime's arena split. Allocating at
a high address requires the logical Wasm memory to reach that address: report
absolute highwater and address reservations separately from occupied bytes.
Untouched gaps do not enter the page-charge sets.

All arenas, controls, slot headers, payloads and codec buffers in a canister
share **one** execution-wide set of absolute accessed/dirtied regions. There is
no separate metadata or arena fee to add. For the checked Linux IC model:

`modeled heap page surcharge = 80,000 × (accessed64 + dirty64)`.

A write implies access. Repeated accesses within one physical entry reuse the
sets; a new call/callback gets fresh sets. Internal function calls and DTS
continuations do not reset tracking. Four-KiB read/access/dirty counts are
geometric diagnostics, not another charge. Category counts overlap. These are
logical-range transition estimates, not complete metered instructions, cycles,
latency or throughput. See [IC source/calibration](../page-profiling/README.md).

The model excludes queries, stable helpers, failed attempts/rollback, upgrades,
relocation and instruction-budget scheduling feedback. `phase` labels cannot
introduce these semantics. Exact self-copy can avoid a real dirty fault; the
logical copy model deliberately retains that known overestimate.

## Compact authoritative metadata

An object has a 16-byte slot header. Every payload plus header rounds to a
power-of-two stride, including large extents. Large objects can therefore have
substantial class slack; this is reported, not assumed away.
Freed slots reuse eight header bytes for a next link. This link is part of
already reusable capacity, not another allocation or permanently lost space.

A segment has a compact 32-byte descriptor. It holds allocation state and list
links; there is no second 64-byte control at the start of the payload segment.
Descriptors occupy lazily allocated 4 KiB metadata pages, 128 rows per page.
Directory nodes contain 512 eight-byte pointers. The directory depth is derived
from the bounded arena and descriptor range. Its pages, pointer traversal and
publication writes are real modeled storage and accesses. This replaces the
previous fixed descriptor/512-summary capacity limit.

Each arena has compact controls for finite, statically derivable size/geometry
classes. Allocation locates the eligible segment through its class head;
full segments leave availability lists. Freeing a slot restores availability.
Empty segments can be reused at their supported geometry; a live segment is
never reset or moved to satisfy another allocation. Head updates, neighbouring
links, descriptor access, header initialization and free-link reads/writes all
enter the same physical tracker. A host dictionary is not a free substitute for
canister metadata traversal.

Normal payload reads and writes use admitted direct addresses. They do not
traverse the allocator directory. No generic lookup is introduced for every
field access. This model excludes actual Store authority/reference bookkeeping;
its compact descriptor does not prove that every production invariant fits in
32 bytes.

The common metadata implementation lets the three policy comparisons isolate
geometry. They do not separately quantify compact metadata's benefit. The
historical same-placement experiment supplies earlier evidence for that idea;
its one-arena numbers are not a clean comparison with this model.

## Population and reuse

Setup is unmeasured but establishes complete live population. The ledger uses
`populate` to describe consecutive identical allocations compactly. Cold objects
remain fully occupied, with segment capacity, slot headers, directory pages,
partial tails and list heads accounted for. The host resolves canonical IDs to
the same addresses as ordinary setup allocation; a subsequent lookup does not
materialize new canister memory or perform free initialization.

The small oracle expands those runs to ordinary allocations. It checks physical
layout and metadata state as well as logical work, then exercises later access,
allocation, split and reuse. Large setup can skip per-object Python records
only after its compressed transitions match that materialized reference.
Touched or freed exceptions remain explicit. The ledger's actual B+tree search
and mutation paths are emitted independently of the placement kernel.

Unmeasured construction does not mean a multi-GiB canister could be populated
in one real message. The study begins with already populated memory. Measured
inserts, tree splits, directory growth and reuse still pay their explicit costs.
There is no claim about installation/migration instruction limits.

## Measurements and assurance

Report logical payload, occupied slots, size-class slack, active/free capacity,
metadata residency/reservation, segment reservation, alignment gaps and absolute
heap highwater separately. The 2/4 GiB ledger target is nominal occupied node
and value slot capacity; actual logical payload and policy reservation differ.
Freeing objects makes storage reusable but does not shrink Wasm memory.

The runner saves source hashes, configuration, seed, trace/work/final-state
digests and semantic counters. Matched policies must preserve all logical work
and execution boundaries. Allocator placement may change address digests;
materialized-versus-sparse replays within the same policy must agree physically.
The compact state/placement accumulator is an algebraic diagnostic, not a
cryptographic commitment to all payload bytes. Trace SHA-256 and independent
materialized address, metadata and tree-content checks provide separate
evidence. Ledger tests additionally validate business state and transformations.

Host assurance checks identity, range containment, live-slot consistency and
non-overlap. These are not additional runtime checks or charged accesses in the
proposed Store. Independent reviewers check physical accounting and IC semantics.
The new IC suite includes byte-range enumeration and 44 saved calibration rows:
42 agree, with two declared identical-copy exceptions.

Current commands and result tables are in [hybrid/README.md](hybrid/README.md).
The test suite exercises the current allocator and workload contracts. Old
policy-specific probes, fixed-capacity tests and frozen trace hashes have been
removed; historical raw evidence remains unchanged in its own directories.
