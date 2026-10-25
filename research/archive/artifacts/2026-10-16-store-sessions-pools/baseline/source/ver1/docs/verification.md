# V1 validation and review

The format-7 Store and cdk-rsx runtime were requalified on 16 October 2026 with
`nightly-2026-10-15`, edition 2024, SIMD128, the Rust Wasm transformer and
PocketIC 16.0.0. Current source intentionally rejects earlier prototype storage
formats; no compatibility reader or alternate old runtime is retained.

The current pass adds explicit persistent object layouts, generated bounded field
getters/setters, scoped fixed-object admission and compact reusable sequence
slots. It retains graph ownership, the shared host allocator and IC rollback. Read-only reviewers examined
the changed ownership and unsafe-memory boundaries. Fresh final artifacts passed
both ordinary application and low-level memory/upgrade/rollback suites.

## Executed checks

| Check | Result |
| --- | --- |
| Workspace all-features, Shop V1 and Store no-default-feature suites | 739 passed across overlapping configurations; zero failures; three ignored documentation examples |
| Actual-build static contract fixtures | 68 invalid programs rejected; three valid controls built; four additional isolated nested-layout programs rejected |
| Wasm64 authoring contracts | Three invalid programs rejected; scoped access compiles |
| Source policy, formatting and generated Wasm/Candid checks | Passed |
| Four application canisters and async fixture | Rebuilt wasm64 artifacts installed, called and upgraded successfully |
| Low-level IC qualification | Passed generated field rollback, actor DTS/rollback, mixed graphs, backlog scaling, startup, allocator reuse and sparse addresses above 4 GiB |

Counts across native configurations overlap and are not unique-behavior counts.
Current logs are archived with the
[final qualification evidence](../../research/artifacts/2026-10-16-typed-rooted-production/final/).
The [application report](../tests/apps/report.json) and
[IC report](../tests/ic/measurements.json) record source/artifact provenance and
proof flags. The archived execution manifest additionally hashes the exact
PocketIC server and both executed native harnesses. The initial 333-file source
snapshot remains immutable for the module-fields cohort; the final snapshot
changes only Shop's banner setter to demonstrate the generated API and was
requalified through the complete app suite. Three strengthened projection tests
were rerun separately after the overlapping native suites above.
Historical package-rename/Clippy/SIMD experiments retain their own snapshots.

New focused tests cover forged stale interior headers after reuse, metadata and
allocation-head coherence, revision exhaustion before publication, duplicate
pins/disposal during Ring overwrite, malformed allocation bounds before copying,
nested scratch loans and short-encoding allocation behavior. Platform tests
independently audit physical blocks, free bins and the free end extent through
6,000 mixed operations, as well as alignment, coalescing, exact tail transitions,
realloc preservation and growth failure. Field-view tests cover privacy, query
mutation, exact versions, current collection replacement and skipping unrelated
value decoders.

The new [typed projection tests](../crates/cdk-rsx-store/tests/typed_projection.rs)
exercise generated setters/getters through two injected service aliases on both
lending and copying backends. A scalar read beside an untouched 8-KiB array reads
less than 2 KiB; a setter plus alias read reads less than 4 KiB and writes less
than 2 KiB. Adjacent values and saved child identities remain intact. Duplicate
child references survive removal and movement until the final saved edge is
removed. A separate variable-layout record grows and shrinks through 32 KiB,
including zero length, with both aliases observing current data before reopen.
These byte-count assertions distinguish bounded field access from whole-record
fetching; they are not IC instruction measurements.

The actual-IC generated-field probe mutates retained and stable module fields,
grows referenced Cells to 32 KiB and appends through projected Deque handles. A
late explicit trap restores logical values, the entire exposed retained Store
extent and the complete stable image. This comparison excludes the retained
platform anchor, transient runtime and unused Wasm capacity. A successful retry
then survives a changed-binary, same-schema keep upgrade. Shop separately proves
composed schema conversion through generated root hooks.

The [isolated negative fixtures](../../research/artifacts/2026-10-16-typed-rooted-production/nested-invalid-object/)
prove that unused memory contracts reject invalid object alignment nested inside
Cell, Deque, HistoryRing and AppendLog without calling constructors.

