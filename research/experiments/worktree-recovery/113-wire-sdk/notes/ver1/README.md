# cdk-rsx · ver1

A working first implementation of a persistent `Store` for Rust canisters:
shared allocation, typed persistent collections, composed module memory,
automatic rooted lifetimes and typed schema upgrades. One logical kernel combines retained Wasm memory and stable64 memory, with
typed references between them. The controlled retained-memory profile runs as
real Wasm and is exercised through upgrades in PocketIC.

The application SDK is **cdk-rsx**, our fork of the IC Rust CDK for wasm64,
with this Store as its only persistence system. It includes bounded public typed Wire
entrypoints, controlled raw Wire endpoints, async calls, executor, timers and
management helpers. The [RRT workspace](../rrt/README.md) ports Takt, Reactor and
Rechain; its coverage and performance boundaries are recorded separately.
See the [SDK guide](crates/cdk-rsx/README.md) and [fork provenance](crates/cdk-rsx/UPSTREAM.md).

All library and tool crates use the `cdk-rsx` prefix:

| Crate | Role |
| --- | --- |
| `cdk-rsx` | Canister SDK, typed endpoints and root lifecycle |
| `cdk-rsx-candid`, `cdk-rsx-candid-derive` | Fixed IC management protocol codec; not linked by the ordinary SDK |
| `cdk-rsx-management-types` | Fixed external management interface types |
| `cdk-rsx-wire` | Shared IC Wire payload/frame codec for controlled peers; exposed as `cdk_rsx::wire` with SDK allocation scoping |
| `cdk-rsx-store` | Shared memory, typed objects, ownership, scoped access and generic upgrades |
| `cdk-rsx-collections` | Ordered/hash maps and sets, RadixMap, BloomFilter, Cell, sequences, Blob, NodeStore, RTree and scoped views/conversion helpers |
| `cdk-rsx-store-derive` | Persistent codecs and upgrade-plan derives |
| `cdk-rsx-platform` | Retained/stable adapters and runtime allocator |
| `cdk-rsx-wasm` | Final Wasm validation and startup transformation |
| `cdk-rsx-bench` | Native storage benchmarks |

Applications import persistence contracts from `cdk_rsx_store` and structures
from `cdk_rsx_collections`, for example `use cdk_rsx_collections::Map;`. The SDK
also exposes the Store API as `cdk_rsx::store`. Examples depend directly on Store
so derives resolve their contracts, and on Collections for the structures they
use. Store and the SDK do not require the standard collection crate. Store's
`Codec` and native object ABI are separate from Wire transport and public Wire.
See the [Wire guide](docs/wire.md) for raw methods, private init/upgrade decoders
and the public Wire/raw-method metadata boundary.
The [Wire guide](docs/wire.md) covers public types, dependency aliases and
the static-schema contract for cached headers.

Custom collection crates depend on Store and use the same public extension
interface as the standard structures. See the
[independent collection example](examples/custom-collections/README.md).

## Start here

Read the [application memory conventions](../convention.md) for folder layout,
root setup and composed V1 → V2 upgrades.
For an application outside this workspace, follow
[the app-owned build workflow](BUILDING.md): `tools/build-app.py` accepts its
manifest, revision features and output directory, generates Wire metadata from the
app's typed descriptors and prepares the final wasm64 artifact. The SDK supports
only `wasm64-unknown-unknown`; application builds need no target selection.

```sh
# From the repository root:
cd ver1
bash tools/wasm-retain/setup.sh
./tools/check.sh
./tools/run-examples.sh
```

These scripts place dependency caches, build artifacts and temporary files inside
`ver1/`. Cargo defaults to wasm64. Native checks select the host target using the same
pinned workspace compiler as Wasm builds. The Wasm integration uses
wasm64 and Python 3; its build script installs a pinned nightly
and standard-library sources into `.rustup/` inside this version. The IC smoke
script uses a pinned PocketIC server and may download it into `tmp/`.

Each example is a self-contained Cargo crate under `canisters/`, owning its IC
entrypoints, domain code, memory versions and tests. Start with the
[quickstart entrypoints](canisters/quickstart/src/lib.rs) or the
[shop entrypoints](canisters/shop/src/lib.rs). `./tools/run-examples.sh` builds
controlled Wasm binaries, installs all four apps plus an async qualification fixture in PocketIC, calls their Wire
methods, upgrades each to a changed binary with retained memory, and checks the
saved application state. The [example guide](docs/examples.md) links each service
and explains the lifecycle.

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

```rust,ignore
// root/mod.rs
#[cdk_rsx::root(bindings = crate::scores::Scores,
    bind = |_, saved| Ok(crate::scores::Scores::bind(saved.players)))]
pub mod memory;
// Business methods live in scores.rs; root only attaches and binds its memory.
```

