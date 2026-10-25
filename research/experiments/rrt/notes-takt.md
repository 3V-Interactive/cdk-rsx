# Takt port friction and blockers

## SDK generic authoring — fixed by parent lane

`MemoryContract` rejected any generic parameters at
`cdk-rsx-store-derive/src/memory_contract.rs:5`; `Bindings` similarly rejected
at `bindings.rs:6`. Takt requires `Memory<D,E>` and `Engine<D,E>` with concrete
application-owned carrier/error types. Encoding these as bytes would lose the
recursive root contract and typed migration safety. A temporary manual Binding
was used during initial authoring, then removed once the SDK added generic
support. The library now uses `Persistent, MemoryContract` and `Bindings`
derives, plus exact-version opaque handles.

## Payload accounting API

Store Codec exposes a maximum encoded size but not a nonallocating exact-size
estimator. The engine accepts without serialization when `T::MAX_SIZE` fits;
otherwise it currently encodes the individual bounded value to measure it.
Prepared request+input similarly measure both values. This is correct but may
cost more than source `CandidX.estimateSize`; a trustworthy codec size traversal
could avoid temporary bytes. Do not claim benchmark parity before measuring.

## Shared scheduler/async integration

A driver must not invoke nested `root::with/read` from `lease.changed()` while
another scope is active. Reactor uses a coalesced timer wake; full
readiness reconciliation runs only from its pump outside the current root
scope. Takt returns owned launch tickets and keeps physical handler identity
separate from logical attempt completion. The concrete IC adapter must preserve
that distinction and acquire the shared Reactor callback permit.

## Honest completeness

The first implementation is not the complete Motoko library port. Typed migration and generated child coordination are now implemented and under
qualification. Full revision archives and rich historical inspection remain explicit work.
The encoded representation passed its source-derived real PocketIC recovery
probe. The native retained runtime now also passes the sixteen-case actual IC
lifecycle gate and a focused partial-join KEEP gate; these do not constitute the
complete source test matrix. Missing features must not be replaced
with application workaround state machines or silently disabled generator cases.

## Generic graph constant-evaluation cost — fixed by parent lane

The first concrete root with two `MemoryHandle<u64,u32>` attachments triggered
Rust's `long_running_const_eval` denial. A temporary test-only allow let the
13 initial engine semantics tests run; all passed. Root traced repeated generic
contract DAG traversal: concrete nodes were memoized, generic instantiations
were not. The SDK now anchors generic owned codec nodes as well, without hashing
TypeId or adding stored/runtime metadata. The temporary test allow was removed. Later, the larger combined Reactor +
Rechain + Takt application still crossed rustc's heuristic warning threshold.
Root added a narrowly scoped allow only to generated finite SHA contract
constants; graph depth/visit limits and type/upgrade validation remain enforced.
This changes neither the stored signature nor runtime behavior.

## Collection value width — corrected in the port

The encoded RSX Map used by the first port has a 4 KiB codec ceiling. Workflow
records can exceed it by design. The initial port used independently owned Cells
behind compact map keys. The current runtime pools private node, execution and
parallel-outcome slots in NativeMap; exact requests retain their Cells. ValueSlot
keeps large Data/Error slots in ordinary fallback Cells, so the compact index
does not constrain application payloads. This preserves the declared 16–64 KiB
data and up to 4 KiB error budgets. Concrete payload derives now give `ValueSlot<T>`
exact backing under its 384-byte inline policy, with a 32-byte handle fallback;
generic/custom slots keep a conservative buffer. No private slot address becomes a public
identity, and owning aliases still participate in bounded Store reclamation.

The [parallel-outcome comparison](native-join-results-2026-10-19.md) records the
small-join slab-space tradeoff. Actual IC tests preserve two finished siblings
and a waiting third branch through changed-binary KEEP, including 60 KiB owning
payloads and declaration-order failure selection. See the
[partial-join gate](../../ver1/research/experiments/partial-join-ic/README.md).

## IC task isolation and callback cleanup

