# Round 2: allocation, metadata and collection access

The control is commit `d8635bfe951e98561d0b25703155a030d6e7054d`, measured by
the accepted [005041 full suite](../../archive/benchmarks/reports/bench-2026-10-17-005041.md),
[comparison](../../archive/benchmarks/reports/bench-2026-10-17-005041-comparison.md) and
[IC qualification](../../archive/artifacts/2026-10-17-optimized-store/qualification.md).
The [baseline manifest](../../archive/artifacts/2026-10-17-round2/baseline.json) binds its source,
runner, compiler-input audit, 18 benchmark Wasms and repeated Map points.
Every new comparison must select this control explicitly; `234007` is an earlier
historical baseline, not the default for this round.
The baseline audit also [corrected two editorial document hashes](../../archive/benchmarks/reports/bench-2026-10-17-005041-comparison.md#exact-inputs);
raw measurements and execution/source/artifact identities were unchanged.

The accepted [014045 implementation](../../archive/benchmarks/reports/bench-2026-10-17-014045.md) combines four
changes: ordinary-read helper inlining, scalar-decoder inlining, Compact Read
admission facts and RTree private descendant access. Fresh
[qualification](../../archive/artifacts/2026-10-17-round2/qualification/qualification.md) and
[independent review](2026-10-17-round2-review.md) passed. Format 9 and stateless
sequence views stay in place. The [comparison](../../archive/benchmarks/reports/bench-2026-10-17-014045-comparison.md)
retains all residuals against `005041`; new collections belong to a separate,
later qualification. Exact patches, traces and numerical tables stay with their
frozen experiments.

## Priorities

The previous round improved complete method bodies broadly, while leaving
RTree paged-scan regressions, smaller NodeStore regressions and inner-operation
costs sometimes hidden by cheaper scope admission. Address those paths while
continuing to measure point insertion/search, allocation/free and sequence
access. A faster scope boundary does not establish a faster collection operation.

Keep concise scoped services, opaque module-owned memory and one persistent root.
Internal metadata, cache and allocator policies remain replaceable. Shared Store
improvements must also serve independent collection authors; avoid privileged
RTree/Map paths. Preserve changing-state authority, reference accounting, cursor
invalidation and IC rollback while removing work already justified by compiled
facts or a valid scoped proof. No legacy reader or second runtime is required.

## Investigation lanes

| Lane | Question to test | Required controls |
| --- | --- | --- |
| Allocator | Can common allocation/free paths avoid repeated metadata work or distant writes? | Both placements, refill/reuse, deletion, zeroing and final memory state. |
| Metadata cache | Can scoped admission/cache lookup become cheaper without losing invalidation or bounded memory? | Short operations and long traversals, warm/cold access, stale handles, mutation and reopen. |
| Ordinary-read code generation | Does the shape of shared checked-read helpers contribute to retained or stable hot-path cost? | Same requested bytes and authority checks; point operations and scans with unchanged fixtures. |
| RTree author API | Can spatial traversal reuse admitted private-node facts through the common collection-author interface? | Sparse windows, misses, full paged scans, mutation/rebalance and cursor lifetime. |
| Sequence access | Can indexed and batched reads reduce repeated metadata/page access? | Deque, HistoryRing and AppendLog; chunk boundaries, wrap/pruning, references and both backings. |
| Fresh profiling | Where does the accepted source actually spend instructions and touch backing regions? | Ordinary control, matched instrumented control, source/artifact identities and observer overhead. |
| Wasm runtime and Rust compilation | Which submitted Wasm costs can shared helpers expose to LLVM, given IC metering and Wasmtime/Cranelift behavior? | Read-only IC source research, exact final Wasm, separate native time/code size/metered instructions and matched PocketIC runs. |

These are investigation questions, not implemented guarantees. The previous
[decision record](2026-10-17-optimization-round.md) preserves rejected pooling,
all-backing fusion and no-Actor variants; none becomes production merely because
this round revisits a related hypothesis.

## Measured checkpoints

The screens below are standalone against `d8635bf`/`005041`; their gains are
not additive. API screens use one trial against three control trials. The
[review record](2026-10-17-round2-review.md) separates source approval, numerical
review and final acceptance. Dispositions below record the standalone screens;
all four shortlisted candidates are included in the qualified combination.

| Candidate and frozen evidence | Result | Disposition |
| --- | --- | --- |
| [Ordinary-read code generation](../../archive/artifacts/2026-10-17-round2/read-codegen/report.md): inline only `live_arena` and `decode_block` | 396 of 470 body and inner rows improve; 74 unchanged, none regress. All 228 memory comparisons unchanged. All 104 Map point rows improve in both intervals with three repeated trials; ordinary median savings remain small. | [Selected](../../archive/artifacts/2026-10-17-round2/combined/composition.json); standalone and combined qualification passed. |
| [RTree admitted descendants](../../archive/artifacts/2026-10-17-round2/rtree-access/report.md): common private author access after checked admission | 101 of 132 body and inner rows improve; 31 regress, at most 328 instructions (0.314% body / 1.761% inner). All 114 memory comparisons unchanged. At 100,000 entries, same-update scans using an in-memory cursor and 256-result pages improve about 75% retained / 71% stable, and population about 40% / 39%. | [Selected](../../archive/artifacts/2026-10-17-round2/combined/composition.json); standalone and combined qualification passed. |
| [Four inline cache entries](../../archive/artifacts/2026-10-17-round2/inline-four/report.md) | 235 of 892 body rows improve and 657 regress, although 801 inner rows improve. All 104 Map point bodies regress; all 418 population-memory comparisons are unchanged. Surrounding scope cost outweighs many inner gains. | [Rejected](../../archive/artifacts/2026-10-17-round2/inline-four/decision.json); independent evidence audit passed. No width tuning or speculative combination; Compact Read proceeds separately. |
| [Compact immutable allocation cache](../../archive/artifacts/2026-10-17-round2/compact-read/report.md): keep admitted length/flags, with the original single inline entry | 505 of 892 body rows improve, 310 unchanged and 77 regress; 509 inner rows improve. All 418 memory comparisons unchanged. Map points have 80 wins and 24 unchanged rows in both intervals. Some RTree pages improve about 23–25%; retained NodeStore scans regress about 0.71–2.06%. | [Selected](../../archive/artifacts/2026-10-17-round2/combined/composition.json); combined scan residuals are retained below. These savings cannot be added to RTree private-access savings. |
| [Default sequence-view windows](../../archive/artifacts/2026-10-17-round2/sequence-windows/report.md) | 24 of 588 body and inner rows improve and 564 regress; all 342 memory comparisons unchanged. At 100,000 entries, indexed batches improve about 3.9% retained / 22.6% stable, but ordinary single operations and mutations pay the view's overhead. | [Rejected](../../archive/artifacts/2026-10-17-round2/sequence-windows/decision.json); independent evidence audit passed. No default view or API change selected. |
| [Scalar decoder inlining](../../archive/artifacts/2026-10-17-round2/scalar-inline/report.md): inline safe `get64` | All 470 API body and inner rows improve; all 228 memory comparisons unchanged. All 104 Map point rows improve with three exact trials. Ordinary point operations save 304 instructions per body; gains remain small. | [Selected](../../archive/artifacts/2026-10-17-round2/combined/composition.json); standalone and combined qualification passed. |
| [Allocator predecessor stripes](../../archive/artifacts/2026-10-17-round2/allocator-stripes/report.md): experimental format 10 | 476 of 564 body and inner rows improve, mostly by two instructions; 88 regress. NodeStore 100,000-entry single removal improves about 17–18%, but 32 removals regress about 1.9% and 10,000-entry insertion about 17–19%. Large Map/Set/NodeStore cases add 1.75 MiB retained or 1.5 MiB stable-placement total committed capacity. | [Rejected](../../archive/artifacts/2026-10-17-round2/allocator-stripes/decision.json): narrow deletion gains do not justify the workload and reservation costs. Independent evidence audit passed; format 9 remains selected. |

RTree's decoded cursor frames each require admission before private access;
checking one frame never authorizes another pending frame from supplied bytes.
The transient proof is not serialized. Its public API, node format and result
budgets stay unchanged, and Map points were not rerun for this isolated patch.
The tables establish operation costs, not attribution of every saved instruction
to admission or IC mapping.

The rejected [sequence proposal](../2026-10-17-round2-sequence/README.md)
put a header and two lazy radix windows in every view. A future explicit batch-read
operation or cursor reuse may confine that cost to work that benefits; neither is
implemented or measured here. The rejected [format-10 allocator proposal](../2026-10-17-round2-allocator/README.md)
moved later-arena predecessor words beside buddy metadata. A favorable single-free
case did not generalize to batched deletion, insertion or memory reservation.
The accepted format-9 design remains unchanged. The
[allocation/cache research](2026-10-17-round2-allocation-ideas.md) is motivation,
not measured evidence.

The cache proposals' READMEs are hashed author inputs and retain their original
pre-measurement status. Adjacent [inline-four status](../2026-10-17-round2-cache/STATUS.md)
and [Compact Read status](../2026-10-17-round2-cache/compact-read/STATUS.md)
link the later evidence without changing those frozen inputs.

Independently reviewed [profiling of `d8635bf`](2026-10-17-round2-store-profiling.md) contains 117
samples with three repeated trials. The full RTree scan records 37,844 block-cache
evictions; the stable sequence batch rereads the same header 32 times. A bounded
NodeStore removal trace identifies four cold metadata regions that the allocator
candidate's geometry maps to two—a placement prediction, not measured savings.
Instrumentation adds 19.5–109.2% over prepared controls: counts, addresses and
gross attribution guide experiments but are not ordinary execution cost shares.
Full scans and removal batches have phase totals; bounded companion traces are
not the complete large-operation access trace. Ordinary candidate benchmarks
remain the performance evidence.

The dedicated [Wasm runtime investigation](2026-10-17-round2-wasm-runtime.md)
compares the read-only local IC checkout, pinned October source and actual
PocketIC binary. The exact replica revision inside PocketIC remains unknown.
Both inspected IC revisions disable Cranelift optimization; the accepted RSX
artifacts already contain SIMD and bulk-memory operations. Native speed, Wasm
size and metered instructions are separate outcomes. The only active experiment
from this lane in this round is [inlining the shared `get64` decoder](../2026-10-17-round2-scalar-inline/README.md),
now included in the qualified combination after small measured wins. Fixed-copy specialization and fat LTO remain future
proposals, not selected compiler changes.

## Evidence and selection

The [combined source manifest](../../archive/artifacts/2026-10-17-round2/combined/composition.json)
selects exactly the four read/access changes. Independent reconstruction verified
the [305 qualification inputs](../../archive/artifacts/2026-10-17-round2/qualification/source.json).
No allocator stripe, wider inline cache or sequence-view change is included.
The [combined full matrix](../../archive/benchmarks/reports/bench-2026-10-17-014045.md) is complete: 1,986 of
2,004 rows improve in both body and inner intervals, with 18 regressions in each.
All 6,012 samples repeat their counters exactly across three trials, and all 972
population-memory comparisons are unchanged. The
[matched Map point matrix](../../archive/artifacts/2026-10-17-round2/combined/points-comparison.json)
improves all 104 rows in both intervals, with 312 new samples and exact repeated
counters. Independent numerical and fresh IC qualification audits passed.

The selected implementation keeps Compact Read despite six retained NodeStore
scan regressions, up to 1.91%; the other twelve Map/Set residuals are below 0.16%
of method-body instructions. These are measured tradeoffs, not universal wins.
The final comparison preserves every body-or-inner residual. Standalone
candidate gains are not added together to explain the combined result.

The [qualification receipt](../../archive/artifacts/2026-10-17-round2/qualification/qualification.md)
records 982 passing native executions across overlapping configurations, three
unchanged ignored documentation examples, build-time contracts and 13 freshly
executed application/low-level Wasms. The
[execution provenance](../../archive/artifacts/2026-10-17-round2/qualification/execution-provenance.json)
binds 305 source inputs, matching 294-input build guards and 51 artifact/metadata
hashes. IC checks cover root conversion across three execution rounds, queued
updates, rollback, SDK cached-Store growth/query discard and sparse addresses
above 4 GiB. These checks qualify the selected optimization source, not the later
new-collection work or arbitrary future collection implementations.

Measurement owns the build/run queue and [screen profiles](../../archive/artifacts/2026-10-17-round2/profiles.json).
Freeze each source variant and state whether it is standalone or cumulative.
Run focused correctness checks, then complete selected collection/placement/size
cohorts with unchanged oracles. Exploratory screens use one trial; final combined
selection needs the full three-trial matrix and fresh application, upgrade and
rollback qualification. Keep all body-or-inner regressions visible rather than
reporting only an aggregate win count. Report allocated bytes, committed capacity
and temporary/traffic measurements separately; unchanged final memory does not
prove unchanged allocation traffic or peak usage.

Read-labelled API cases use immutable Store access inside update `api_measure`.
They are update-execution read costs, not actual query costs. Body includes scope
entry/exit; inner excludes it. Neither includes Candid transport, host oracles or
the complete IC execution charge. Keep single operations, batches and bounded
multi-message totals distinct.

The continuing [IC cost model](2026-10-17-ic-memory-cost-model.md) reviews physical
access order, 4-KiB backing pages, 64-KiB tracking regions and source/binary limits.
Earlier [corrected profiles](2026-10-17-current-store-profiling.md) guide questions
but do not attribute costs in the changed `d8635bf` implementation. Fresh traces
must preserve the corrected collector discipline and disclose instrumentation
effects. Source observations and modeled region overlap remain hypotheses until
matched IC measurements support them.

Current design documents describe this selected, qualified implementation.
Rejected variants remain isolated evidence; benchmark figures stay in research
and benchmark reports.
