# Optimization round: shared access, allocation and bounded collection work

This round starts from commit `acbb2d7`, the qualified format-9 implementation
measured by the [23:40 full suite](../../archive/benchmarks/reports/bench-2026-10-16-234007.md) and its
[comparison](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md). Those are the control,
not measurements of the candidates below. The previous pass improved most
workloads but left expensive allocation, structural deletion, bounded clearing
and some stable batched reads. This record tracks decisions; detailed traces,
tables and source provenance belong with each experiment.

The [selected composition](../../archive/artifacts/2026-10-17-optimized-store/composition.json)
passed combined qualification and is accepted: allocator handoff, cached SDK
Store, Actor admission proof, packed branches with prefix clear, derived sequence
endpoints and stable-only fused reads. The [full report](../../archive/benchmarks/reports/bench-2026-10-17-005041.md)
and [comparison](../../archive/benchmarks/reports/bench-2026-10-17-005041-comparison.md) use `234007` as control.
Pooled leaves, original all-backing fusion and the no-Actor variant are excluded.
Acceptance preserves the measured tradeoffs below; it is not a universal speedup.

## Candidate matrix

| Candidate | Hypothesis | Important tradeoff or proof | Status |
| --- | --- | --- | --- |
| Allocation-group handoff | Remove a repeated free-head search and directly split a freshly detached refill extent instead of pushing/popping it. | Preserve allocation addresses, accounting, zeroing and liveness. | Accepted in combined source |
| Fused cold checked reads | Read an allocation header and bounded payload together, avoiding overlapping stable reads. | Exact authority/extent checks still precede the decoder; rejected input may still copy a bounded private window. | Stable-only revision accepted |
| Packed branch rebalance | Edit fixed-width branches as encoded buffers using range copies; keep the existing variable-key path. | Same format and tree algorithm; changed branch bytes still publish. | Accepted in combined source |
| Pooled split-right Map leaves | Put eligible right-side leaves in existing Store pool slots; keep roots, leftmost leaves and branches ordinary. | Pool control/bitmap writes and changed placement can offset packing savings. | Rejected for this round |
| Bounded prefix clear | Remove several entries from one leaf before rewriting it and repairing the tree. | Keep the caller's limit, release every reference occurrence and preserve rebalance invariants. | Accepted in combined source |
| Cached SDK Store | Retain the existing Store and bounded metadata-location caches between calls, checking it out under an exclusive lease per scope. | Retains transient footprint; must preserve query discard, rollback, async leases and startup reset. | Accepted after SDK lifecycle qualification |
| Actor admission proof | Reuse the catalog revision established at binding while still admitting its current resource identity on every call. | A changed revision requires the full check; migration, stale-root and foreign-Store cases must reject. | Accepted after no-Actor comparison |
| Derived sequence tail position | Derive the tail position from the first slot and live length, avoiding a header write for nonstructural tail push/pop. | Front changes, structural changes and full-ring overwrite still publish their header; all shared sequence variants must agree. | Accepted in combined source |

The [prefix-clear prototype](../2026-10-17-prefix-clear/README.md)
keeps ordinary deletion/rebalance. It removes at most
`leaf_count - leaf_min + 1` entries per non-root leaf descent, so existing
single-deficit repair remains valid; a root leaf can consume the remaining
bounded prefix. It still visits each removed reference ledger. This is neither
an unbounded reset nor a reference-free special case.
It reduces repeated descents and leaf publication, not the number of required
merges; packed branch work may be complementary. Ordinary removal and endpoint
operations need regression controls even when their source behavior is unchanged.

Frozen variants start with the [allocator handoff](../2026-10-17-allocator/README.md)
and [cached SDK Store patch](../2026-10-17-shared-access/cached-host.patch).
The latter moves the existing Store into/out of transient TLS, returning it at
scope end before releasing the exclusive lease and clearing it on binary startup. It adds no persisted
state or payload cache; root, catalog, revision and bounds checks remain. These
source-level properties do not establish its lifecycle correctness or speed.
The separate [actor-admission patch](../2026-10-17-shared-access/actor-admission.patch)
keeps one transient revision from a fully validated bind. An unchanged admitted
catalog skips its allocation-header and payload reads; a changed revision takes
the existing full check. The proof lasts until a new binding is constructed;
it adds no persistent field.
The [Map pool candidate](../2026-10-17-map-pool/README.md) relies on
split-right, merge-left and collapse-child-zero rules to preserve ordinary root
allocation without extra indirection. Its private links add a slot tag within
their existing width; root ownership and reference accounting remain unchanged.
The [metadata candidate](../2026-10-17-metadata/README.md) keeps current
geometry: initial authority, ordinary owner/index data and the first descriptor
already share a tracking region. It instead fuses a cold checked header/payload
read when the maximum payload is at most 3,968 bytes. Only the validated actual
payload reaches the decoder; an invalid layout may copy at most 4,032 bytes
into private scratch before rejection. Buffer capacity may be larger. This is a shared read-path change, not a Map-only API.
The original all-backing variant is not selected unchanged. The implementation
dispatches stable allocations to fusion and keeps retained allocations on their
ordinary admission path; the revised source passed the combined gate. Shared
header decoding remains refactored, so retained instruction identity was never
promised by that dispatch choice.
The [sequence-header candidate](../2026-10-17-sequence-header/README.md)
shrinks its control from 64 to 56 bytes and changes its schema identity. It
removes persisted tail-end state while retaining the existing local mutation
logic; this is a collection-engine change shared by Deque, Queue, HistoryRing
and AppendLog.

