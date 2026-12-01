# Current support and limits

This is an unreleased canister SDK with wasm64 as the default and an explicit
wasm32 build target. Native targets support tests and tools. See the
[memory profiles](runtime-memory.md#target-memory-profiles) for address limits,
retained-image separation and diagnostic restrictions. Verify lifecycle and
performance against each exact installed target artifact.
Use [conventions](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md), the [architecture](../cdk-rsx/crates/cdk-rsx-store/docs/architecture.md) and the canonical
[builder](building.md) for current application work.

The production deployment terms for the memory and orchestration packages are
in the [repository license map](../LICENSE.md).

## Implemented foundation

| Area | Current behavior |
| --- | --- |
| Persistence | One actor-owned Store tree, with Nyxus and Hylix selected per complete Memory declaration |
| Privacy | Owner-private Data and keys, opaque child attachments and nonowning service bindings |
| Access | Shared actor read/write frames, borrowed service views and guarded module access |
| Lifetime | Accounted ChildSlot/ChildMap ownership, move-only Detached tickets and stale-binding checks |
| Admission | Compiled physical/semantic catalogs with carrier interpretation dependencies, explicit predecessor acceptance and rejection before saved pointer access |
| Lifecycle | Generated root initialization, transient teardown, guarded KEEP startup and explicit owner-local conversion |
| Application interfaces | Bounded Wire endpoints, generated interface metadata and clients; required external IC protocols retain their fixed encoding |
| Selective request access | Tripwire fixed areas, named lazy fields and borrowed Rust builders; synchronous endpoints recorded as raw methods |
| Async SDK | Calls, futures, executor and timers, with scoped access reacquired after await |

Static layout and declared-contract checks execute at build time. Runtime checks
remain for changing state, including ownership, generation, loans, installed
contracts and external-input bounds. The IC supplies trap rollback; write scopes
do not maintain an undo journal and returned errors do not reverse mutations.

## Engines and collections

Nyxus exposes native retained Map, Set, Vec, Queue, Box, Rc, Weak, String,
SharedSlice and SharedString. Map/Set use B-trees. Native values use the explicit
allocator and recursive data admission; physical compatibility is separately
certified. Store does not depend on concrete collection implementations.

Hylix supplies a stable64 arena, fixed-record codecs and same-tree module records,
plus Map, Set, Vec, Queue, Blob, String, Cell, SharedCell and Shared.
Module records decode once per actor frame. Dirty records publish before the
coherent byte cache flushes; read-only frames do not publish. Clean cache contents
are disposable, and stable bytes remain authoritative after a committed frame.

Hylix collections transfer and retire ownership explicitly. Scoped temporary
owners and named-record field tokens support construction and mutation, while
guard loans protect frame completion and final retirement. This remains a more
demanding authoring model than native Rust ownership.

Hylix domain data lives in stable memory; small Store directory, attachment and
record descriptors remain retained kernel anchors. A root independent of the
preserved heap is not a project requirement. The separate unsafe `Plain` proof
lends native fixed-record references from checked aligned buffers. It does not
supply a native stable Map or general Plain application conversion/KEEP; see
[the Hylix boundary](../cdk-rsx/crates/cdk-rsx-engine-hylix/README.md).

## Exact relationship graphs

[Exact graphs](../cdk-rsx/crates/cdk-rsx-graph/docs/guide.md) provide labelled, weighted adjacency with optional
reverse indexes. Minima has mutable packed, degree-aware and base/delta layouts,
frozen CSR/CSC, and persisted bounded BFS/intersection cursors. `NyxusGraph`
operates directly on retained native values and exposes bounded adjacency pages
and iterators. Callers own their native graph algorithms and traversal state.
Weighted shortest paths and SCC/GRAIL/two-hop indexes are outside the current APIs.

## Async and upgrade boundaries

Calls return owned responses under explicit byte/decode limits. A successful
remote execution can still produce a locally oversized or undecodable response;
applications must preserve effect identity and outcome uncertainty. Cleanup
origin is separately marked on synthesized rejection. See [Wire](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) and
[method entry](initpath.md#async-calls-and-callback-entry).

No Store scope, service view, guard or provider loan crosses `await`. Carry owned
values and reacquire a fresh frame in the continuation. Before KEEP, applications
establish their business boundary and release registered transient services;
the SDK requires quiescent callbacks, tasks, timers, memory loans and providers.
See [upgrades](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md).

## Limits and remaining work

Tripwire supports fixed scalars, inline bytes, bounded text/byte fields, explicit
typed `Nested` children and bounded `List` views. Primitive aliases, arbitrary
containers, enums and `Option` are not automatically encoded. Its handles cannot
cross await. Automatic Wire client generation does
not encode Tripwire; clients use its compiled schema and builder. See the
[protocol guide](../cdk-rsx/crates/cdk-rsx-tripwire/docs/guide.md).

- General upgrades with unresolved remote work or live physical handlers are
  not implemented. Takt supports explicit cold conversion of unattempted work,
  timed waits, parallel joins and terminal results; attempted tasks and event
  addresses remain on their original definition. See
  [workflow evolution](orchestration.md#workflow-evolution-and-upgrade-boundaries).
- Cross-compiler/standard-library image conversion is not implemented.
- Allocator and Store-kernel format conversion are not implemented. Application
  predecessors use the current kernel/compiler contract; see the
  [freeze boundary](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#kernel-and-allocator-freeze-boundary).
- Tracing GC, moving compaction, automatic workload affinity and automatic
  discovery of arbitrary transient/static roots are not implemented.
- Native hash, radix and spatial structures still need implementations and
  representation contracts. Removed encoded-engine APIs
  are not current collection support.
- Hylix performance and explicit ownership ergonomics need further work. Larger
  application records and populated tables need their own measurements.

Native tests, actual IC lifecycle checks and matched complete workload evidence
cover different questions. Passing one cohort does not qualify every later
artifact or every application. Performance comparisons must include complete
work, latency and memory, with separate body, whole-execution and cycle metrics.
See [testing](sdk-testing.md) and [profiling](profiling.md).

Preserve source/artifact identities, test scope, measurements and failures with
each verification run. This guide describes API support and limits rather than
aggregating historical test counts or benchmark totals.

## Experimental Minima collections

[Minima](../cdk-rsx/crates/cdk-rsx-collections-minima/docs/guide.md) implements collection-controlled stable storage with exclusive
64 KiB blocks, fixed encodings and explicit borrowed workspace. Its separate
collection crate supplies FixedVec, SlotArena, BitmapSet, FrozenHashMap/Set,
FrozenSortedMap, FrozenPrefixSums, membership filters and approximate sketches.
Thirteen additional paper directions are implemented and exported: Standard
Ribbon retrieval, Rateless IBLT reconciliation, Memento, SetSketch, Breadcrumb,
QSketch, OmniSketch S1, fixed-range DDSketch, dense ExaLogLog, complete ZOR,
bounded Aeris adaptation, external vertex cutset sampling and PHOBIC indexing.
Their [API and variant limits](../cdk-rsx/crates/cdk-rsx-collections-minima/README.md#paper-collections)
identify the supported behavior. Rateless encoder/decoder are one direction.
Scalar control and owning Root/Collection descriptors remain in root-attached
Nyxus Data; it is not another Store Memory selector.

Minima's shared authority can also provide Hylix's virtual byte image without
changing existing engines. Native
[foundation tests](../cdk-rsx/crates/cdk-rsx-engine-minima/tests/foundation.rs),
[authority tests](../cdk-rsx/crates/cdk-rsx-engine-minima/tests/authority.rs) and
[collection tests](../cdk-rsx/crates/cdk-rsx-collections-minima/tests) exercise the
storage and algorithm boundaries. Native provider restoration does not establish
actual canister KEEP or rollback. Verify lifecycle and complete endpoint costs
for the exact target artifact; see [testing](sdk-testing.md) and
[measurement](benchmarks.md).

Minima remains experimental. Bulk constructors and adaptive updates have bounded
scratch/capacity; frozen structures need replacement. Retrieval/perfect hashing
does not provide membership. Deletable filters and simple-graph updates require
authoritative exact evidence, while Aeris needs complete backing keys for safe
removal/refinement. QSketch assumes immutable positive per-key weights;
OmniSketch S1 assumes unique immutable append records and disjoint merge inputs.
Graph `NoSample` and incomplete Rateless decoding are inconclusive. Smaller
logical representations still pay whole-block minima and do not establish an
IC performance improvement.
