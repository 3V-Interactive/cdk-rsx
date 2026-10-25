# Round 8: reuse fresh allocation authority

Baseline `80b18c3033a065ad1305d2163fa5f6d3c4932197` includes the accepted Round 7
composition, measured as `2026-10-17-114639`. The isolated candidate is under
[`experiments/2026-10-17-round8/admission`](../2026-10-17-round8/admission).
**Rejected after measurement.** Its constructor authority proof passed review and
128 native executions, but the instruction tradeoff was unfavorable. The Store
change and canonical test copy are excluded from the selected Round 8 composition;
the isolated patches and evidence remain research artifacts. No successor variant
is proposed in this round.

## Measured outcome

The ordinary screen [`2026-10-17-140751`](../../archive/benchmarks/results/2026-10-17-140751/merged/summary.csv)
covered all 13 families, three sizes and both placements: 2,940 candidate cases,
one trial each against the three-trial accepted baseline. Both body and inner
intervals had 28 improvements, 206 regressions and 2,706 ties. RTree population
regressed 1.48–3.50% across the six size/placement cohorts. The largest body gain
was stable RadixMap population at 100 records: 2,966,851 to 2,941,099 instructions,
a 0.868% improvement.

All 177,696 available committed memory fields tied; 324 were unavailable. These
fields are message-boundary snapshots, not allocation traffic, intra-call peaks
or dirty-page measurements. Candidate repetition was not established. See the
[strict summary](../../archive/artifacts/2026-10-17-round8/admission/comparison/summary.json),
[complete instruction table](../../archive/artifacts/2026-10-17-round8/admission/comparison/instructions.csv),
[all residuals](../../archive/artifacts/2026-10-17-round8/admission/comparison/regressions.csv)
and [native receipt](../../archive/artifacts/2026-10-17-round8/admission/native-execution.json).

Reusing constructor authority is valid, and the native fixture confirms fewer
admission requests. Eager cache insertion nevertheless adds work to every ordinary
allocation and can evict an older useful fact. The screen establishes the net
tradeoff, not an exact attribution of each regression to those mechanisms. It
does not justify adding this work to the shared allocation path.

## Existing work and the narrow change

`Write::allocate_initialized` admits the resource, obtains an extent, writes the
complete allocation header and initialized payload, marks the live start, and
links the allocation into the resource's list. The successful result already
establishes the block's full identity, length and ordinary-payload flags. A later
`set_meta` publishing that block as a root, or checked payload access, otherwise
repeats block admission to put those same facts into `block_reads`.

The candidate inserts them into that existing command-local cache immediately
after successful linking. It uses the complete resource and allocation identity,
the existing 128-entry bound and the existing eviction policy. It adds no public
author interface, backing format, durable metadata or cross-call cache. It does
not change `alloc_in`, private slot claims or raw internal metadata allocation.

The authority proof is the allocation constructor's completed work, not a belief
that compiled schemas establish changing ownership. A cached allocation access
still requires current descriptor admission. `free_member` invalidates before
clearing liveness or reusing the extent. `create_group` and `promote_pool` remove
ordinary access facts after changing the block role. Current retirement and
resource-incarnation checks remain unchanged. No cache borrow crosses a callback.

## Tradeoff and qualification

The expected benefit is fewer duplicate header/bitmap requests and decodes after
allocation. Allocation itself writes allocator metadata, so reducing the request
count need not avoid an IC tracking-region charge. This is deliberately a smaller
hypothesis than removing the observed scope boundary or adding a payload cache.

The cost is inserting every ordinary allocation, including allocations never
read in their creating scope. Temporary group/pool controls insert and immediately
invalidate the fact. Cache eviction can also displace an older useful entry. The
screen included all families at 100, 10,000 and 100,000 records on both placements,
retaining population, insert, clear and scan controls. No benchmark or application
loop was rewritten to make the candidate look better.

Four focused native tests cover exact fresh publication/read/write requests,
nested copying windows, scope/reopen re-admission, bounds and other-resource
rejection, free/reuse, retirement/owner checks, a working set exceeding cache
capacity, and same-scope group promotion with rollback/retry. Existing promotion,
private-pool, root-authority and allocator invariant suites also passed in the
128-execution native gate.
Native read counts are not instruction or page-fault measurements.

## Deferred scope-phase diagnostic

The roughly 85,000-instruction body-minus-inner interval includes SDK lease and
resident-Store movement, actor/catalog admission, transient scope construction and
destruction. It is not an isolated validation bill. If this remains a priority,
first measure boundaries around those phases in a separate diagnostic build,
using empty root access, one child `len`, and two child reads. Preserve ordinary
body/inner counters and compare observer overhead with the uninstrumented build.
No instrumentation or alternate SDK lifetime path is implemented here.

The legacy point endpoint loops `app.get`, projecting `memory.entries()` each
iteration. The complete Map API catalog projects the collection once before its
loop, as does ordered search. Existing object admission caches store layout/root
facts, not decoded fields. Thus repeated projection is real for some ordinary
service compositions, but it does not explain every batch workload and does not
justify restoring the rejected general bound-field cache. Cache-geometry or
projection changes require their own evidence and remain outside this candidate.
