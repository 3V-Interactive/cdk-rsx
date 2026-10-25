# Fresh ordinary-allocation admission

Baseline: `80b18c3033a065ad1305d2163fa5f6d3c4932197`, accepted ordinary run
`2026-10-17-114639`. **Rejected after measurement.** Independent source review and
128 native executions passed, but the ordinary one-trial screen
[`2026-10-17-140751`](../../../archive/benchmarks/results/2026-10-17-140751/merged/summary.csv)
showed 28 improvements, 206 regressions and 2,706 ties in both measured instruction
intervals across 2,940 cases. RTree population regressed 1.48–3.50%; the largest
body improvement was 0.868%. The Store change and canonical test copy are excluded
from the selected Round 8 composition. This overlay preserves the research only.

The [strict comparison](../../../archive/artifacts/2026-10-17-round8/admission/comparison/summary.json)
and [all 206 residuals](../../../archive/artifacts/2026-10-17-round8/admission/comparison/regressions.csv)
preserve the complete result. All 177,696 available committed memory fields tied;
324 were unavailable. These snapshots do not measure allocation traffic or
intra-call heap peaks. Candidate repetition was not established by this screen.

The candidate adds seven lines to `Write::allocate_initialized`. After complete
payload/header initialization and allocation-chain publication, it inserts the
fresh `(ResourceId, BlockId) -> (logical length, flags = 0)` fact into the existing
128-entry Write block cache. `alloc` delegates here. No new cache, format, API or
cross-message lifetime is introduced. Grouped allocations and private-slot
allocation remain unchanged; their allocator experiment is separate.

Subsequent checked publication or payload access can use the fact its constructor
just established. Every Write access still admits the current owning resource.
Free removes the exact entry before releasing its extent; group and pool control
promotion remove it before exposing the changed role. Retirement is rejected by
current descriptor admission. Cache eviction merely restores ordinary admission.

Initialization can already touch or dirty the same IC tracking region. Removing
an admission read does not imply an 80,000-instruction saving. An allocation that
is never read or published pays an additional cache insertion. Group/pool control
construction can insert and immediately remove the entry. The ordinary all-family
screen retained these mutation/population controls on both placements; the
measured tradeoff did not justify changing the shared allocation path.

`source-baseline.json` binds the source patch to its immutable base and overlay.
`tests-manifest.json` binds the four new focused tests. The source/test patches
remain unapplied research artifacts. Existing test support came from the
canonical test directory during the isolated native gate.

Native command in the pinned workspace environment:

```text
cargo test -p cdk-rsx-store --lib --test fresh_allocation_admission --test storage_access --test storage_invariants --test root_admission --test object_preflight --test placement --test group_allocation --test private_pool --test private_pool_batch
```

The new physical-request assertion should fail on the unchanged baseline because
fresh publication rereads its block admission. That is an optimization negative
control, not evidence of a baseline correctness defect. There is no production
instrumentation. The native trace proves request shape only; the actual ordinary
Wasms and unchanged IC catalog establish the unfavorable measured tradeoff.

The broader reasoning and the deferred scope-phase diagnostic are in
[`research/2026-10-17-round8-admission.md`](../../2026-10-17-collection-notes/2026-10-17-round8-admission.md).