## Evidence plan

The [baseline manifest](../../archive/artifacts/2026-10-17-performance-candidates/baseline.json)
binds the control commit, API/point results and qualification hashes. The
[paper review](2026-10-17-storage-papers.md) motivates pool locality, packed branch
edits and separate key arrays; native cache/SSD results do not predict IC costs.
The current private pool holds only one large branch per backing, so pool
adoption must be measured rather than assumed cheaper. IC rollback already
supplies the failure boundary; persistent-memory logs and fences are not needed.
The [IC cost model](2026-10-17-ic-memory-cost-model.md) distinguishes 64-KiB
tracking regions, 4-KiB backing pages and Wasm growth pages. Earlier accesses can
change the stable-read path, so fewer bytes alone do not predict lower cost.
Its source and binary-evidence limits are stated separately.

The [corrected current-source profile](2026-10-17-current-store-profiling.md)
passed independent source and numeric review. It finds a real split in the
NodeStore 10,000-entry insertion fixture, remote allocator-list writes during
100,000-entry removal, and repeated expensive stable-page reads in sequences.
These results guide placement and batching while preserving ownership proofs.
Ordinary controls, prewarmed collector
controls and gross profiles remain distinct. Instrumented shares are not shares
of the uninstrumented cost without a matched perturbation analysis.
Review found a collector mutable-state reborrow during output allocation in
the initial current-source run and the earlier instrumented profiler. The safe
current-source rerun supersedes only the former; the historical attribution
still requires corrected reproduction. Ordinary controls and the
accepted production benchmarks are unaffected. The [review record](2026-10-17-optimization-review.md#historical-diagnostic-collector-qualification)
tracks the exact scope. No rejected profile findings are promoted here.

Each candidate needs a frozen source variant, reproducible control and targeted
correctness checks before its PocketIC comparison. Measurement owns builds and
execution so candidates do not silently share mismatched artifacts. Accepted
combinations need the full API matrix and fresh application/upgrade/rollback
qualification, not only a favorable point probe. Report instruction intervals,
allocation and committed capacity separately, including remaining regressions.
Read-labelled API cases use an immutable Store scope inside the update endpoint
`api_measure`. They measure read operations during update execution, not actual
nonreplicated queries. Historical controls use the same boundary. Method-body
and inner counters exclude transport and post-return work; the round's primary
comparison is against the qualified `234007` control.

The application model remains one root, opaque module-owned memory and scoped
service access. Internal layouts and policies may change. Shared improvements
must remain available through the public collection-author interface; no Map-only
privilege, compatibility path, local undo journal or application boilerplate is
introduced merely to preserve a prototype implementation.

## Decisions

| Exact variant | Evidence | Decision |
| --- | --- | --- |
| [Standalone allocator handoff](../../archive/artifacts/2026-10-17-performance-candidates/allocator-handoff/candidate.json) | [Screen and point tables](../../archive/artifacts/2026-10-17-performance-candidates/allocator-handoff/report.md): 80 improved, 6 small constructor regressions, 462 unchanged API rows. Three-trial Map points: 8 improved, 96 unchanged rows. | Accepted as a small shared cleanup in the qualified combination. |
| [Standalone cached SDK Store](../../archive/artifacts/2026-10-17-performance-candidates/cached-store/candidate.json) | [Screen and point tables](../../archive/artifacts/2026-10-17-performance-candidates/cached-store/report.md): all 758 body rows improve, inner intervals and memory unchanged. Three-trial Map points also improve. | Accepted after actual SDK growth, rollback, query-discard and upgrade qualification. |
| [Cached SDK + Actor proof](../../archive/artifacts/2026-10-17-performance-candidates/cached-store-admission/candidate.json), increment over SDK-only | [Incremental tables](../../archive/artifacts/2026-10-17-performance-candidates/cached-store-admission/report.md): 19 of 548 rows regress against SDK-only, including NodeStore cases up to 2.17%. Incremental Map points all improve. | Accepted in the final combination after the no-Actor comparison; SDK-only remains an experimental control. |
| [Standalone prefix clear](../../archive/artifacts/2026-10-17-performance-candidates/prefix-clear/candidate.json) | [Screen and point tables](../../archive/artifacts/2026-10-17-performance-candidates/prefix-clear/report.md): 26 improved, 260 unchanged, 18 regressed rows; worst regression 0.214%. Full 100,000-entry clear improves 24–30% with the same 98 bounded calls. Map points all unchanged. | Accepted in the fully qualified combination. |
| [Standalone packed branches](../../archive/artifacts/2026-10-17-performance-candidates/packed-branches/candidate.json) | [Screen and point tables](../../archive/artifacts/2026-10-17-performance-candidates/packed-branches/report.md): 234 improved, 304 unchanged, 10 small regressed body rows. NodeStore 10,000-entry insertion improves about 10–12%; 100,000-entry 32-removal batches about 31–32%. Map lookup/miss points unchanged. | Accepted in the fully qualified combination. |
| [Standalone pooled leaves](../../archive/artifacts/2026-10-17-performance-candidates/pooled-leaves/candidate.json) | [Screen and point tables](../../archive/artifacts/2026-10-17-performance-candidates/pooled-leaves/report.md): the 100,000-entry Map saves 915,200 allocated bytes and 1 MiB committed capacity, but material append/read cases regress about 20–29%; stable NodeStore insertion regresses about 14%. | [Rejected on performance](../../archive/artifacts/2026-10-17-performance-candidates/pooled-leaves/decision.json), despite passing native checks and result oracles. Final Map combination retains ordinary allocations. |
| [Standalone all-backing fused read](../../archive/artifacts/2026-10-17-performance-candidates/fused-read/candidate.json) | [Screen and point tables](../../archive/artifacts/2026-10-17-performance-candidates/fused-read/report.md): stable point/window gains coexist with about 5–6% stable RTree paged-scan regressions. RTree's minimum and maximum payload bounds are equal, so over-reading does not explain that regression. | [Revise to stable-only dispatch](../../archive/artifacts/2026-10-17-performance-candidates/fused-read/decision.json); preserve this original evidence and identify the changed source separately in the combined gate. |
| [Standalone derived sequence tail](../../archive/artifacts/2026-10-17-performance-candidates/sequence-header/candidate.json) | [Screen tables](../../archive/artifacts/2026-10-17-performance-candidates/sequence-header/report.md): 492 improved, 96 unchanged, no body or inner regressions across 588 rows; all 342 memory comparisons unchanged. Stable 100,000-entry tail push/pop and log append improve about 16–23%. | Accepted after focused and combined qualification; this standalone screen did not rerun Map points. |

The allocator [mechanism check](../2026-10-17-allocator/RESULTS.md)
reproduces the expected backend-call savings in both placements. All screened
before/after and per-step memory snapshots match the control; measured instruction
changes are small, not evidence that an IC tracking-region charge disappeared.

These API screens use one trial; the separate Map point cohorts use three.
Individual gains cannot be added to predict a combined result.
Screening is not the full suite, and a one-trial screen establishes no repetition
claim. The stable-only refinement has a distinct [source record](../2026-10-17-metadata/stable-only/README.md);
its exact patch is frozen in the combined manifest, rather than inheriting the
original variant's measured results. The full 54-cohort run `2026-10-17-005041`
and fresh lifecycle qualification passed independent final checks. The cancelled
`004522` partial run is not a final result: one obsolete tree-access test assertion was corrected and qualification
refrozen. Production source, the 18 benchmark Wasms and point-runner inputs were
unchanged, with that lineage recorded by measurement.

The combined `005041` [full matrix](../../archive/benchmarks/reports/bench-2026-10-17-005041.md) completed
6,012 samples, with [1,948 improved and 56 regressed body rows](../../archive/artifacts/2026-10-17-optimized-store/comparison/api-comparison.json)
against `234007`. Body regressions are confined to RTree and NodeStore; stable
RTree full paged traversal is a material tradeoff: larger-page 100,000-entry
scans regress about 4.65–5.91% retained and 8.23–8.56% stable. The largest
NodeStore body regression is 2.69%; the other ten are at most 1.48%. Inner counters
improve in 1,683 rows and regress in 321, including 265 masked by body-level admission
savings. All 972 population-memory comparisons are unchanged; this does not
measure allocation traffic or intra-call peaks.

The [independent review](2026-10-17-optimization-review.md#combined-qualification-and-broad-performance-review)
confirms source/artifact provenance and fresh native/IC lifecycle qualification.
The [no-Actor screen](../../archive/artifacts/2026-10-17-performance-candidates/no-actor/report.md)
improved 32 of 106 body rows and worsened 74 against the qualified combination.
Its scan improvement was only about 0.6–2.8%, while point/sparse controls worsened.
That variant was [rejected](../../archive/artifacts/2026-10-17-performance-candidates/no-actor/decision.json); [restoration](../../archive/artifacts/2026-10-17-performance-candidates/no-actor/restoration.json)
identifies the restored qualified source and artifacts. The comparison does not
establish the precise cause of the remaining scan costs. Read cases retain the
update-execution boundary described above.

The separate [100,000-entry Map point comparison](../../archive/artifacts/2026-10-17-optimized-store/points-comparison.json)
contains 104 improved body rows over 312 exactly repeated samples. Three stable
predicate-find inner intervals regress slightly; body and inner claims are kept
separate. The full report's complete regression tables, not a sum of standalone
gains, describe the accepted implementation.
