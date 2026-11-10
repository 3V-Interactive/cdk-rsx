# Ninth verification batch

Started 6 November 2026 from factory
`788b75bca40b08e25bc55611bb516a94f637ac5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The user authorized implementation,
formal verification, hardening, runtime fixes if confirmed, review and merging
across the [ten researched contracts](../experiments/2026-11-06-after-batch8/plan-batch9.md). Work in progress is not
a qualified result; historical checkpoints retain their original identities.

| Workstream | Reviewed result |
| --- | --- |
| B9-1 Sparse byte callbacks | Merged: root/extent and dense callback fallback; sparse Store payload handoff remains open |
| B9-2 Buddy-to-slab span | Merged: small-order owned spans and alignment; typed header remains open |
| B9-3 Slab-owned tickets | Merged: five issued cell capabilities under a supplied typed span; final return remains open |
| B9-4 Hylix pooled buffers | Merged: three actual owning clients; full-128 formal history remains open |
| B9-5 Minima page publication | Merged: bounded actual call protocol; physical byte theorem remains open |
| B9-6 Store physical binding | Merged: supplied typed cell, guard counts and selected binding; outer Store ownership remains open |
| B9-7 Startup admission | Merged: generated decision, emitted wrappers and finite canonical upgrade checks |
| B9-8 Ashroot index delta | Merged: exact changes, zero maintenance calls for equal keys and concrete storage refinements |
| B9-9 Tripwire windows | Merged: exact nested arithmetic, concrete SliceSource reads and bounded owned publication |
| B9-10 Executor identities | Merged: bounded actual registry histories and supplied full-width generation transitions |

At most four workers run alongside integration, without nested workers. Each
has an isolated factory/SDK checkout and owns mutable caches, targets and
output. Integration provisions read-only links to existing admitted tools and
private configurations; no worker installs, updates, repairs or retargets tools.
No Kani proof sources the product environment or invokes implicit Rustup setup.

Freeze clean source before qualification. Use actual implementation with exact
source correspondence/strict erasure, complete independent obligation
inventories, valid constructed callers and independent logical/body controls.
Record supplied resource origins, target/geometry/history bounds, primitive and
stdlib laws and unsupported features. A model, native witness, timeout or
frontend-only success is not an owning implementation theorem. Refresh only
the exact producers a new consumer imports, preserving real source identities.

Annotations and ghost resources stay erased. Add no runtime owner registry,
scan, journal or representation change for proof convenience. Actual runtime
repairs require SDK review and relevant native/IC plus matched instruction,
latency, completed-work and memory qualification. User-facing runtime issue
reports use only the confirmed counter, currently **2**. Proof/runner repairs
do not increment it.

Keep one synchronous DTS upgrade, IC rollback and private module memory; no
loan, view or guard crosses await. No migration continuations or partially
migrated call-denial mode is proposed. Commit authored proof/runner/test source
and concise scope notes. Generated evidence stays ignored until review, then
is removed after process/lease audits with completed worktrees. No push or
external deployment is part of this batch.

## First merged components

[Small-order buddy spans](../../../verification/docs/workstreams/buddy-slab-span-batch9.md) qualify at
`2d7fa9a7079a9d8b2b84508e42a54e2ae8e904ec`, SDK16: 16 reports/100 inventoried
goals/253 closed leaves, independent order-0/order-1 origin and complement
controls, exact erasure rejection and four native allocator-source cases.
Root reconsumed the complete raw inventories/reports and every numeric/bitmap/
bin producer, source/configuration/compiler ticket at that original code freeze,
then verified native artifacts and the same-source header frontend rejection.
This historical reconsumption performed no new proof run or receipt relabelling;
the notes branch was restored afterward. Sixteen focused tests pass on main.
All intermediate split summaries, relative origin, exact extent, absolute
alignment and owner rejoin are covered in the supplied singleton-page scope.
The actual header initializer still hits `Repeat`; typed slab handoff is open.

[Hylix pooled buffers](../../../verification/docs/workstreams/hylix-pool-batch9.md) qualify at factory
`dc72eb983df777263c20c135148586de92741658`, SDK16: three actual owning clients,
23 authored assertions/four covers, four exact logical negatives, canonical
body-admission rejection and a separate actual 128-slot native witness.
Root independently reconsumed every final source/stage/manifest/tool/report
identity, native compiler/artifact/sentinel and the body rejection before the
notes-only commit. All eleven focused tests pass after merging. Actual pool
construction, initialized access, disjoint reuse and last-buffer lifetime are
covered in the named geometry; the complete 128-slot formal history timed out
and is explicitly outside ordinary acceptance.

[Minima publication](../../../verification/docs/workstreams/minima-publication-batch9.md) qualifies its
bounded call-protocol export at `4be1c832124ba72efca68e62ac44f0c3379c4319`,
SDK16: four recorder/forwarder instantiations, 27 authored assertions/seven
covers, three exact logical negatives and body-admission rejection. The
recorder owns no bytes; these are exact zero-source/write-range/publication
and metadata facts for the checked instantiations, not a generic Memory or
physical-zeroing theorem. The separate complete-SDK native fixture checks every
byte after reuse into both destinations and frames the header/neighbor.
Root independently reconsumed the complete logical cohort, native compiler/
Cargo/environment/1,217 dependency-file bindings, artifacts and exact native
negative gates. Ten focused tests pass after merging. Older byte-effect
timeouts and the prior `9bc33583` cohort keep their separate identities.

No SDK/runtime code changed in these components. No new performance measurement
or runtime correction follows; the confirmed counter remains **2**.

## Further merged components

[Root byte callbacks](../../../verification/docs/workstreams/sparse-callbacks-batch9.md) qualify the named
root/extent fallback at `ba0a0094bc1b725dbdafe15c81332d622dec2b27`, SDK16:
11 reports/64 inventoried goals/64 closed leaves, independent ordinary Err and
Ok effect controls after ultimate-owner rejoin, an unavailable-metadata control
and exact erasure rejection. Three actual dense/scalar Kani clients add 18
authored assertions/seven covers and three exact negatives. The separate native
witness uses complete actual sparse construction, claims and reopening.
Root independently reconsumed all source/stage/tool identities, the complete
39-theory classification, every report/control and native record/artifact at the
original code freeze, then restored the notes branch. Independent peer source
review found no blocker for this limited export. No new SMT ran during review.
Sparse metadata-to-Store-payload authority and general VecMemory ownership
remain open; the root fallback does not create permission from a pointer.

[Store typed-cell loans](../../../verification/docs/workstreams/store-loans-batch9.md) qualify at
`a7f1026e0622b4c77afb9f342052d0ce775f4c0c`, SDK16: five actual selected
clients, 28 authored assertions/11 covers, four exact negatives, two body
controls and the exact full-SDK frontend boundary. The native complement builds
the complete SDK and checks ordinary clients plus forgotten-guard/query-write
refusals. Root independently reconsumed the full logical cohort and sealed
native compiler/Cargo/environment/artifact/dependency bindings; independent
peer source review found no blocker. Eleven focused tests pass after merging.
The component receives an actual separately owned typed cell; numeric address
containment alone supplies no permission. Read-only use requires the supplied
global absence of competing write contexts. Complete Core/frame/conversion/
physical-containment ownership remains open.

[Ashroot index deltas](../../../verification/docs/workstreams/index-delta-batch9.md) qualify at
`7a8041651b4f3e218e1a2aec687b0dbca5571a3a`, SDK16: nine reports/35 goals,
all closed, four exact logical negatives and two strict-erasure controls.
Root independently reconsumed every source/stage/tool binding, all eleven raw
theories, both checked concrete trait refinements and the complete reports and
controls. Equal keys make zero insert/remove calls, proved using erased ghost
counters. The generic result imports explicit lawful-key/storage contracts;
the constructed BTreeSet client additionally imports pinned stdlib effects.
The shared report checker admits a literal refinement only for its exact
declared checked path/main; default inventories and helper exclusions remain
strict. No Btree/backend/projection or whole-table-integrity theorem follows.

[Executor identities](../../../verification/docs/workstreams/executor-registry-batch9.md) qualify at
`4ddd6c55e4de79da2b41b9cba436d7ef9ba427f0`, SDK16: six positive harnesses,
36 authored assertions/eight covers, five exact logical negatives and two
canonical-source admission controls. Actual registry bodies use the real
MethodContext, SmallVec, VecDeque and slotmap types with empty queues. Ordinary
constructor histories reach two overflow slots; full-width generation checks
start from a separately supplied well-formed seed. Root independently
reconsumed every source/type/stage/tool/command/environment/report binding and
the production-native record, 54 dependency files and 112 artifacts. Native
128-by-17 histories remain finite evidence. Twelve focused tests pass on main
after fixing one test's dependence on a pre-existing local registry cache;
only the host test changed, and the qualified factory remains historical.
Task polling, TLS, callbacks and arbitrary registry histories remain open.

[Tripwire windows](../../../verification/docs/workstreams/tripwire-window-batch9.md) qualify at
`f02318bbc05bd07f110b50e35acc66c529318549`, SDK16: eight positive harnesses,
31 reachable authored assertions/21 covers, five exact logical negatives and
six canonical-source admission controls. Root independently reconsumed all
original source/stage/tool/command/environment/manifest/report bindings,
observed child-exit logs and the sealed production-native ticket, compiler,
artifacts and output. Independent peer source review found no material blocker.
Full native64 arithmetic and source identity are separate from bounded actual
SliceSource reads and owned publication. A virtual length supplies no physical
authority; private BytesView fixtures do not prove generated field admission.
Generic custom-Source content/initialization laws, allocator failure and a whole
generated-message/IC/Wasm theorem remain open.

At integration checkpoint `9b15e94c`/SDK16, all **741 verification-tool tests**
passed in 400.160 seconds. That was the six-component checkpoint, before the
executor and Tripwire merges. The earlier interrupted dirty-checkout attempt
qualified nothing; it exercised the clean-source gate while a progress note
was uncommitted. No merged-main SMT or core replay is implied by tool tests or
historical component artifact review.

[Slab-owned tickets](../../../verification/docs/workstreams/slab-tickets-batch9.md) qualify at
`3089b4c16a8ae09b1b88b464821aad1e5e0c35aa`, SDK16: eleven reports/113 goals,
all closed; four complete-scope semantic controls each close 558 leaves and
leave exactly one designated leaf open. Three strict-erasure controls, the
consumed-ticket rejection and three complete allocator-source native cases
also pass. Root independently reconsumed every current source/stage/tool/raw
theory/report/control and the sealed native compiler/artifacts before merging.
Independent peer source review found no blocker. Unique exclusive cell
capabilities move between a fixed owner and consuming tickets while the parent
lifetime remains live, then rejoin the same supplied typed 256-byte image.
The actual capacity is 28 cells; this client uses a five-cell prefix. Fresh
origin, typed header initialization, full-capacity/list histories and final
span return remain open.

This consumer explicitly reuses the complete six-suite native producer family
at its original `f7cfa807` identity. Root reconsumed that family at the actual
historical checkout and verified all 32 producer inputs are unchanged. The
component-local adapter pins its exact original raw ticket, source closure,
manifests, tool, canonical stages, complete reports and negative identities;
the current consumer is independently sealed. Shared defaults remain unchanged.
The old consumer's open suffix goal and subsequent native timeouts remain
unqualified histories. This reuse changes neither tool caps nor the identity
of any old result.

[Startup admission](../../../verification/docs/workstreams/startup-admission-batch9.md) separates three
exports. At `0f51b0d41dc85ebed61f0c580d06371ba5f26a47`, the actual emitted
decision/TLS body closes one Kani harness with three authored assertions/five
covers and two exact negatives, under two explicit catalog digest values.
The actual macro-generated native caller checks callback gating and publication
control with a fresh Store. Actual transformed wasm32/wasm64 wrappers pass
fourteen execution cases and four exact altered-bytecode controls using
controlled operational callees. None proves arbitrary catalog hashing, retained
reopen or a general Wasm semantics theorem.

The separate actual wasm64 upgrade witness qualifies at
`827398e0606b5e54435cf910426374ed77bc19e0`, SDK16: five fresh canonical builds,
five named checks and five named refusals, including populated KEEP, owner
conversion, publication and late-error rollback. Root independently reconsumed
all 166 final artifacts, each canonical manifest's 622 distinct file bindings,
source/command/compiler/dependency identities, the generated Wire host, pinned
actual PocketIC binary and separate launcher/ELF closure, isolated environment,
short owned state and diagnostic preflight. Independent peer source review
found no material blocker. The later host guards change no SDK, fixture or
formal decision body; earlier failed setup attempts remain unqualified.
This is a finite IC witness, not whole-runtime, arbitrary-migration or loader
verification. Its owned-process/state audit remains part of final cleanup.

## Final integration and cleanup

All ten reviewed workstreams are merged. At clean factory
`56efdb73` / SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, the complete
verification-tool suite passes **790 tests** in 362.068 seconds. Current
documentation checks pass: 1,830 local links in 292 Markdown files; research
indexes and whitespace checks also pass. The earlier interrupted/dirty-checkout
test attempts qualify nothing. One executor environment test was made hermetic;
no runtime or proof body changed for that integration repair.

Before cleanup, root verified all ten factory/SDK worktrees were clean, SDK16
was selected and every branch tip was merged. A fresh process audit covered
arguments, working directories, executables, selected environment, open files
and memory mappings; no process referenced an experiment or owned short state.
All inspected lease/lock files were unheld. Root then removed the ten completed
worktrees and merged branches, their generated evidence/private caches and both
owned short `/tmp` state parents. Main's generated test logs were also removed.
Installed shared verification tools and authored proof/test/report source remain.
Component notes describe custody at their historical closure; this paragraph
records the later cleanup. Original IDs and hashes remain historical identities,
not surviving evidence files or fresh results at a relocated path.

SDK and application runtime implementation are unchanged. The confirmed runtime
fix counter remains **2**, with no new runtime correction in this batch. No new
instruction/Wasm-size benchmark or whole-allocator/engine theorem is claimed.
No push or external application deployment was performed.
