# Placement theory review

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed 2026-10-19 against the initial `memorywhitepaper.md` and
`trace-spec.md`. This is a review of the hypothesis and simulation design; no
production implementation or measured IC speedup follows from it.

The proposal is worth simulating. Its strongest choices are absolute alignment,
cross-collection placement without shared authority, a dense shared baseline,
fixed scheduling, individual reclamation and counting allocation metadata. The
first experiment should decide whether a small number of allocation-time hints
beats that baseline. It need not solve general object clustering.

## Objective: two unions per execution

For placement policy L, map each actual byte range to its absolutely aligned
64 KiB regions. Define A_e(L) as the union for all reads **and writes** in
execution e, and D_e(L) as the union for writes. Include physical allocation,
initialization, free-list, directory and ownership-control accesses that the
policy requires. The pinned heap model is:

`C(L) = 80,000 × Σ_e (|A_e(L)| + |D_e(L)|)`.

This restates the proposal's cost assumption, not an independent verification of
IC charging. [The pinned source/calibration](../../page-profiling/README.md)
remains authoritative. Count a narrow field access by its range, not by the
whole object's allocated extent. Track separate canister spaces and reset sets
only at physical execution boundaries.

Minimize C subject to a memory budget and a global bound on active placement
bins. Report a Pareto curve over high-water backing bytes, metadata bytes/work,
and worst/p95/p99 execution charges. Do not invent one exchange rate between
reserved bytes and instructions. Metadata page touches already belong in C;
separately report metadata operations/bytes to expose ordinary CPU work without
double-counting its page charges.

