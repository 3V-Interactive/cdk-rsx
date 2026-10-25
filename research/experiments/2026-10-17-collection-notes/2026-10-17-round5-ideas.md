# Round 5 research: publish a freed extent once

Baseline: `a86104512464a5c1f25e7bf1491f4347144469ce`, with the
[04:14 matched result](../../archive/benchmarks/reports/bench-2026-10-17-041451-comparison.md).
Recommendation: support the selected shared allocator experiment that coalesces
a group allocation before deciding its final free list. This note proposes no
additional variant; acceptance belongs to the [round record](2026-10-17-round5.md).

The baseline left all 552 ordered Map cases unchanged. Private-control proof
reuse helped 100k HashMap bounded clear by 1.17% retained / 0.56% stable, but that
operation still totals 10.91 / 11.60 billion body instructions across 98 calls.
Those figures motivate reducing release work; they do not predict the benefit
of a group-allocation change. Private slots and ordinary grouped blocks use
different release paths.

## Primary-source idea and its RSX application

Bonwick and Adams describe coalescing a freed segment before placing the result
on its appropriate free list; imported-span metadata also identifies when memory
can return to its source. This separates discovering the final free extent from
publishing its availability. Their small-object caches further separate frequent
fixed-size allocation from backing-store work. These mechanisms are described
in §§2.2 and 4.4.2 of [Magazines and Vmem (USENIX 2001)](https://www.usenix.org/legacy/event/usenix01/full_papers/bonwick/bonwick_html/).

The concrete RSX opportunity is narrower. In baseline
[placement.rs](../../../ver1/crates/cdk-rsx-store/src/storage/placement.rs),
`release_group_allocation` calls `release_chunk`, which coalesces and publishes
the result in the group's intrusive free list. It then scans large-size heads,
removes a qualifying result and releases it globally. The proposed helper
returns the coalesced `(offset, order)` while it is still unlinked. Publish once:
globally for extents at least 64 KiB, otherwise to the group. Preserve the
existing last-live-member trim policy and all reservation accounting.
This eliminates a transient list insertion/removal and the large-head scan;
it does not introduce Vmem's hash table, external tags or multithreading layers.

The proof is specific to the current allocator. Refills choose at most 64 KiB
unless the requested allocation itself is larger; splitting leaves only smaller
siblings. Every release returns a newly free extent of at least 64 KiB globally.
Inductively, no older large group fragment needs discovering during the next
release. Review that invariant across refill, explicit trim and retirement,
rather than replacing the scan with an assumption about the usual workload.

## Reuse an existing proof, without another cache

`free_member` already admits the exact live member, including resource ownership
and incarnation. Its immutable group link identifies the control, and the live
member count prevents that control from being destroyed while members remain.
Within this internal synchronous release path, reuse that fact instead of
admitting the group again. Independent public group operations still require
their normal checks. Do not extend this proof to slab addresses: slabs can be
freed and reused while the resource remains active.

This is an RSX ownership/lifetime argument, not a guarantee supplied by an
allocator paper. The member admission must precede any destructive change, no
callback may intervene, and decrement, coalescing and final publication must
remain within the IC's atomic execution. Stale handles, cross-owner attempts,
duplicate frees and retirement still need behavioral qualification.

## Why this candidate, rather than a layout rewrite

Mimalloc uses page-local free lists to keep allocation and free paths short;
its three-list arrangement also handles concurrency and maintenance scheduling.
The locality principle is relevant, but its thread coordination is not a reason
to add machinery to a single IC execution. See the authors' [APLAS 2019 abstract](https://conf.researchr.org/details/aplas-2019/aplas-2019-papers/8/Mimalloc-Free-List-Sharding-in-Action).
RSX already has fixed-size private slabs and local free bitmaps. The present
candidate removes redundant transitions in shared allocation before changing
their geometry.

| Considered alternative | Reason to keep it out of this experiment |
| --- | --- |
| Fuse the adjacent slab header and metadata reads | Plausible call/decode saving, but release immediately writes the slab bitmap. That write can incur the access/dirty charge anyway; eliminating the preceding overlapping read may only move the charge. |
| Adaptive/compressed Hash nodes | Previous smaller layouts reduced bytes but worsened insertion and capacity-transition workloads. Density alone did not establish an IC win; see the [round 3 review](2026-10-17-round3-review.md). |
| New actor-lifetime bound-field cache | Round 4 warm-update gains failed cold-query/dynamic-binding controls. Reuse locally admitted facts instead; see the [round 4 decision](2026-10-17-round4.md). |
| New allocator predecessor stripes or initialized-group API | Earlier stripes traded improvements for regressions and extra capacity; grouped initialization's measured gain was negligible. See [round 2](2026-10-17-round2-optimization.md) and [round 4](2026-10-17-round4.md). |

On the IC, removing an otherwise untouched metadata write can matter more than
combining reads of a region the operation must write anyway. Which regions
actually disappear is workload-dependent. The [IC research note](2026-10-17-round5-ic.md)
separates 64 KiB Wasm growth, 4 KiB source pages, metered tracking regions and
the measured PocketIC release; no native allocator speedup transfers directly.

Measure cold single removal, batches and bounded clears separately, on both
placements and small/large maps, with insertion and lookup controls. Include
Map, Set and NodeStore where grouped allocations are exercised; private-slot
families are useful controls, not promised beneficiaries. Check accounting,
last-member reclamation, group reuse and trap/retry. Retain unchanged committed
memory as a requirement for this no-layout-change experiment, and use ordinary
body/inner measurements for selection rather than instrumented profiles alone.

## Next frontier: bounded private-slot release batches

Future hypothesis only; do not add another experiment this round. After the
Hash structural-clear change, the [native diagnostic](../../archive/artifacts/2026-10-17-round5/hash-clear/native.log)
on a fresh **4,096-entry retained map**, clearing **1,024 entries in one scope**,
still records 7,294 backing reads and 4,944 writes: about 4.83 writes per removed
entry. Hashing, key decoding and equality counts are zero. These are logical
backing requests, not instructions, dirty pages or allocator-only attribution.
Separately, the [single-trial IC screen](../../archive/artifacts/2026-10-17-round5/hash-clear/comparison/instructions.csv)
clears **100,000 HashMap entries over 98 updates** in 6,792,595,617 retained /
6,795,638,421 stable body instructions. The native fixture cannot allocate
percentages of those IC totals to individual mechanisms.

A bounded shared private-pool release operation could combine changes to the
same slab bitmap and amortize counters/revisions across a batch. Keep it in the
generic Store author interface, with no Hash/Map-specific Store logic. This is
distinct from this round's ordinary grouped-block release improvement. Repeated
writes often hit already-dirty regions, so fewer calls need not remove an IC
page charge; any extra temporary grouping work must earn its cost.

Before implementation, prove exact slot liveness and duplicate-slot rejection,
resource/control ownership, every saved reference occurrence released exactly
once before storage reuse, correct surviving partial slabs, empty-slab reuse and
reclamation, and revision/cursor invalidation. Batch boundaries must preserve
bounded progress and IC trap rollback. Require ordinary correctness tests for
partial batches, duplicates, references and reuse, then cold-single and batch
measurements on both placements. No gain or API shape is established yet.