Compile-fail fixtures force actual builds, including actor predecessor/converter
signatures, inferred memory revisions, recursive contract validation, private
handles, malformed binding declarations and immutable query capabilities. The
new selected-field API preserves these boundaries. No borrowed memory view may
escape a scope or cross `await`; whole-record edits still prohibit reentrant
bound operations.

## Scoped Map traversal follow-up

The subsequent additive Map facade exposes `range`, `keys` and scoped cursors
without changing persisted layouts or the tree algorithm. Two new native tests
exercise both retained and stable placements, ordered cross-leaf traversal,
unrelated service writes between steps and same-map invalidation. The six
existing binding tests and seventeen Map tests also passed. Actual-build
contracts now pass **71 negative fixtures and four positive controls**, including
three cursor escape failures and a valid scoped query cursor. Three benchmark
native tests independently check result order, predicate counts and the timed
payload checksum.

Fresh wasm64 benchmark artifacts completed **552 verified PocketIC calls** on
maps already containing 100,000 records, including single insertion, lookup,
bounded iteration and predicate find. The [focused report](../../bench-2026-10-16-181253.md)
and [frozen evidence](../../research/artifacts/2026-10-16-map-100k-consumed/)
record the precise intervals and provenance. An earlier iterator cohort remains
diagnostic because it allowed deferred Motoko payload reads; the final cohort
forces payload consumption inside both timers. The full application/upgrade
suite above belongs to its earlier frozen format-7 snapshot and was not rerun
for this additive facade change.

## Actor-root lifetime and schema checks

[Actor tests](../crates/cdk-rsx-store/tests/actor_root.rs) cover automatic disposal of
unattached births, omission of old root fields, shared nested ModuleRefs,
remove/reinsert within one transaction, final-alias removal and cleanup after
reopening. They reject independent owners after actor initialization and reject
unmarked multi-root stores at the actor-install boundary.

[Contract tests](../crates/cdk-rsx-store/tests/contracts.rs) deliberately use leaf
codecs with identical compact `SCHEMA` values but different bounds under nested
Map/Cell handles. Their root `CONTRACT`s differ; wrong binding and migration
resumption reject. Record/variant reordering preserves identity, while changed
names or payload contracts change it. The const SHA implementation is checked
against the standard SHA-256 `abc` vector. Static derivation remains a contract
for declared shapes, not a proof that handwritten codecs or visitors are truthful.

Existing native suites exercise 70,000 resource slots, mixed-arena rollback,
ranked attachment independent of descendant count, alias accounting, generation
checks, constructor restrictions, dynamic nested conversions, map payload
isolation, sequences/logs, NodeStore and spatial-index behavior.

## Generated lifecycle in real apps

The [app harness](../tests/apps/src/main.rs) builds ten prepared wasm64
artifacts: two revisions of four ordinary apps and one cross-subnet async fixture. [Its report](../tests/apps/report.json)
records their hashes, Candid hashes, call counts and evidence flags.
Both revisions embed `.did` files generated from typed endpoint and root
constructor descriptors as public `candid:service` metadata. Artifact checks
require exact bytes, final method/mode agreement and absence of the former Candid
query export; installed module hashes tie those checks to the running canisters.

Shop starts with real V1 data: seven listings, stock Cells, an adopted 16-KiB
Blob and stable settings. The generated V2 hook converts inventory and stock,
adopts descriptions/settings and creates stable pricing. The first business
query after `install_code` sees V2. A repeated V2 replacement preserves the
current graph and stable image. There are no app migration-maintenance methods.
Native root tests additionally verify exact adopted handles and complete cleanup.

Quickstart, workflow and world exercise same-contract binary replacement,
controller checks, finite input bounds and domain behavior. Workflow preserves
its 64-KiB input and execution history. World preserves entities and a spatial
query cursor before checking movement/removal and invalid continuations.
Retained-only operations leave stable images unchanged; stable-child mutations
are observed in physical stable memory. The apps use the generated root macro;
qualification-only methods are confined to the separate memory-demo and async-probe fixtures.

