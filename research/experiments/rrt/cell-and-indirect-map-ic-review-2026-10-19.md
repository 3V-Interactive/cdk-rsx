# Cell and IndirectMap IC cost review, 19 October 2026

Neither frozen candidate has a source-review blocker for its next mechanism
screen. Engine adaptation and IC lifecycle gates remain separate. Both remain
isolated from adopted phase four; neither review establishes a performance win.

## Frozen source facts

**Cell: `2325730660cc2992ce0a5a8833ddd58a53f1a828`.** Relative to phase-four
`3a2c1606`, five crate files change: Cell, typed Store reads, migration/benchmark
forwarding and focused tests. The
new `with_retained_value_root` uses the same Read/Write descriptor, kind, schema,
retained placement, current BlockId, allocation and flags checks as
`with_retained_root`. It then lends the checked root range from the retained
region instead of requesting a control-cache payload snapshot.

The old path caches roots of at most 4,096 bytes in an `Rc<[u8]>`: cold access
allocates/copies the snapshot; warm access searches the cache and clones the Rc.
Mutation refreshes overlapping cached copies after its exclusive loan ends.
The candidate avoids creating Cell payload entries but still refreshes any
snapshot created by another authorized observer. It preserves old immutable Rc
snapshots, ordinary revision publication, reference reconciliation and IC
rollback. `T::Slot::read`, Native lift/lower and all required child access remain.
The direct region borrow does not eliminate Slot materialization.

The author reports six focused authority/coherence/Cell cases, wrapper checks
and a 336-process native screen passing. Its 1,632-byte edit gains of 14–28% are
host timings. The earlier
[extra-admission direct-block variant](native-cell-cache-2026-10-19.md) is rejected
and must not be substituted for this candidate.

**IndirectMap: `b0cf7ebdc773a54bcd40584cfdf76c446ba0ce28`.** The primitive owns a
compact `Map<K,u64>` index and all fixed private V slots under one resource. The
private tree helpers admit the actual IndirectMap kind/schema/rank, including
V's complete reference graph; they do not admit it as a scalar-address map.
Existing Map's contract and behavior remain unchanged.

Private addresses come only from the current admitted index and cannot survive
free/reuse. Insert reconciles V's exact alias multiset positive-before-negative,
writes a fully initialized private slot before publishing its link, then updates
revision from the current descriptor. Custom writers may leave initialized
padding alone. Remove releases V's references before freeing its slot. Container
retirement uses existing bounded aggregate graph/block/pool work.

Keys must be reference-free and V must fit the compiled private-slot bound;
values have no independent identity. All 551 Collections checks in 87 groups
pass with a 484-input guard; the independent SDK reviewer reports no blocker.
This is native evidence. All 12 modeled complete host sequences improve, while
singleton Node scalar edits regress 8–12% and allocate 768 extra bytes.

Exact source hashes and review/evidence locations are in the accompanying
[source receipt](qualification/cell-and-indirect-map-ic-review-2026-10-19.json).

## IC cost facts and hypotheses

The [pinned PocketIC 16 instrumentation source](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/embedders/src/wasm_utils/instrumentation.rs)
assigns bulk `memory.copy` a static cost of 100 plus its dynamic length; ordinary
Wasm64 scalar loads/stores cost two. Generated code can use scalar operations,
bulk copies or calls, so a native copied-byte counter is not an instruction
counter. The existing [whole-entry observer scope](instruction-profile/review.md)
and callback accounting remain the measurement boundary; this review does not
requalify the PocketIC release or convert cycles to instructions.

The historical [fine profile](instruction-profile/2026-10-18/detail-8-receipt.json)
attributes 10.82% of its 1.657-trillion total to 13.64 million Cell gets. Slot-size
units sum to 2.621 GB. One bulk copy per such slot would contribute a dynamic
length charge of 0.158% of that total: an illustration, not measured copies,
savings or a bound. Phase four changed representation; this is not its profile.

**Cell hypothesis:** savings can come from removed cache traversal, Rc work,
heap allocation and payload refresh, and from reduced pressure on the shared
control cache. Direct reads still load the value. Compiler lowering, cache
warmth, admission and Native operations can dominate the result.

**IndirectMap hypothesis:** removing a resource per private head can remove its
descriptor, map-to-Cell ownership edge, admission and later reclamation work.
V's child references still need exact accounting. Aggregating them under one
owner changes graph degree and multiplicity; a setter may repeat a key lookup
where a captured Cell previously supplied its identity. Whole V copies and
Native lift/lower remain. Host allocation savings alone do not quantify IC cost.

## Selection boundary

The Cell short screen excludes singleton-edge changes. Keep the exact 1,920-workflow
workload, limits, admission, timing, callbacks and drain. Compare complete-entry
instructions, batches, latency and work/tails separately. Equal rounds with fewer
instructions do not establish greater capacity. A provisional screen does not
replace canonical builds or lifecycle gates.

Before Takt adopts indirect heads, audit every Node/Execution owner and captured
Cell identity, including synchronous continuations and callbacks. Preserve the
complete generic head-size and Data/Error fallback bounds, publication elision,
and prevent an old operation from recreating a removed head. Keep Native
lift/lower inside scoped adapters. Actual IC tests
must then cover owning aliases, detach/reattach and stale access, late-trap
rollback, KEEP/contract rejection and bounded reclamation. Run full heavy gates
only after the engine screen selects a candidate. The adopted [phase-four
result](phase4-ic-results-2026-10-19/README.md) and unmet twofold target remain unchanged.

## Subsequent Cell screen result

The [Cell IC screen](native-cell-root-ic-screen-2026-10-19.md) rejects the change
as a standalone throughput improvement. Short complete-entry instructions fall
3.9123%, but ordinary and observed feed-plus-drain rounds rise from 20 to 25.
The tail includes unfinished workflows. An authorized full-eight ordinary run
also regresses, from 217 to 225 rounds, with worse latency and exact work/zero
tails. Its 4.5142% lower cycle debit is not a full instruction measurement.
No additional canonical, observer or lifecycle gate follows from that result.

Near-budget continuation entries fall from 175 to 164 in the short observer,
while timer-executor entries rise from 28 to 44. This describes composition;
it does not isolate getter costs or prove the wake/packing cause. The native
author's final evidence also distinguishes 336 measured processes from a
separate 24-process exact-freeze sanity run. Refreshed [coarse phase-four
attribution](phase4-coarse-profile-2026-10-19.md) is now archived, without this
candidate; its hooks and workload differ from the historical fine profile.
