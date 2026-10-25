# Selected cache and pooled-result runtime: coarse IC attribution

The refreshed short diagnostic completes exact work with all tails and errors
zero on selected main `8b239b71`. It uses the qualified 58-phase profiler unchanged,
with 28 previous hooks plus nine NativeMap/IndirectMap boundaries. All 566 frozen
inputs remain unchanged through the fresh parallel canonical build and run.
The [receipt](qualification/selected-coarse-short-ic-2026-10-19/receipt.json) and
[replay audit](qualification/selected-coarse-short-ic-2026-10-19/audit.py) preserve
source, patches, canonical artifacts, callback coverage and raw measurements.

| Disjoint category | Span invocations | Exclusive share of instrumented total |
| --- | ---: | ---: |
| NativeMap / slot / index writes | 626,536 | 11.65% |
| NativeMap / slot / index reads | 1,179,484 | 9.88% |
| Ownership release | 84,120 | 7.67% |
| Metadata reads | 8,501,322 | 6.68% |
| Ownership retain | 91,680 | 5.76% |
| Allocation | 304,259 | 5.68% |
| Reclamation | 153,245 | 3.62% |
| Module projection | 1,616,754 | 3.60% |
| Resource creation | 72,600 | 3.03% |
| Cell get | 575,012 | 2.81% |
| Queue write / read | 230,490 / 390,353 | 2.61% / 2.48% |
| Disposal finalization | 153,245 | 1.79% |
| Cell set | 138,976 | 0.56% |

The expanded Map categories cover low-level NativeMap `get/range/put/replace/remove`
and IndirectMap `get/range/assign/remove`, including Native lift/lower and arena
slot work, plus nested underlying Map sessions. Same-category nesting uses the
existing disjoint exclusive accounting. Counts are spans, not logical operations.
Their percentages are not comparable to the earlier index-session-only row.
The metadata row includes public projections/cache hits, not just backend reads.
Inclusive values overlap and must not be added to the exclusive table.

The complete-entry total is **94,439,689,223 instructions**, against the saved
runtime-equivalent `d117` whole-only control's 82,209,534,985: **14.8768% diagnostic
overhead**. Probe/code-generation and scheduling effects are included: the run
takes 20 rather than 18 feed-plus-drain rounds and 488 rather than 470 batches.
p50/p95/maximum admission-to-completion latency is 7.8/9.6/10.8 seconds against
5.4/7.8/9.6. There is no fixed subtraction or claim of unbiased category costs.
The selected control differs from main only in a test-only cache fixture.

The disjoint sum is 67,863,263,326 instructions; **28.14% remains unassigned**.
Expected unprobed paths include generic Candid argument/reply/call encoding,
generated entry wrappers, root acquisition/binding, executor/future machinery,
timers and scheduler/transport orchestration, workflow dispatch/handlers and
Rechain reducer/canonical block work. Child Store spans cover their own nested
parts, not each whole enclosing operation. Gaps, outer memory-tracking charges
and probe bookkeeping also remain. This is an inventory, not an allocation of
the remainder among those paths. Zero SDK/scheduler/workflow rows mean no hooks
were installed there, not that those paths are free.

All 16 before/after stacks have depth and overflow zero. Work remains 1,920
workflows, 59,400 visits, 20,280 attempts, 18,000 logical deliveries, 2,760 permanent
blocks and 36,000 frames; all callback pairs close and all 512 sampled canonical
checks pass. No span crosses await; query suspension starts before argument
decode. Build wall time is **150.197 s**, separately from **11.898 s** measured
IC execution. Both exclusive targets were released before the diagnostic run.
No full-heavy diagnostic was run, and no e210/compact/wire candidate is included.

The earlier [phase-four coarse profile](phase4-coarse-profile-2026-10-19.md) and
historical full fine profile are earlier sources with different boundaries.
They remain useful history rather than current shares. A read-only survey found
named helpers in the final artifact but no standalone named `reclaim_units`,
`retain_resource` or `load_outcome`; generic binary function spans would miss
inlined work and require new recursive/return-path instrumentation. Reusing the
existing source probe engine was the smaller complete diagnostic change.