All four app endpoints use SDK attributes, shared controller guards,
immutable `root::read` queries and `root::with` updates. The rebuilt app suite checks every update guard before
Candid decoding, envelope limits on migrated endpoints, V1-only schema restrictions
and description/reclamation/spatial request bounds. The app and low-level
memory/DTS reports both use newly compiled SIMD-enabled artifacts. The async
fixture checks singleton-tuple reply encoding and rejects external calls to the
private timer executor. Every default artifact contains actual SIMD operators.

## cdk-rsx runtime and build policy

The [fork provenance](../crates/cdk-rsx/UPSTREAM.md) records the six local source
packages. Build checks require the wasm64 default and reject upstream CDK runtime
packages or alternate persistence crates. Concrete invalid builds reject removed
storage helpers, the legacy executor adapter, independent post-upgrade attributes
and the old macro crate override. These are deliberate rejection fixtures,
not supported compatibility APIs.

The [async harness](../tests/apps/src/async_probe.rs) uses actual cross-subnet IC
calls and one-round polling during observation windows. A separate update mutates
the root while a roundtrip is suspended. Rejections are handled; scheduling an
IC call while holding the advanced Store lease traps. Sixty-four callbacks trap
with a 256-KiB allocation alive in each future, run recovery drops and roll back
callback writes in both retained and stable resources. A later call succeeds.

A direct keep-memory upgrade during a pending call is rejected by the generated
quiescence guard. The test then observes `Stopping` while an outstanding call and
the stop request remain pending, drains both, upgrades, starts and calls the new
binary. Retained and stable data survive; transient recovery counters reset.
The optional runtime hook registers a timer again after replacement, and both
initial and reconstructed registrations execute against the root.

Native regressions additionally check timer cleanup releases method contexts
and counters, and canceled invocations cannot restore deleted slots or drop
closures under the registry borrow. The latter is not an exhaustive IC test of
serial timer cancellation. Cancellation with a second callback still outstanding,
all timer/management/composite-query paths and production concurrency remain
unqualified; see the [fork findings](../../research/cdk-rsx-fork.md).

## IC time slicing and whole-install rollback

The [actor fixture](../canisters/memory-demo/src/actor_upgrade_probe.rs) invokes
the actual actor driver in `canister_post_upgrade`. It converts a retained map,
changes a stable Cell from u32 to u64 and omits an obsolete stable Blob. Its
ninth map item deliberately burns over 4.1 billion instructions, after an earlier
internal copy scope has finished. All scopes remain inside IC installation.

The [actor harness](../tests/ic/src/actor.rs) measured **4,104,937,020 instructions
across three scheduler rounds** with production application-subnet settings.
An update submitted while installation was paused remained pending and then ran
against V2. A query during the pause saw the old snapshot. Successful return
had no pending migration or retired resources.

A separate installation deliberately trapped after conversion, activation and
cleanup. It also crossed three rounds. The harness compared **1,077,248 retained
bytes and 1,114,112 stable bytes**, byte-for-byte, against the pre-upgrade images;
both matched, as did the old executable hash and logical root state. The old
binary remained writable. Retrying succeeded. Fresh V2, repeated V2 and rejection
of an incompatible predecessor also passed.

This establishes the bounded-scope driver under the IC's enclosing
installation rollback. A native returned `Err` alone cannot provide that outer
rollback. The probe does not exercise replica checkpoint abort/restart, arbitrary
application converter peaks or the whole-install instruction ceiling. The IC
still imposes finite total instruction/memory budgets. Source and target graphs
coexist during conversion, and individual internal steps retain finite work and allocation limits.

## IC scaling and platform evidence

The [full IC report](../tests/ic/measurements.json) verifies source and artifact
hashes before/after execution. The three-artifact build requires identical source
manifests before/after compilation. The report also records harness hashes and
the pinned toolchain; it is written only after all assertions pass.
Both ordinary suites fingerprint profiles, generated interfaces where applicable,
instruction inspections and toolchain records alongside the Wasm. Source snapshots
begin before transformer compilation. Harness hashes include the actor and async
submodules. Each harness verifies the exact PocketIC 16.0.0 server version.