A later Wire update accesses the saved root through a synchronous closure:

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.put(player, score));
}
```

The [quickstart](canisters/quickstart/src/lib.rs) implements this pattern.
`root::with` lends a view of startup-bound services, runs the operation and releases Store access before
returning. Async methods return owned values from that closure before awaiting
an IC call, then acquire the root again after the reply. The CDK also rejects
scheduling a call while its advanced Store lease remains held.

The applications attach one actor memory root containing nested modules. Shop V2
converts inventory entries and stock Cells, adds stable pricing and adopts
unchanged settings/descriptions. Conversion and cleanup complete during the
upgrade. See [memory conventions](docs/memory-conventions.md).

`VecMemory` remains the native unit-test backing. The IC host opens one
`Store<HybridMemory<RetainedMemory, StableMemory>>`. Shop keeps inventory in
retained memory and settings in stable memory; workflow places its child module
in stable memory. Quickstart and world use the retained default. All have one
root and one namespace. The [whitepaper](design/kernel.md) describes this memory
architecture, dynamic nested conversion and remaining qualification limits.

Ordinary records use plain `#[derive(Persistent)]`. Each complete memory boundary
uses `#[derive(Persistent, MemoryContract)]` in its `memory/vN.rs`; compilation
obtains the revision from `vN` and validates the complete contract. The actor
root additionally declares `cdk_rsx_store::actor_memory!(Memory);` for installation
behavior. The codec describes field names and nested types,
independently of that revision or the Rust type's name and path. See
[schema authoring](docs/schema.md).

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at commit, makes
it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Commit examines only touched candidates.
Ordinary actor/module updates perform up to eight reclamation work units before the user
operation; installation drains its root's retirement queue before returning.
Physical cleanup follows counted edges in bounded steps, without decoding
application values or tracing the Rust heap. Idle canisters may retain queued
physical garbage until another update or optional reclaim operation; it is not
an additional application root. Raw unrooted owners retain explicit lifetime
APIs. Actor mode rejects other owners and independent named roots.

An explicit maintenance endpoint calls `root::reclaim(budget)` outside a business
scope. It reports `work_units` and `pending` after finalization and has no hidden
prepass; zero budget inspects status. Native hosts use `Actor::reclaim`.

`Codec::CONTRACT` is a 32-byte, domain-separated SHA-256 identity of the
canonical value encoding. `OBJECT_CONTRACT` also identifies the selected object
layout and recursive representation contracts. Both are computed during
compilation from finite descriptor graphs; recursive owned module types close
those graphs with structural backreferences. `ModuleRef` includes its child's
revision and object contract. These descriptor pointers are compile-time
implementation machinery, never persistent application pointers.
The 104-byte root catalog stores `OBJECT_CONTRACT` beside compact `SCHEMA` and
explicit revision. Binding compares saved bytes with compiled constants, without
runtime schema hashing or graph scans. These digests do not prove handwritten
codecs truthful or mathematically collision-free. Custom composites must identify
the child representations they store. Canonical framing and migration alias
checks retain compact `u64 SCHEMA`; Cell's schema also identifies its object layout.

The retained profile has a 6-GiB main-memory address limit and reserves the
first 2 MiB for stack/statics and the following 1 GiB for runtime memory. Retained access uses bounded Rust windows.
Stable64 addresses remain 64-bit in the separate stable address space.
Saved ABI and geometry checks reject incompatible retained images.
Choose a child
module's storage with `ModuleRef::new_in(tx, Storage::Stable, constructor)`;
its saved handle works from either arena. Updates inherit that child's persisted
placement for new allocations. Both arenas share write scopes and reclamation.
The hybrid kernel requires keep-memory upgrades because shared metadata remains
retained, even when application payloads are stable. See [storage placement](docs/backends.md).

## What is implemented

| Layer | Implementation |
| --- | --- |
| Shared allocation | Retained/stable routing in one namespace, buddy arenas, small automatic placement groups, free-space reuse, kernel-qualified resource identities and allocation incarnations |
| Resource lifetimes | Finite compiled reference depths where provable, exact unranked cycle fallback for recursive/opaque contracts, automatic rooted lifetimes, counted pins and bounded reclamation |
| Mutation failure | Immediate IC trap; the host rolls back the whole execution across both memories and all earlier write scopes |
| Schemas | Finite structural graphs including recursive owned types, build-time field/variant identity and collision checks, bounded encodings and reference visitors; one revision per memory boundary |
| Module roots | One marked actor root; raw stores may use named roots; compile-time contract/revision checks, typed child ModuleRef handles and stale-generation checks |
| Migration | Generated actor install driver, typed nested Map/ModuleRef/Cell conversion, tracked creation and aliases; advanced resumable engine |
| Wasm memory | Separate transient/durable zones, reusable transient allocator, controlled static initialization, retained-anchor validation |
| Extensibility | Independent collection crates own layouts, algorithms, scoped views and conversion adapters over the same public Store capabilities |

