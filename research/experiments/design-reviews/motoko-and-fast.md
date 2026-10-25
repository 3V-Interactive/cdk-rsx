# Motoko and mo:fast: useful machinery and transfer limits

This preserves the source findings from 15 October 2026; see the
[revision baseline](README.md). Compiler/runtime and plugin sources are separate
repositories, inspected without modification. Current Rust behavior is defined
by the [whitepaper](../../archive/docs/ver1/design/kernel.md) and [verification record](../../archive/docs/ver1/docs/verification.md),
not by analogy with Motoko's runtime.

## Orthogonal persistence is a controlled runtime contract

Enhanced Motoko retains Wasm64 main memory. Persistent metadata anchors the actor
root, type descriptors, GC state and other runtime roots. Compatible upgrades
recover memory-compatible state without serializing the whole heap. Type
descriptors use relocatable information; compatibility is checked before old
objects are interpreted. Mutable aliases constrain compatibility more strongly
than ordinary Candid wire compatibility.
[Design](../../../../motoko_experiments/motoko_sha/design/OrthogonalPersistence.md),
[metadata](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence.rs),
[compatibility](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/persistence/compatibility.rs)

At the inspected revision, metadata starts at 4.5 MiB and the heap at 5 MiB;
a leading persistence.rs comment mentions 6 MB but disagrees with its constants.
These addresses describe Motoko, not an allocation proposal for our kernel.
The important pattern is a versioned anchor and controlled layout/startup.

The linker converts Rust RTS active data segments to passive segments and uses
controlled initialization. `repr(C)` alone cannot preserve Rust Vec/String
allocators, native references, function pointers or arbitrary application state.
[Linker](../../../../motoko_experiments/motoko_sha/src/linking/linkModule.ml),
[representation assertions](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/types.rs)

Graph-copy stabilization preserves sharing with forwarding and separates copying
from cleanup under bounded work. This informed the Rust Store's separate typed
conversion engine, with its own layouts, cursors and owner gates. Ordinary actor
conversion completes within the generated post-upgrade hook under IC installation
rollback; DTS slices are not application commits. Explicit resumable APIs remain
a separate path. See [root implementation](../../archive/background/root-as-actor-body.md)
and [IC installation execution](../../archive/background/ic-atomic-upgrade-execution.md).
[Graph-copy design](../../../../motoko_experiments/motoko_sha/design/GraphCopyStabilization.md),
[algorithm](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/stabilization/graph_copy.rs)

## mo:fast is frontend-informed generated Wasm

Map's native implementation is the plugins repository's
[generator](../../../../motoko_experiments/plugins/plugins/mutable-map/compiler/generator.ml),
not a standalone Rust map hidden in the RTS. It emits compiler-SDK accesses to
managed objects and arrays, with forwarding and barriers supplied by the SDK.

Its degree-16 B-tree has up to 31 entries and 32 children. `locate` uses binary
search. Scalar comparison is specialized when semantics are known; arbitrary
comparators use a callback. Keys and values are ordinary shared Motoko values,
so splits move references rather than serializing large payloads.
[Map contract](../../../../motoko_experiments/plugins/packages/fast/src/Map.mo),
[plugin contract](../../../../motoko_experiments/plugins/plugins/mutable-map/README.md)

Transferable ideas:

- Specialize lawful scalar/composite ordering; do not infer semantics from the
  Rust type name alone. Freeze order with the storage schema.
- Separate `contains`, discard-old `add/remove`, and return-old `swap/take`.
- Locate once for entry replacement; stream bounded ranges with an O(height)
  cursor rather than materializing arrays.
- Keep large or aliased values behind handles, while small scalar values can
  remain inline. Do not impose indirection on every balance or flag.
- Preserve compare-equal insertion semantics: mo:fast replaces key and value.
- Borrow a valid access context so repeated checks can be hoisted safely.

The 31-entry layout is not evidence for the best stable-memory node geometry.
The IC page/transfer model and the Rust key/value encoding change that problem.

## Specialized sequences and actual reclamation

[Queue](../../../../motoko_experiments/plugins/packages/fast/src/Queue.mo) uses lazy
32-element chunks, releases empty chunks and keeps bounded spare capacity.
[HistoryRing](../../../../motoko_experiments/plugins/packages/fast/src/HistoryRing.mo)
uses chunked storage and absolute monotonically increasing sequences; clearing
or pruning does not reset sequence identity.
[IndexedPriorityQueue](../../../../motoko_experiments/plugins/packages/fast/src/IndexedPriorityQueue.mo)
shows useful cancellation/rescheduling handles, but its ordinary managed-array
growth behavior should not be copied blindly into a stable-byte implementation.

Motoko Map.clear drops a root cheaply; garbage collection later reclaims
unreachable nodes. The current Rust Store uses counted persistent ownership and
bounded physical cleanup instead of a tracing collector. Persistent resource
cycles are rejected; Motoko's ability to collect cyclic graphs does not transfer
to this model. Removing one aliased handle does not retire its target while
another persistent pin remains. Compare complete cleanup costs, not just root
detachment.

## IC-specific compiler/runtime tuning

Motoko skips RTS write/allocation barrier calls while the collector is paused.
Synchronous plugin traversal can resolve forwarding once because there is no
GC safepoint moving those objects during that traversal. Rust's analogue is a
validated scoped view whose descriptor/cache assumptions cannot be invalidated
while it is used, rather than repeatedly resolving global metadata.
[Compiler barrier and traversal paths](../../../../motoko_experiments/motoko_sha/src/codegen/compile.ml)

Persistent collector phase is authoritative; `__running_gc` is a transient fast
flag. Initialization resynchronizes it after Wasm globals reset. Kernel caches
of root readiness, allocation summaries and schema generations need the same
restore-or-invalidate discipline.
[GC initialization](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental.rs)

Motoko's Region API is separate from ordinary retained-heap map access. It maps
logical region blocks and coalesces stable64 transfers within a block. This
suggests bounded contiguous structural reads and locality-aware allocation,
without assuming that every Motoko map lookup already uses stable_read.
[Region transfers](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/region.rs),
[stable bridge](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/stable_mem.rs)

Its common bump-allocation path grows toward actual object end, with partition
switching and huge allocations handled separately. Its reserve and low-allocation
recovery paths keep collection possible under pressure. Our allocator should
likewise reserve durable cleanup metadata and bounded temporary workspace;
copying Motoko's numerical partition/reserve thresholds would be unjustified.
[Partitioned heap](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental/partitioned_heap.rs),
[memory reserve](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/memory/ic/enhanced_memory.rs)

Normal GC uses deterministic work estimates; graph-copy monitoring periodically
samples actual instructions plus memory work. Counter sampling itself costs
instructions. A budget check must leave room for a bounded next step and its
commit, and cannot interrupt an arbitrarily large application codec.
[GC work](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/gc/incremental/time.rs),
[graph-copy monitor](../../../../motoko_experiments/motoko_sha/rts/motoko-rts/src/stabilization/graph_copy/limit.rs)

## Benchmark boundary

Some mo:fast microbenchmarks exclude setup, reply encoding and end-of-message
GC from the timed loop. They help diagnose operations but cannot by themselves
establish whole-application superiority. Compare isolated kernels and sustained
whole-message workloads, including GC or explicit cleanup, growth and page work.
Cumulative allocation, current live bytes, heap/stable high-water marks and peak
operation workspace are different measurements.
[Priority queue benchmark boundary](../../../../motoko_experiments/plugins/benchmarks/indexed-priority-queue/README.md),
[history-ring measurement caveats](../../../../motoko_experiments/plugins/benchmarks/history-ring/README.md)