In a simplified fixed layout of single-region objects, each execution gives two
hyperedges: its accessed objects and its written objects. The cost is the number
of regions incident to each hyperedge. A pairwise co-access graph is a heuristic,
not this objective: a batch spread over two regions pays two accesses regardless
of how many object pairs cross between them. The standard hypergraph
connectivity-minus-one objective differs by a constant only when the nonempty
hyperedges are fixed. Policy-created metadata, byte-range crossings and dynamic
reuse must still be scored by replay. The
[PaToH manual, §2.1](https://faculty.cc.gatech.edu/~umit/PaToH/manual.pdf)
defines the distinction between cut-net and connectivity objectives; its
partitioning machinery is not required for this first simulator.

## What the prior work usefully contributes

| Primary source | Transferable idea | Limit here |
| --- | --- | --- |
| [Chilimbi, Hill and Larus, *Cache-Conscious Structure Layout*, PLDI 1999, §3.2](https://www.cs.cmu.edu/afs/cs/academic/class/15745-s05/www/papers/p1-chilimbi.pdf) | `ccmalloc` accepts an existing related object as a local allocation hint; a bad hint affects performance rather than meaning. Its limited local view supports cheap bounded policies before global clustering. | Cache-line reuse, conflict coloring and TLB effects differ from an execution's distinct-region charge. Do not copy cache coloring or their speedup figures into the IC model. |
| [Hanson, *Fast Allocation and Deallocation of Memory Based on Object Lifetimes*, 1990](https://drhanson.s3.amazonaws.com/storage/documents/fastalloc.pdf) | Grouping genuinely common lifetimes can make allocation and bulk release simple. | A likely common access set is not proof of a common death time. ACKs, replies and retained workflow results can outlive a turn. This proposal must retain individual frees. |
| [Berger, Zorn and McKinley, *Reconsidering Custom Memory Allocation*, OOPSLA 2002, §§4.3, 5, 7.3](https://people.cs.umass.edu/~emery/pubs/berger-oopsla2002.pdf) | Region lifetime drag is real; combining arena allocation with individual deletion preserves more natural producer/consumer lifetimes. Their comparison also supports using a strong general allocator baseline. | Their reaps, timing and memory results are evidence about those C/C++ programs and allocators, not Store ownership, persistence or IC charges. |

These papers justify experiments and design cautions. None establishes that an
RRT-like turn has a stable, learnable co-access partition.

## Where the initial proposal needs sharper hypotheses

**Shared reads and writes need separate traces.** Dense shared routing records
can reduce every operation's access set. Dense mutable records can merge dirty
charges when several are written in one turn. Neither implies unconditional
read/write segregation: a read-only object often used with one mutable record
may fit best beside it. Conversely, if two half-region read-only objects are
read together in one execution and two half-region mutable objects are written
together in another, grouping by use costs 1+2 region events; mixing one of each
per region costs 2+4. Unwritten neighbours do not themselves add dirty events,
and dirty state does not remain warm across executions.

**Lifetime and affinity are competing soft hints.** A delayed frame can pin a
mostly empty region after short-lived neighbours die. Pooling it by lifetime can
improve reuse while adding touches to send/ACK turns. Treat `lifetime` as a class
known at creation, never the actual future free time or sampled ACK duration.
Show both occupied-region bytes and backing high-water bytes: recycling a region
does not shrink Wasm memory.

**Bound the product of policy dimensions.** Limiting domains alone does not
bound cohort×role×size×lifetime bins. Set one global active-bin budget, allocate
lazily, and use shared overflow. A one-region partial tail per active bin can
already cost nearly `65,536 × bin_count` bytes before other fragmentation.
Cross-collection domains should span owners when useful, without changing
ownership or copying shared data. A workflow ID is often too fine: a turn may
process many workflow IDs together.

**Try allocation epochs as a cheap competing hint.** Objects created in the
same admission or allocation batch may later advance together even when they
belong to different workflows or tenants. A bounded rolling birth-epoch policy
can group small state/header allocations across collections, with broad lifetime
classes keeping bulk retained bodies elsewhere. It needs no movement, automatic
GC or new per-access object directory. Epoch is only a predictor: varied remote
delays and fair interleaving can destroy its correlation. Assign it at creation,
cap active epochs, retain live occupants on rollover, and send overflow to shared
bins. Compare it to semantic cohorts on the same arrivals; do not put the entire
setup population into one artificial epoch.

**Hints can age badly.** A placement selected at allocation remains after access
patterns change. Fixed addresses make safe fallback straightforward, but do not
make the performance robust. Test incorrect hints, a phase shift, and bounded
hash collisions between unrelated domains. Any learned hint policy needs a
training prefix and later held-out phase; evaluating on its training trace is
optimistic.

## Cheap discriminating experiments

Replay identical traces and report semantic counters with every result:

1. Cross-collection head/status/ready-entry/outgoing-header quartets, then batch
   1, 8 and 64 different workflows per execution. Separate alignment's benefit
   from cohort placement's benefit.
2. Shared immutable routing plus per-cohort mutable state; repeat with the
   shared record written and with several mutable records updated together.
3. Many tiny domains, including more than the active-bin limit, and wrong or
   shuffled hints. Compare locality savings against partially filled regions.
4. Mixed-size churn with delayed ACKs and a small long-lived survivor fraction.
   Refill holes; report free reusable bytes, occupied regions and high-water
   bytes after repeated cycles rather than just one fill/drain.
5. A phase change in which cohorts cease predicting co-access, and boundary
   placements where the hot range or an allocation header straddles 64 KiB.

Start with dense shared, collection grouping, absolute-alignment-only, broad
role grouping, and bounded cohort grouping with shared overflow. Add bounded
allocation epochs if inexpensive; otherwise retain them as the next hypothesis.
Keep the same metadata rules unless a policy explicitly models a different
mechanism and pays for it. Do not give any baseline a whole-object-per-region
handicap.

An offline oracle is optional. If needed, use a tiny fixed population with fixed
capacity and exhaustive or greedy static packing under the same exact scoring.
Call it a future-informed reference, not a lower bound unless optimality is
proved. For churn, it must preserve allocation/free times, no live overlap and
the no-relocation rule. Free per-execution repacking would answer a different
question and can invent unattainable headroom.

Recommended whitepaper revisions: add the explicit aggregate constrained
objective; name the two-hyperedge interpretation; specify a global bin budget;
and make allocation-time lifetime classes and phase-change tests explicit.
The other cautions above refine the experiment rather than block it.

## Read-only review of the first simulator snapshot

The initial `sim/policies.py`, `model.py` and `workloads.py` preserve fixed logical
events, use allocation-time hints only, reuse empty capacity across groups, and
score narrow ranges and unioned metadata touches. No future-knowledge leak was
found. This was a source review, without additional experiment runs.

One gap blocks interpreting the first six policies as a test of mixed-size
cross-collection packing: all keys include `stride`, and their 64 KiB slabs keep
workflow heads, queue entries and headers in different size classes apart.
Add a matched `shared-packed`/`cohort-packed` pair with identical small subslabs
inside absolute 64 KiB backing regions. Exclude stride from the backing key,
retain size-class subslab lists, and charge both metadata levels and padding.
Compare that pair for affinity; compare `shared-packed` to `aligned` for geometry.

The global 1,024-group limit bounds the product of hint dimensions, but currently
rejects exhaustion rather than providing shared overflow. The fixed single-region
directory is a bounded-scale assumption; its key-to-control resolution must be
explained or charged, especially before interpreting 4 KiB metadata results.

The first matrix plus selected adverse cases is sufficient for screening, with
two interpretation limits. `phase-change` deteriorates hints on later admissions;
it does not change existing objects' access patterns. `shared-records` changes
both shared-key frequency and the mutable-counter toggle; a paired toggle is
needed before assigning a difference specifically to the written shared record.
These findings were sent to the policy and workload authors before their final
tests and matrix runs.

### Packed-pair follow-up

The revised policies implement the requested matched `shared-packed` and
`cohort-packed` pair. Small size-class subslabs share a backing whose affinity
key excludes stride. Both use the same headers, fit/reuse algorithm and absolute
alignment. Group/capacity-table probes and backing-header scans now incur physical
metadata touches. This resolves the mixed-size and free-lookup gaps for the
bounded model. The cap still rejects exhaustion; shared overflow remains a
proposal. Workloads now call the changing-hint case `hint-deterioration` and pair
`shared-read-only` with `shared-records` to isolate the counter toggle.

The capacity cost is material. Fifteen 4 KiB units consume 61,440 bytes of a
64 KiB backing; its 64-byte header plus 4,032-byte tail consume 6.25%. Subslab
headers and stride rounding add more: stride 256 fits 225 slots per backing,
versus 255 in one 64 KiB slab; stride 1,024 fits 45 versus 63. These are geometry
costs shared by the matched pair, not evidence against affinity itself.

Two mechanism limits should guide interpretation. First-fit scans include full
backings, so metadata search grows with the affinity's backing population.
Smaller cohort chains may save metadata scans as well as payload touches;
report `backing_fit_probes` before explaining any win. Empty packed backings and
ordinary full-size segments use distinct reuse pools. Thus packed versus aligned
also compares search and reuse mechanisms. The source review found no reason
to prevent the bounded matrix from running, but it does not qualify a bounded
production allocation path.

## Evidence verdict

Reviewed the recorded core, adverse, offset, large and workload-sensitivity
results without rerunning the simulator. The core packet contains three scenarios
× two seeds × six policies; adverse and workload sensitivities use seed 1.
The table shows **modeled heap surcharge in millions**, seed 1, rather than
measured IC instructions or throughput. Core seed 7 preserves these rankings.

| Trace | Dense | Collection proxy | Shared packed | Cohort packed |
| --- | ---: | ---: | ---: | ---: |
| Workflow turns | 215.04 | 163.52 | **138.24** | 154.88 |
| Transport/ACKs | 185.28 | 140.96 | **116.80** | 155.36 |
| Mixed | 224.88 | **185.68** | 219.36 | 219.84 |
| Uniform reducer | **166.40** | 177.28 | 193.68 | 190.08 |
| Skewed reducer | **148.96** | 158.00 | 183.84 | 178.56 |
| Large reducer | **201.60** | — | 501.04 | 462.56 |

Aligned narrowly improves dense in the reducer cases: 165.44, 148.80 and
201.44 million respectively. It does not reverse the policy conclusion.

Shared mixed-size packing is promising for the workflow and transport traces,
including lower maxima and memory than dense. The optional cohort partition
does not improve those cases. In mixed work it saves 7.28 million in send
executions but adds 10 million across ACK, receive and turn executions; its
p95 is 1.12 versus 0.96 million and high-water memory is 3 versus 2.25 MiB.
Wrong hints worsen cohort versus shared packed by 23.49%; hint deterioration
and tiny domains also regress. The written shared-counter toggle adds no page
charge in this trace because its region is already dirty, which illustrates why
per-object read/write costs cannot replace unions.

The large packed regression specifically rejects full-backing scanning. Shared
packed has 4,736 metadata-access region events, equal to its complete accessed
union, while its payload-access count of 945 matches dense. Cohorts reduce fit
probes from 14,816 to 4,952 but increase payload-access events from 945 to 967.
That is evidence about metadata's expensive 64 KiB coverage, not merely Python
or allocator CPU complexity. The maximum rises from 6.96 million for aligned to
21.12 million for cohort packed. A bounded available-backing index is a separate
next hypothesis; these results do not predict its outcome.

Recommend a dense shared fallback, geometry suited to small mixed records versus
large homogeneous collections, and optional coarse affinity after evidence.
Keep role/lifetime inputs soft: the tested role-partitioned full-region policy
loses, and a hybrid has not yet been measured. No universal winner is supported.

Limits remain material. Cleanup is 384 separate physical executions versus 12
reducer turns, so aggregate percentiles and totals heavily weight that chosen
schedule; report phases and maxima. One synthetic allocator mixes transient
scratch and retained objects, whereas the current SDK separates their arenas and
upgrade lifecycles. Logical work/final-state equality does not qualify ownership,
alias retention, rollback, reclamation or upgrades. Seeds describe synthetic
sensitivity, not statistical confidence about RRT. The recorded
[results](../results) support a next allocator experiment, not production
implementation or an IC speedup claim.