`Store::write` lends a scoped mutation capability; it has no undo buffer,
transaction journal, savepoints or separate commit protocol. A persistent
mutation failure immediately traps the IC execution, rolling back **all** its
writes, including earlier successful scopes. Lifecycle conversions use the same
host boundary for the whole installation. Pure preflight reads and detached edit
callbacks can return errors before changing memory. Validate expected business
rejections before mutation. An ordinary error reply outside a mutation boundary
does not roll back an IC execution.

Native recovery tests simulate that host boundary with snapshots in test support;
production Store code neither snapshots nor catches panics. Do not catch a native
storage panic and continue using the partially modified Store without restoring
its complete backing. On the IC the trap is uncatchable by Rust code.

## Data structures

These structures live in `cdk-rsx-collections`, separately from the Store. Their
scoped views remain available through generated memory field accessors, so
application methods still use `self.memory.entries()?.get(&key)`. Import
`cdk_rsx_collections::UpgradeCollections` for collection-specific conversion
methods such as `cx.rebuild_map` and `cx.convert_cell`. Generic root/module
conversion stays in Store.

The [collection guide](docs/collections.md) covers scoped Rust iterators,
conditional edits, bounded bulk work and ownership. Iteration is fallible and
returns owned values; page methods explicitly allocate results. Run the
[complete IC API benchmark](../bench/README.md) to measure operation instructions
and memory snapshots across placements and populated sizes.

| Structure | Layout / behavior | Details |
| --- | --- | --- |
| `Map<K,V>` / `Set<K>` | Compact small maps, then B+ trees; encoded branch search, separate value slabs with fixed-value slot reuse, key-only cursors | [Map](docs/map.md) |
| `HashMap<K,V>` / `HashSet<K>` | Local hash-trie growth, stable hash contract and exact collision chains | [Hash and prefix structures](docs/hash-and-prefix.md) |
| `RadixMap<V>` | Adaptive byte-prefix routing with separate values and ordered prefix/range access | [Hash and prefix structures](docs/hash-and-prefix.md) |
| `BloomFilter<K>` | Approximate membership; epoch clear retains capacity; no exact cardinality | [Hash and prefix structures](docs/hash-and-prefix.md) |
| `Cell<T>` | Independently mutable bounded record, reference-aware replacement and edit | [Cell](docs/cell.md) |
| `Deque<T>` / `Queue<T>` | Chunked endpoints; small values inline; bounded prefix pruning | [Sequences](docs/sequences.md) |
| `HistoryRing<T>` | Indexed retained window and absolute sequence identities | [Sequences](docs/sequences.md) |
| `AppendLog<T>` | Absolute append positions, indexed pages and bounded prefix pruning | [Logs](docs/log.md) |
| `NodeStore<T>` / `NodeId<T>` | Typed recursive logical nodes with explicit store ownership | [Nodes](docs/nodes.md) |
| `Blob` / `BlobBuilder` | Immutable chunked bytes, incremental construction, radix-indexed reads | [Blobs](docs/blobs.md) |
| `RTree` | Independent spatial nodes, splits, bounded CondenseTree deletion and intersection cursors | [Spatial](docs/spatial.md) |

Collections store typed durable handles, so a map can contain cells, other maps,
queues or blobs. They share allocation; no virtual-memory slot is assigned per
collection. The R-tree demonstrates that this interface supports a different node
layout and algorithm rather than forcing every structure through Map.

The [preceding qualified optimization](../research/2026-10-17-round8.md) keeps
fitting Hash mutations encoded, writes fixed Map edit slots directly, reuses
caller-owned RTree removal buffers and borrows Radix mutation routes before
narrow terminal writes. That round left Store format 9 and the application APIs unchanged.
Map format 4 stores canonical wire keys and values; Hash format 3 and Radix
format 4 retain their compiled object profiles. The
[matched benchmark](../bench-2026-10-17-141508-comparison.md) records the measured
tradeoffs separately from [correctness qualification](docs/verification.md).
The subsequent [playground remediation](../research/2026-10-17-playground-remediation.md)
changes compile-time contract identities without retaining the earlier prototype
identity scheme. Its native/static and actual-IC qualification passed; the
[focused preservation gate](../research/2026-10-17-playground-performance.md)
found exactly unchanged instructions and committed memory in its measured cases.
The record also identifies a compile-time limit for deep chains of distinct types.

