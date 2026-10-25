# Simulation audit and next qualification target

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](hybrid/README.md).

The fresh reviews preserve the compact-metadata finding but reject choosing a
production allocator from the first study. They found ranking-changing workload
assumptions, a missing simpler baseline, a live-overlap validation gap and a
memory-reporting omission. No new 64 KiB A/D-union arithmetic defect was found.
All figures here are **modeled heap page surcharges**, not complete IC
instructions or measured RRT throughput. Production Store remains unchanged.

## What changes the decision

| Finding | Evidence | Consequence |
| --- | --- | --- |
| Missing shared small-segment baseline | Mixed: sequential segments 114.08M, compact-backed 117.44M, dense 149.36M; other arena offsets reverse the first two. | Keep the simpler allocator as a control. Explicit 64 KiB backing containers are not necessary to share a charge. |
| Collapsed workflow branch graph | Twelve branches with an assumed 1 KiB live record each: compact 478.00M, dense 449.84M. | Model branch count, lifetime and indexes. These bracketed sizes are not measured Rust layouts. |
| Large maps tested separately from mixed traffic | At 50,000 business records per canister, mixed compact 195.60M versus dense 195.36M. | The small mixed case's 21.4% advantage does not extrapolate to large business state. |
| Total score hides phases | Cleanup contributes 2.56M of the 3.36M large-case compact/dense gap; reducer turns differ by 0.62%. | Report ingress, turns, transport, callbacks and cleanup separately. |
| Geometry, offsets and seed sensitivity | An 8 KiB candidate improves mixed surcharge by 7.22% but worsens other cases; sequential/dense reducer rankings vary by seed. | Tune on discovery traces and evaluate fixed candidates on held-out settings. Do not combine best rows into an unmeasured hybrid. |
| Fixed metadata capacity | Compact fails at 75,000 records in one canister with a 128 KiB directory; a larger directory restores the run. | Capacity failures are results. Growth and fallback mechanisms must be explicit and charged. |
| Missing source paths and lifecycle separation | Direct logical workflow lookup omits actual execution/node maps; scratch and retained-like state share one modeled allocator. | Restore these before selecting a Store design. Do not add arbitrary constant fees as a substitute. |

The [experiment review](reviews/experiment-audit.md) records 175 rows, including
three explicit capacity failures. The [workload review](reviews/workload-audit.md)
records the graph, population and boundary sensitivities. They identify changes
to simulation assumptions, not production RRT defects.

The strongest causal result still holds: moving allocation summaries into a
compact bank changes neither payload addresses nor fit-probe counts, yet reduces
the selected large trace from 326.64M to 85.92M. It proves that scattered allocator
metadata can be expensive under this model. It does not prove that its backing
geometry is the best available design.

## Assurance and baseline corrections

The [physical audit](reviews/physical-audit.md) injected a faulty allocator that
returned a live slot twice and freed both objects before the end. Final-only
overlap checks accepted it. The simulator now checks live ranges, segment
containment and allocation/free consistency continuously using independent host
indexes. These are validation operations in Python, not proposed runtime checks
or simulated IC instructions. Final logical digests alone cannot establish
physical safety.

Free-list links inside reusable slot headers were absent from metadata-residency
metrics. New counters expose live free-link records, an explicitly assumed
eight-byte link, its existing 16-byte header extent and reusable slot capacity.
These categories overlap; they add no reservation and do not make the slots
unavailable for reuse. Historical A/D totals were not missing those accesses.

The official `shared-segmented` control uses the same small size classes and
paid controls as the reviewed experiment: shared sequential 4/16/64 KiB segments,
8-byte alignment, no collection hash and no explicit packed-backing layer.
New checks and selected replays are recorded in
[audit-fixes](audit-fixes/README.md). The original
[158-row packet](results/README.md) stays frozen; source receipts describe the
code used for each experiment, not whichever model is currently checked out.

That correction suite passed 46 tests. Fifteen selected replays preserve all prior
cost, placement and memory fields for ten existing controls and reproduce five
independently audited segmented-baseline cases. Continuous validation increases
Python replay time by about 9.4% in a three-sample mixed-case check; this is host
research overhead, with no change to modeled IC page cost.

The subsequent [IC conformance review](ic-conformance/README.md) explicitly tests
fresh call/callback tracking and rejects unsupported trace annotations and
ambiguous canister IDs. Its suite has 49 tests. These corrections affect research
validation and reporting, not the modeled valid heap costs or production Store.

## Main application target: several large ledger B+trees

The user's target is multiple ledger-like B+trees with 2–4 GiB of live heap state.
Use 2–4 GiB aggregate per canister initially, with a sweep of individual-map
sizes and counts. Keep ordinary root/module composition and small workflow and
transport state around them. Distinguish logical payload bytes, actual node/value
allocation, reusable capacity and Wasm high-water memory.

The present explicit-object model and fixed metadata tables cannot qualify that
scale. In particular, 512 compact backing rows cover only 32 MiB of small-object
backing per canister. Increasing the number without modeling the lookup/growth
mechanism would conceal the very cost being optimized.

A practical next model can represent populated cold slabs and B+tree levels
implicitly, while materializing touched objects and allocation/churn exceptions.
It must preserve their physical addresses, occupancy, allocator descriptors and
routing paths; the cold population cannot become free metadata or one opaque
blob. First compare this representation with the explicit model at smaller
sizes. State population-order and tree-fill assumptions, then vary them.

Qualification should include:

- Transfers and multi-map commits with several reads/writes in one execution;
  also batches of independent operations with the same call boundary.
- Whole-map uniform, hot-account, nearby-key and changing hot-set access.
- Narrow balance updates, new-key inserts, splits, deletes and steady churn.
- Different key/value sizes, node occupancy and multiple-map size distributions.
- Shared upper routing nodes, separate leaves/values and actual index/ownership
  controls; count their joint region union, not additive per-component fees.
- Sustained growth through directory boundaries, incremental population and
  realistic live/retired overlap, alongside workflow fanout and delayed replies.

## Order of follow-up

1. Preserve the fixed-trace metadata ablation and all three strong controls:
   dense, shared sequential segments and compact-backed segments.
2. Restore hard lifecycle arenas and actual workflow/index multiplicities, inline
   prefixes and canister-local cleanup boundaries. Add authority and owning-edge
   traffic with real fast paths. Change one assumption at a time.
3. Add scalable, paid metadata geometry and the populated large-map model above.
   Freeze candidate parameters before held-out offsets, histories and key traces.
4. Only then compare policy-specific availability indexes or placement hints.
   Treat scheduling feedback and moving maintenance as separate experiments.

For moving maintenance, the current logical-ID dictionary cannot repair pointers
for free. Use explicit physical references and paid repairs, or paid indirection;
include victim selection, source/destination traffic, progress, simultaneous old
and new capacity, mutation coordination and all maintenance executions. Compare
total future cost over a finite horizon. Denser memory and better co-access
locality are separate objectives. See the
[Store maintenance review](reviews/maintenance-audit.md) and
[IC review](reviews/ic-bias-audit.md).

The independent IC source recheck is recorded in
[heap charging](../page-profiling/heap-charge-recheck.md) and
[stable charging](../page-profiling/stable-charge-recheck.md). Keep stable-memory
helper behavior separate from the heap model; a repeated stable read is not
necessarily free of a new native-mapping charge.