The IC/SDK audit found that protected async tasks launched in one pump message
can be cancelled together when one callback traps. The Takt native driver uses
`spawn_migratory` and a retained cleanup guard instead. The guard clears only
after successful reply processing; cleanup uses a fresh root scope, records
uncertainty and releases the exact physical attempt once. This requires real
PocketIC trap/callback qualification, not just testing `physical_exit` in a
native harness.

## Metrics review

Workflow metrics are transient cumulative counters, reset when the runtime is
bound after install/upgrade, matching source Runtime.mo. They are independent
of optional retained tracing and IC instruction/cycle measurements. Admission,
graph visits, task attempts and terminal executions must not be conflated.
A per-visit finished guard now records a caught task failure once without also
counting that same visit as completed. Terminal metrics remain distinct from
visit metrics. Tracing default changes affect future executions, and enabling
a diagnostic ring on a running execution records current restored state rather
than inventing past events.


## UpgradeContext capability mismatch — corrected and regression tested

The first planner prototype mutated the old history ring and cleared its source
engine after copying. Ordinary Write tests allowed this, but installation-time
UpgradeContext::create exposes BirthWrite, which correctly rejects changes to
pre-existing resources. The planner now reads only source memory, creates a new
bounded history ring when needed and returns a replacement handle. Root cutover
owns detachment/reclamation. A regression using real actor V1→V2 installation
passes; it would fail with the original planner. No SDK relaxation was needed.

## Same-version definition shape — implemented and native-tested

Motoko Engine.mo startup compares a saved function-free graph descriptor as well
as the workflow version (lines1188–1194). A root's type signature alone cannot
detect reordered graph node IDs or a different edge while the carrier Rust type
stays unchanged. The current Rust recovery initially checked only VERSION.

The correction uses a generator-computed digest of the function-free graph
contract, saved with each execution and compared during startup recovery. This is
build-time hashing plus one bounded startup comparison, not runtime code hashing
or a scan on public operations. A mismatch suspends that execution as
DefinitionChanged, matching source behavior. Explicit migration checks the
correct frozen source descriptor and publishes the target signature. Native
regressions pass for changed-graph suspension, restoring the original graph and
idempotent shared-call accounting; real KEEP qualification remains separately
tracked by the four-artifact Takt probe.

The first canonical four-fixture build was rejected by its unchanged-input guard after V1 because the workspace lockfile was refreshed during the build; no Rust input had a modification time inside that interval. The initial guard did not preserve its before map, so the precise lockfile change cannot be reconstructed. The pipeline now resolves metadata first and persists before/after file hashes plus the exact changed paths on rejection. All four encoded-representation fixtures subsequently passed the guard and real IC tests, with receipts in research/takt-ic-build-receipt.json. A compiled artifact without the complete matching receipt is not treated as qualified.


## Native retained representation — shared SDK extension

The original specialized retained collections only accepted fixed Copy values
without owning references. That was insufficient for generic workflows, nested
opaque modules, exact request bytes and immutable shared payloads. The SDK now
provides compiled layout/reference graphs and owning-reference accounting for
native slots, a Native derive for application records/enums/dynamic bounded
values, and a native Cell with the same scoped Binding/MemoryField interface.
The library does not maintain a parallel root, allocator or lifetime system.

A safety review found that generated enum slot fields in the application's own
module were writable by safe same-module code, allowing a tag to name an
uninitialized union member. All generated slot/payload definitions now live in
a private child module; compile-fail tests verify safe code cannot modify those
fields. Serialized continuation bytes validate tags at their cold boundary.
Normal trusted native reads do not add repeated validation.

Takt native state separates frequently changed metadata from immutable Data,
Error and exact Request values. The bounded embedded-payload experiment keeps
small Data/Error native slots directly in heads and uses ordinary Cell storage
for larger slots; exact Requests remain Cells. Repeated metadata publication
tracks exact owning references without payload encoding. The module's small persistent envelope still
uses ordinary root contracts and opaque composition; hot counts, maps, queues,
records and payloads are specialized native retained values. This is a prototype
contract replacement, with no encoded compatibility path. The
[experiment report](takt-embedded-payloads.md) records native correctness, matching
host costs and fallback footprint; final application IC qualification is separate.