Collection modules compiled into the canister can allocate index, payload or general groups and read selected byte
ranges. Map uses this interface to keep searches away from values: misses,
membership checks and key scans request no payload bytes; a successful `get`
requests the selected encoded value. Groups begin with small extents rather than
reserving 8 MiB per collection. See the [identity and locality design](design/automatic-locality.md).

## Applications and upgrades

Run `./tools/run-examples.sh` to install and exercise these services in PocketIC,
or open the [example guide](docs/examples.md):

- **quickstart:** Wire `put` / `get` over a map attached during installation.
- **shop:** real V1-to-V2 schema deployment, nested inventory/settings/pricing,
  stock conversion, immutable descriptions and bounded upgrade/reclamation.
- **workflow:** nested execution/node state, generated phase variants, ready
  queues, bounded history and immutable input.
- **world:** entity records and a spatial index updated together.

After `source tools/env.sh`, run `cargo test --workspace --all-features` for
reopening, failed-operation rollback, upgrade resumability and cleanup checks.
Use `cargo test -p shop-canister` to focus on
the shop, or select another canister package. Those fixtures live in test files; canister entrypoints expose domain operations
and bounded maintenance. The PocketIC application harness lives in `tests/apps/`.

Bound services keep their writable memory identities private. A port to Rechain would
invoke these owner operations through its existing authorized commit boundary;
this repository does not implement a replacement dispatcher.

## Real IC/Wasm checks

```sh
./tools/wasm-retain/smoke.sh
```

The [Wasm tool](tools/wasm-retain/README.md) builds independent binaries, transforms
and checks their memory layout, then installs/upgrades them in PocketIC. It tests
persistent kernel/collection state, fresh statics, transient allocation reuse,
trap rollback and fail-closed upgrade cases. The profile has explicit fixed memory
zones; it is a tested integration profile, not automatic compatibility with every
Rust runtime or linker configuration. See [IC tests](tests/ic/README.md).

The transform controls memory initialization and allocation integration. The
separate cdk-rsx runtime supplies calls, callbacks and timers. Its generated
pre-upgrade guard requires drained callbacks and tasks before transient state
can be rebuilt; ordinary futures do not survive upgrades.

The [validation and review record](docs/verification.md) lists the executed checks,
review findings and commands to reproduce them.

## Measurements

[Page profiling](docs/page-profile.md) attributes logical heap/stable touches to
synchronous source scopes. Its diagnostic build reports a calibrated charge
model separately from actual instructions; it is disabled in ordinary artifacts.

[Benchmark instructions and results](docs/benchmarks.md) distinguish native timing
and backing-memory byte counts from IC instruction-counter samples. Native
`std::collections::BTreeMap` is a nonpersistent reference; its times are not a fair
standalone claim about persistence overhead versus another persistent system.

Historical [scaling](benchmarks/results/scaling/README.md) and
[routing](benchmarks/results/hybrid/README.md) reports retain their original
source/executable fingerprints and earlier kernel costs, including the removed
journal. They do not measure the current implementation. The
[current benchmark](../bench-2026-10-17-141508-comparison.md) and
[verification record](docs/verification.md) identify the qualified collection
workloads, 70,000-resource native checks and actual IC scale probes.

## Design and limits

- [Storage format and allocator](docs/storage-format.md)
- [Runtime memory and serialization costs](docs/runtime-memory.md)
- [Versioned memory conventions](docs/memory-conventions.md)
- [Schema authoring](docs/schema.md)
- [Structural schemas and memory revisions](research/structural-schemas.md)
- [Module and migration API](docs/modules.md)
- [Implemented scope and qualification limits](docs/status.md)
- [Current design whitepaper](design/kernel.md)
- [Port requirements snapshot](design/needed.md)
- [Research and earlier peer review](design/research/README.md)
- [Hybrid-memory findings](research/hybrid-memory.md)
- [Wasm64 implementation findings](research/wasm64.md)
- [Canister lifecycle and Candid host findings](research/canister-lifecycle.md)
- [Automatic identity and upgrade findings](research/automatic-identity-upgrades.md)
- [Motoko memory-convention findings](research/versioned-memory-conventions.md)
- [Upgrade authoring and replay contract](research/upgrade-authoring.md)
- [Map locality findings](research/map-locality.md)

The whitepaper describes the current architecture. `docs/status.md` identifies
what this implementation actually supplies. Published layout compatibility must
be established deliberately before deploying valuable application state; this
repository currently defines a development V1 with no historical compatibility
adapters.
