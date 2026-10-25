# IC review of playground remediation

Initial source baseline: `5077a883122b8e6cd2baac5c194d01a9e2fcbc00`.
This note reviews the cursor, standalone-build and recursive-contract lanes.
Source review and actual PocketIC qualification pass across 29 freshly prepared
Wasms: four standalone/recursive revisions, ten application/async revisions,
three lifecycle revisions and twelve collection revisions. The focused ordinary
performance gate also passes. The IC lane inspected source and receipts, without
runtime/SDK edits, builds or benchmark execution.

## External evidence and execution boundary

The official [resource limits](https://docs.internetcomputer.org/references/resource-limits/)
checked on 17 October 2026 list a 5-billion instruction query limit, 3-MiB
nonreplicated reply limit, and 300-billion install/upgrade instruction limit.
These are platform ceilings, not application work budgets or reserved capacity.
RSX's [Candid boundary](../../../ver1/crates/cdk-rsx/src/memory.rs) independently caps
arguments and encoded replies at 128 KiB; decoding also has work/skipping quotas
and a type-table limit. Reply size is checked after encoding, so bounded domain
results are still necessary.

The [upgrade specification](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
preserves stable memory, preserves Wasm memory only with `wasm_memory_persistence
= keep`, and makes the lifecycle sequence atomic on failure. Other Wasm state
is discarded. Ordinary [message rollback](https://docs.internetcomputer.org/references/message-execution-properties/)
also covers the current execution, not earlier successful messages. Neither
rule supplies an application callback ABI or drains outstanding remote calls.

Read-only local IC source is pinned to
`60344996b38c27481445fb45b8f4372cb2673768`, not a current deployed replica.
Its [upgrade state machine](https://github.com/dfinity/ic/blob/60344996b38c27481445fb45b8f4372cb2673768/rs/execution_environment/src/execution/upgrade.rs#L42)
has separate paused pre-upgrade/start/post-upgrade phases; `execute_dts` occurs
at lines 157, 357 and 482. Pauses return the clean canister while keeping staged
work privately. The [installation helper](https://github.com/dfinity/ic/blob/60344996b38c27481445fb45b8f4372cb2673768/rs/execution_environment/src/execution/install_code.rs#L470)
publishes successful application changes or discards them on failure. A DTS
slice is not a committed migration batch and does not reset the total budget.
See the existing [atomic-upgrade investigation](../../archive/background/ic-atomic-upgrade-execution.md)
for the detailed source audit. The fresh lifecycle run described below also
exercises a multi-slice actor upgrade and a late failure.

The current-source companion review inspected IC
`ef2369f7abab66b2254995e73355002a8130987f`.
[KEEP handling](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/execution_environment/src/execution/upgrade.rs#L915)
requires explicit persistence options for an enhanced-persistence predecessor
and requires the marker on the successor for KEEP. It still accepts explicit
Replace; RSX rejects the resulting missing retained anchor. The marker itself
does not verify application schema compatibility.

The performance receipt pins PocketIC 16.0.0, binary SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`;
its exact replica revision remains unestablished. The standalone runner separately
verifies server version 16.0.0. Neither establishes identity with the current
upstream IC source inspected above.

## Untrusted R-tree continuations

Observed in [spatial.rs](../../../ver1/crates/cdk-rsx-collections/src/spatial.rs):
the codec has a fixed-size header and at most 64 eighteen-byte frames. Decoded
frames never restore the private `admitted` proof. `search_page` checks the
actual tree identity, revision and query rectangle. The first use of each
decoded frame checks live resource ownership, allocation incarnation and an
exact 400-byte node extent through Store. Only descendants read from admitted
node bytes take the private direct-read path. Every returned leaf still passes
rectangle intersection, and traversal loads at most the chosen node budget,
with fanout eight. [World](../../../ver1/canisters/world/src/world/mod.rs) limits both
node loads and results to 1..=32 and bounds the cursor bytes before decoding.

The implementation review found that individually bounded but repeated or
unordered frame depths could make a forged stack grow beyond the encodable
64-frame limit on descent. The implemented fix requires strictly increasing frame
depths. This preserves the stack bound without scanning the complete tree or
adding authentication work to each query. A cursor remains a traversal position:
tampering may skip or repeat otherwise readable results. An endpoint must
independently authorize its selected index and rectangle; cursor possession is
not authorization and does not establish a complete, unique snapshot.

The source/test review passes for the strictly ordered decoder and the new
World endpoint helper. The implementation owner's
[native receipt](../../../playground/reservations/cursor-follow-up.md) records 20
focused spatial tests and five World unit/integration tests passing; raw logs
were not retained as files. Tests cover both backings, foreign same-owner
resources, forged allocation identity, boundary depths, repeated leaf positions
and targeted single-byte masks.

The [new application report](../../archive/artifacts/2026-10-17-playground-remediation/apps/report.json),
SHA-256 `716405c0d33154286310b1ca4c77db905a6a867d326ea3d906326b2a9e5bd4f0`,
now establishes actual World endpoint execution. Malformed/forged identities,
query mismatch, positions and depth ordering reject. A 64-frame repeated-leaf
cursor completes through one-node pages, with a narrowed rectangle, bounded
results and decodable continuations. Ordinary results and stable bytes stay
unchanged; a valid cursor survives same-contract KEEP and becomes stale after
mutation. This is targeted adversarial coverage, not exhaustive fuzzing or a
query-cost benchmark. The decoder adds at most 63 depth comparisons to an
accepted cursor and no persistent reads; that is source-derived work, not a
measured instruction delta.

## Standalone application build

The builder accepts an application manifest, selected package/features
and isolated output directory, compiles wasm64 with the pinned workspace
compiler, and links a temporary native descriptor driver against the application's
native library built in its original workspace. Both builds receive the same
feature flags, and their emitted feature sets are compared. Keeping that workspace
preserves its lockfile, patches and dependency feature forwarding. The builder
then uses the existing Rust `cdk-rsx-wasm` preparation,
inspection and Candid checks. The driver must not invent an interface or obtain
different revision features from the default set. A successful raw Cargo build
alone does not establish an installable retained-memory artifact.

The [root macro](../../../ver1/crates/cdk-rsx-macros/src/root.rs) generates all three
lifecycle exports. Pre-upgrade's [SDK gate](../../../ver1/crates/cdk-rsx/src/wasm.rs)
requires no Store lease, drained physical callbacks and an idle executor.
Post-upgrade reopens/converts, binds, releases Store and restores transient
runtime state; it is not a second quiescence check. The
[transformer](../../../ver1/crates/cdk-rsx-wasm/src/lib.rs) resets the runtime zone below
16 MiB, replays statics and preserves the retained arena. It requires init/post
exports, but **does not require pre-upgrade**; the actual qualification runner
independently verifies all three lifecycle exports. Its Candid checker proves embedded
bytes and method names/modes, not independently typed argument/result schemas.

The [actual standalone report](../../archive/artifacts/2026-10-17-playground-remediation/standalone/report.json),
SHA-256 `21304b9cc4aac8dc2ba1f0f2b6c05d6a9c281d38f9213747378da8452fefd147`,
passes four freshly prepared Wasms: two standalone and two recursive revisions.
All 24 artifact/sidecar checksums match; original before/after source manifests
are identical, and the report's harness hash matches the inspected runner.
The standalone package and library names differ. V1 enables default API features;
V2 disables defaults and enables its revision/extra API. Exact DIDs, embedded
metadata, public exports, memory64 profile and actual endpoint availability agree.
Fresh install, guarded updates, malformed Candid rejection, populated V1-to-V2
KEEP conversion, post-upgrade mutation, repeated V2 KEEP and fresh V2 all pass.
This closes the actual independent-workspace pipeline gap; it is not a general
claim about arbitrary native dependencies or caller-specific linker setups.

The [application verification receipt](../../archive/artifacts/2026-10-17-playground-remediation/apps/verification.json)
also passes ten fresh Quickstart/Shop/Workflow/World/async revisions. The reviewer
checked all 60 listed artifact/sidecar hashes, report/harness hashes and the
347-input before/after source guard. Besides the cursor cases, the run covers
Shop's typed root conversion, explicit Replace rejection, 64 callback traps,
Store release around awaits, in-flight upgrade rejection, stop/drain followed by
KEEP, timer restoration and successful post-upgrade async calls. SDK growth
checks compare complete stable images, rooted payloads and physical page counts;
they do not compare the entire retained Wasm image.

The [lifecycle report](../../archive/artifacts/2026-10-17-playground-remediation/lifecycle/ic-report.json),
SHA-256 `200c70325e9b7c5b793d0866ab9222fe930f30694cd1cb044dbd3ef5c68c367c`,
passes three freshly prepared memory-demo revisions. All 15 archived entries,
ten live artifact/sidecar hashes, 351 source inputs, embedded build manifest and
qualification-harness hashes were checked. The actor probe consumes
4,103,450,701 instructions across three scheduler rounds with production
2-billion-instruction slices. A paused query sees the old snapshot; a queued
update waits and then executes V2. An intentional trap after conversion and
cleanup restores the complete retained Store image, complete stable image and
old module hash. Retrying, repeating V2 and fresh V2 succeed; wrong-source
conversion rejects. This supplies actual generic post-upgrade atomicity evidence,
separately from the generated application hooks and recursive fixture.

That run also covers mixed-placement mutation rollback, typed fields and shared
references, dynamic child conversion resumed across a changed binary, bounded
cleanup, and sparse retained/stable addresses above 4 GiB. The stable high-address
probe uses the raw adapter; it does not allocate 4 GiB of Store collections.
Sparse marker checks do not prove every byte up to the 6-GiB limit was touched.

The [additional collection execution receipt](../../archive/artifacts/2026-10-17-playground-remediation/new-collections/execution.json),
SHA-256 `f079e8f1d3d57b541b9843be49d3aaa7534e4d9ffe7e802f3564b59cd60b82e4`,
passes ten cases on twelve fresh Wasms. Review verified all ten report hashes,
451 source hashes, 62 artifact hashes and compiler dependency coverage for all
twelve Wasms and seven native tools/descriptors. RadixMap, HashMap, HashSet and
BloomFilter pass query discard, update-trap rollback, same-input retries and
same-contract KEEP in both placements. Separate conversion cases pass typed
HashMap/RadixMap/Map V1-to-V2 conversion, exact value checks, ordered mutation
rollback/retry, and V1/V2 same-contract KEEP. These compare complete stable bytes,
logical retained results and capacities, not complete retained images. Temporary
boundary payloads are tested after upgrade, not retained across it. No failed
collection conversion or throughput comparison is claimed. All ten worker
receipts record successful cleanup with no remaining owned servers.

## Recursive types, ownership and upgrades

Recursive type contracts need not permit cyclic persisted ownership. The
implemented graph descriptors use immutable compile-time terms and
active-ancestor backreferences. Compiler `TypeId` values locate backedges but
are not hashed as nominal schema identity. The graph walker limits each
calculation to 256 active edges and 16,384 visits, including cache-admission
walks. A separate reference-depth graph returns unknown depth for recursion
while preserving finite nonrecursive ranks. This is build-time contract
calculation, not a runtime schema registry. The runtime retaining/reclamation
engine is unchanged.

The existing [retaining graph](../../../ver1/crates/cdk-rsx-store/src/storage/graph.rs)
counts duplicate edges and rejects actual cycles. Unknown reference depth uses
an exact reverse-ancestor search only when cheap safe proofs do not apply;
[Store](../../../ver1/crates/cdk-rsx-store/src/storage.rs) caps that fallback at 1,024
nodes and 4,096 incoming edges. Recursive contracts cannot claim a finite
descending depth merely to skip this changing-state check. These caps also mean
some large valid DAG attachments can fail with `BudgetExceeded`; type support
does not promise arbitrary graph depth or constant attachment cost.

Scope finalization checks touched disposal candidates without recursively
walking descendants. Reclamation releases bounded graph/allocation work; shared
children remain retained until their last counted edge disappears. Existing
IC rollback provides atomicity if publication or cycle admission traps. Native
tests require their explicit snapshot host; a returned error alone does not
undo successful native writes.

The new recursive qualification fixture uses 32-element paths, at most 64
entries per folder map and at most 256 subtree visits for a depth-increasing
move; it checks these before detaching. Its cycle probe deliberately writes a
new stable child before attempting the forbidden edge. The actual endpoint
runner compares stable bytes and public canary state after rejection; exact
resource counts and both-image rollback remain explicit native fixture checks.
The [actual recursive result](../../archive/artifacts/2026-10-17-playground-remediation/standalone/report.json)
passes nested creation, sharing, movement, cycle-canary rollback with the expected
`retention cycle` rejection, recursive folder/document conversion, surviving
document aliases after detach, explicit reclaim budgets, repeated KEEP and fresh
V2. This is direct recursive success and mutation-rollback evidence. It does not
exercise a failed recursive upgrade hook or establish large-graph throughput.
The separate lifecycle failure result above must not be described as a failed
recursive conversion. No eager descendant destruction or cycle collector is
implied by recursive type support.

The native receipt review confirms five recursive fixture tests for V1,
six for V2 and eight structural-contract tests passing, including both-image
rollback, shared aliases, bounded cleanup, explicit V1-to-V2 conversion,
same-version repeat installation and actual object/version mismatch rejection.
Additional integration tests cover seven recursively composed collection kinds;
the cached type walker is compared with its uncached evaluation on a mixed
recursive graph. These checks do not establish production-scale recursive cost.
The unchanged original Knowledge Base reproducer now
[passes native checking](../../../playground/knowledge_base/follow-up.md); its captured
compiler log completes successfully. That trial remains compile-only and does
not establish a working Knowledge Base application.

The [final native/static receipt](../../archive/artifacts/2026-10-17-playground-remediation/native/README.md)
records 1,285 successful Rust test executions across feature variants and
doctests, 94 negative and seven positive codec probes, 23 builder tests, three
negative and one positive Wasm authoring probe, and passing SDK policy,
formatting and whitespace checks. Its 343 final input hashes remain unchanged.
The descriptor limits of 256 active edges and 16,384 visits both reject during
compilation; only the synthetic depth fixture raises Rust's recursion limit to
reach the explicit graph guard. Earlier obsolete-expectation failures are
retained and explained in the receipt.

## Performance preservation scope

The [focused performance report](2026-10-17-playground-performance.md) and
[comparison receipt](../../archive/artifacts/2026-10-17-playground-remediation/performance/comparison/summary.json)
pass: all 1,092 selected cases/3,276 samples have unchanged body and inner
instructions, all 4,206 message-step positions are unchanged, and all 65,520
committed-memory comparisons are unchanged. The reviewer checked table hashes,
row counts, instruction/step deltas and spreads, and raw/control/plan hashes.
The six families are Map, HashMap, RadixMap, Deque, Cell and NodeStore at
100/100k, both placements; Cell sizes mean bytes. Identical runner, compiler,
PocketIC, logical workloads and canonical target flags bind the comparison.
Twelve fresh Wasm files differ by -24 to +10 bytes; that is not runtime memory.

These are read-labelled updates with immutable scoped access, not query-latency
measurements. Committed snapshots exclude transient peaks, stack high-water,
allocation traffic and dirty-region charges. Cursor decoding and recursive
attachment scaling remain outside this performance gate; instruction equality
does not establish their cost or a universal preservation bound.

The separate [compile-scaling receipt](../../archive/artifacts/2026-10-17-playground-remediation/performance/compile-scaling/receipt.json)
has six successful native fixture checks. A 32-edge chain of **33 separately
authored types** reached the 90-second cap and was killed without a compiler
conclusion. This is a real compile-time qualification limit, not a compiler
rejection, slowdown ratio or limit of 32 runtime Folder instances. The one-type
self-recursive fixture completed in 1.47 seconds; two mutually recursive types
completed in 3.22 seconds. Single wall-time observations include Cargo, parsing,
derives and const evaluation with shared caches and concurrent host work; no
matched older compile-time baseline exists.

Post-measurement native/static-check corrections are recorded separately from
frozen evidence. The final
[standalone delta receipt](../../archive/artifacts/2026-10-17-playground-remediation/standalone/final-test-only-source-delta.json)
and [application delta receipt](../../archive/artifacts/2026-10-17-playground-remediation/apps/final-test-only-source-delta.json)
preserve the original reports, manifests and source archives. Their final
380-/347-input inventories and archives match current files, with four/three
test-only changes and no added or removed inputs. Inspection against the actual
performance and application archives confirms that all 19,224 bytes of the
derive file before `#[cfg(test)] mod tests` are identical. Its later edits inspect
the generated graph and current framed-name/domain expressions. Other corrections
affect integration-test gating, compact-schema collision assertions and synthetic
compile-probe recursion limits. A separate native receipt independently derives
the corrected frozen wire header outside those application inventories. These
changes preserve production macro generation, application code and runtime
behavior; the completed Wasm and performance results remain applicable. No rerun
of the earlier measurements is claimed.
