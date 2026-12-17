# Current support and limits

The SDK defaults to wasm64 and offers an explicit wasm32 build target.
Native targets support tests and tools. See the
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
| Actions | [Store reducer trees](orchestration.md#actions-and-private-reducers) with typed refusals, local dispatch and optional Rechain recording |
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
Noncapturing decision functions can still read globals or mutate shared
state. The application must keep decisions and writes deterministic,
exclude mutable aliases and propagate every failed child commit. Check
[the actual writes against the model](../cdk-rsx/crates/cdk-rsx-cli/README.md#compare-a-reducer-with-its-model)
and verify rollback through installed queries.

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

<a id="limits-and-remaining-work"></a>

## Supported usage and upgrade boundaries

### Own retained data explicitly

Declare persistent data in the Store tree. Nyxus reclaims retained allocations
through Rust ownership. Strong reference cycles can keep allocations alive,
so use weak references for back-links that do not own their targets. Register
transient roots for shutdown and rebuild service bindings on startup.
[Runtime memory and KEEP](runtime-memory.md#keep-and-measurement)

### Use a matching Tripwire client

Tripwire endpoints use a declared schema of fixed scalars, inline bytes,
bounded text and byte fields, typed `Nested` children, and bounded `List`
views. Use the matching Tripwire schema and builder on the client. Borrowed
request handles stay within the synchronous call.
[Tripwire guide](../cdk-rsx/crates/cdk-rsx-tripwire/docs/guide.md)

### Qualify upgrades against installed state

KEEP upgrades retain Wasm memory. Use the same target memory profile and an
admitted Store, allocator, and compiler contract. Owner-local migrations convert
application data under that contract. Changes to the SDK or compiler can use
compatibility qualification when the old and new builds preserve the same
contract.
[Upgrade boundaries](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#kernel-and-allocator-freeze-boundary) ·
[Build compatibility](compatibility.md)

The default orchestration lifecycle drains live transport and workflow work.
The supported KEEP profiles cover selected future-reader inbox frames, local
workflow states such as timed waits, and addressed Reactor replies already
accepted for a waiting Takt execution. Follow the eligibility checks for the
selected profile.
[Workflow and delivery upgrades](orchestration.md#workflow-evolution-and-upgrade-boundaries)

### Test and measure the deployed build

Exercise install, upgrade, and rollback with populated data on the exact canister
build you plan to deploy. Measure complete calls with realistic records and table
sizes. Use native tests for data-structure and application behavior, and canister
runs for lifecycle and instruction measurements.
[SDK testing](sdk-testing.md) · [Profiling](profiling.md)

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