With 1,024 nested children and zero, 1,024 or 8,192 pending retirements, the
complete nested read costs **1,389,869 sampled instructions**. It remains the
same after keep-memory replacement and after draining the backlog. Store open
costs **241,526** across sampled states. The fixture uses raw owner transactions
to construct a controlled backlog; ordinary Module updates would amortize cleanup.
These samples exclude replies, post-return accounting and complete replicated
message costs. They establish no global startup/backlog scan, not universal speed.

The wider suite also covers 32 mixed-placement dynamically upgraded children
plus an alias, atomic-budget and converter rollback, semantic-only revisions,
startup statics/BSS, transient allocator reuse, wrong keep/replace modes and
missing/corrupt anchors. Sparse probes preserve retained markers above 4 GiB
with 4,312,006,656 main-memory bytes, and stable markers with 4,295,229,440 stable
bytes. Sparse addressing is not qualification of fully populated multi-GiB data.

The native scaling/routing benchmark reports under `benchmarks/results/` retain
their original source hashes and describe the earlier format-4 snapshot. Their
numerical costs do not measure the new actor lifetimes or stronger contracts.
Current native behavior tests and current IC measurements are distinguished above.

## Reproduction and review

The historical [matched compiler experiment](../benchmarks/results/ic-modern-simd.json)
installed scalar and SIMD builds for both placements, each into three fresh
canisters. Counts repeat exactly and value checks pass. SIMD lowers sampled hot
read instructions by 5.25–5.29%, varied reads by 3.79–3.84%, replacements by
0.83–0.90% and inserts by 0.76–0.81%. This is whole-module compiler behavior,
not an isolated Map algorithm or elapsed-time measurement. Those SIMD artifacts
matched that experiment's default memory fixtures byte-for-byte; they are not the
new format-7 artifacts. See [methodology](../benchmarks/simd.md).

From `ver1/`:

```sh
./tools/check.sh
source tools/env.sh
cargo clippy --workspace --all-targets --all-features -- -D warnings
(source tools/wasm-retain/env.sh; cargo clippy --workspace --exclude cdk-rsx-wasm --exclude cdk-rsx-candid --exclude cdk-rsx-bench --lib --all-features -- -D warnings)
./tools/run-examples.sh
./tools/wasm-retain/smoke.sh
./tools/wasm-retain/bench-simd.sh
```

Historical package-rename qualification logs are `target/rename-check.log`,
`target/rename-native-clippy.log`, `target/rename-wasm-clippy.log`,
`target/rename-app-build.log`, `target/rename-app-run.log`,
`target/rename-ic-build.log`, `target/rename-ic-run.log` and
`target/rename-simd.log`. Those records describe the earlier qualification, not
additional current executions.

Read-only peer reviews covered lifecycle exports/argument typing, single-owner
binding, automatic lifetimes/migration pins, recursive contract propagation and
IC qualification design. Findings fixed unmarked-kernel adoption, Candid lifetime
checking, derive constant hygiene and migration-job/catalog phase consistency.
The [whitepaper](../design/kernel.md), [status](status.md), and
[research record](../../research/actor-root-installation.md) state remaining limits.

Modernization peer reviews covered the root attribute, generated Candid, Wasm
transformer, unsafe copy buffers, SIMD attribution and evidence provenance.
Review and final builds caught macro type-name shadowing, singleton-tuple wire
encoding, the timer's private transport exception, conditional doctest coverage
and incomplete evidence fingerprints; these were fixed and qualified.

## Startup-bound service qualification

Native binding tests cover shared Rc identity, coherent sibling access, pure child
edit rejection, construct/use/attach, detach/reattach, final detachment with a live
transient service, transparent handle encoding and reentrant edit rejection.
Compile-fail tests reject query mutation, opaque-field access, escaped views and
futures, wrong binding signatures and malformed transparent derives. Application
qualification exercises Checkout calling shared Inventory, branch movement and
nested upgrades; async qualification rejects writes from a query guard.
