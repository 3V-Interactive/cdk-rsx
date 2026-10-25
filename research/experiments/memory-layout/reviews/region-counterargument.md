# Skeptical review: placement must earn its metadata

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed 2026-10-19 against `memorywhitepaper.md`, the trace contract, workload
notes, the first simulator and recorded results. This is additional theory and
source review, not a production design or measured IC speedup. No GC, movement
of live objects, future death times or free rebuilding of metadata is assumed.

The strongest next hypothesis is shared mixed-size packing with a paid compact
availability mechanism. The evidence does not yet justify semantic affinity,
birth epochs or mandatory role/lifetime partitions. A failed linear search
mechanism also does not prove that mixed-size packing itself is a bad strategy.

## What the existing evidence establishes

The objective is the sum of two unions in each physical execution:

`80,000 × Σe (|Ae| + |De|)`.

`Ae` includes writes; `De` is the written subset. All byte ranges, including
allocator and ownership metadata, map to absolute 64 KiB intervals. A long
workflow is not one execution. Receive, delayed processing and ACK are separate
consumers, and a turn can advance many workflows. These facts defeat the easy
equation of workflow identity with locality.

The recorded [large reducer result](../results/large.csv) is especially useful:
shared packed costs 501.04 million modeled surcharge versus dense's 201.60
million. Yet the review records identical payload-access region counts, 945.
The shared packed allocator performs 14,816 backing-fit probes, and metadata
touches cover its complete accessed union. This rejects searching through
payload-region headers, including full backings. It does not establish the
ranking after replacing that search and paying for its replacement.

The [core matrix](../results/core.csv) also resists a universal placement story.
Shared packing helps small workflow/transport traces; dense wins on indexed
reducers; cohort packing does not beat shared packing in the first two cases.
Wrong hints hurt. Fixed scheduling and matched trace/state digests are strengths,
but results remain about synthetic working sets. In particular, singleton cleanup
executions heavily weight the first aggregate totals. The authorized
`cleanup_batch=32` comparison should preserve work and report phases separately.

## What the primary papers actually support

The following are mechanisms and cautions read in the papers themselves. Their
CPU timings, cache misses and fragmentation percentages are not IC predictions.

- **Policy is different from its implementation.** Wilson, Johnstone, Neely and
  Boles distinguish strategy, placement policy and mechanism, and explain that
  randomized size/lifetime streams can erase both exploitable regularities and
  realistic failure modes. Our inference is to keep the structured workflow
  generator, add hostile structured phases, and separate an availability change
  from an affinity change. Random seeds alone cannot validate locality.
  [*Dynamic Storage Allocation: A Survey and Critical Review*, 1995, §§1.2,
  2.2–2.4](https://www.cs.hmc.edu/~oneill/gc-library/Wilson-Alloc-Survey-1995.pdf).
- **Birth proximity can predict death without predicting co-access.** Johnstone
  and Wilson observe temporal allocation/deallocation correlations in their
  measured programs, and distinguish free-list ordering from its implementation.
  Their fragmentation experiment deliberately removes headers and alignment
  overhead. We must retain those overheads, and their death correlation supplies
  no evidence that RRT objects born together are consumed in the same execution.
  [*The Memory Fragmentation Problem: Solved?*, 1998, §§2.1, 4.1, 6.3](https://www.cs.tufts.edu/~nr/cs257/archive/paul-wilson/fragmentation.pdf).
- **Do not scan full pages.** Leijen, Zorn and de Moura use a direct small-size
  page table and page-local free lists. Their §3.4 describes long-lived initial
  allocations leaving over 18,000 full pages that were traversed on generic
  allocation; a separate full list avoids those scans. This is an unusually close
  mechanism analogue. It supports testing availability heads, while the location
  and cost of every head/link update remain ours to establish.
  [*Mimalloc: Free List Sharding in Action*, MSR-TR-2019-18, §§2, 3.1,
  3.4](https://www.microsoft.com/en-us/research/wp-content/uploads/2019/06/mimalloc-tr-v1.pdf).
- **Slabs and external metadata are independent choices.** Bonwick and Adams
  describe equal-size slabs with occupancy counts, and vmem's external boundary
  tags, allocation hash table and segregated free lists. These show that an
  allocation mechanism can keep its controls outside payloads. Their per-CPU
  magazines solve a concurrency problem absent from this model; their locality
  argument cannot establish our execution-region savings. External metadata is
  useful only when its paid region union is smaller.
  [*Magazines and Vmem*, USENIX 2001, §§2.2, 3.6,
  4.4.1–4.4.2](https://www.usenix.org/legacy/event/usenix01/full_papers/bonwick/bonwick_html/).
- **Bitmap lookup still has update and fit costs.** Masmano, Ripoll, Balbastre and
  Crespo give a two-level bitmap/list search, rounding to a class whose members
  can satisfy the request, and explicit split/coalesce/list updates. They discuss
  incomplete use of otherwise free memory. This supports exact availability
  summaries rather than a free selection oracle. It does not imply that a full
  TLSF allocator is appropriate for a fifteen-unit backing.
  [*A Constant-Time Dynamic Storage Allocator for Real-Time Systems*, 2008,
  §5.1–5.2](https://www.wide-dot.com/tlsf/paper/jrts2008.pdf).
- **Lifetime grouping needs individual deletion.** Berger, Zorn and McKinley's
  regions retain dead objects until the enclosing region dies; reaps add
  individual deletion and retain a fast initial bump-allocation phase. Their
  measured lifetime drag warns against treating completion as permission to
  release pending transport. Individual deletion avoids that semantic mistake,
  although sparse survivors can still strand physical capacity without moving
  live neighbours.
  [*Reconsidering Custom Memory Allocation*, OOPSLA 2002, §§5, 6.1,
  7.3](https://people.cs.umass.edu/~emery/pubs/berger-oopsla2002.pdf).

## Objections to easy partitions

**An affinity is a prediction, not an ownership boundary.** A turn reading eight
small progress records can benefit from dense shared records even if they belong
to eight unrelated workflows. A private bin per workflow can create eight
regions. Conversely, birth peers can enter different sender lanes, be received
by different canisters, advance after different delays and be retired by ACKs
in different messages. Keep hints optional and globally cap their complete
product with size/role/lifetime, with shared overflow rather than rejection.

**Role names do not determine placement.** Separating one small mutable record
and its immutable routing record can turn a co-located `A=1,D=1` execution into
`A=2,D=1`. An unwritten neighbour adds no dirty charge. Other traces benefit
from separating read-only and write-heavy populations. The actual two unions
decide. Routing slots, narrow value writes and headers must be scored by their
access ranges, not whole-record size.

**A lifetime hint is not a future-free timestamp.** ACK survivors and retained
results can leave one occupied slot in each of many backings. Individual frees
make surrounding slots reusable, but cannot combine those holes into an empty
region or change their size classes while neighbours remain live. A lifetime
partition may avoid some stranded capacity while worsening send/receive/ACK
touches. Sweep both costs; do not assume the partition wins.

**A hybrid must use available information.** A collection may declare a fixed
homogeneous geometry, and permanent history is a known contract. An allocator
cannot label arbitrary values permanent because the trace later never frees
them. A proposed aligned-slab path for declared homogeneous collections must
pay its classification/selection work and preserve the same direct typed access.

**Constant-time does not mean cheap in this objective.** A doubly linked
available list can read/write the removed row and both neighbours. If those
links live in separate backing headers, a single transition may dirty otherwise
cold regions. Conversely, scanning 512 compact 32-byte rows consumes 16 KiB of
directory space before other controls: ordinary comparisons grow with population,
but their region union can remain small. Compare their actual metered-relevant
footprints before using algorithmic complexity to choose between them.

## Smallest useful hypotheses and rejection tests

The selected next candidate is **shared compact**, with shared packed's same
affinity, first-fit order and 4/16 KiB subslab geometry. It scans compact 32-byte
summary rows in the reserved directory instead of each backing's header, then
reads/writes the selected actual header. Its mirrored masks require both row and
header updates on allocation/release. The bank's initialization, capacity,
reduced segment-descriptor capacity and absolute region crossings all count.
This isolates metadata location while retaining allocation choices; ordinary
linear search work remains. A fixed bank is a declared scale bound, not a
production growth design or free extra space.

Before interpreting its result, challenge the candidate with:

| Case | What would refute an optimistic conclusion |
| --- | --- |
| Fill many backings, then allocate one small subslab | Probes still visit unrelated/full backing headers, or physical row reads are omitted from the Python search. |
| Alternating free/occupied units with at least four free | The four-unit head selects a backing with no contiguous run. |
| Repeatedly consume/release the last four-unit run | Mirrored masks disagree, or row/header updates on reuse or partial release are omitted. |
| One isolated allocation/free per execution, then the same operations batched | An extra directory write adds `A` and `D` each message; a batching-only win is mistaken for universal benefit. |
| Directory/group population crossing absolute 64 KiB boundaries | Small-table success disappears when rows spill; fixed-size directory exhaustion is hidden. |
| Delayed ACK survivors plus repeated refill cycles | High-water capacity grows although logical live bytes return to their earlier level. |
| Same live population, different later co-access sets | A hint-deterioration test on new admissions is mistaken for robustness to changed use of existing addresses. |
| Narrow map paths versus scans, multiple reducer sizes | A small-runtime-record improvement is generalized to large indexed storage. |

A later availability-head hypothesis could locate one free 4 KiB unit or four
contiguous units without scanning all rows. Count every head, link, descriptor,
full/available transition and reuse write. Four-unit eligibility means a
contiguous run, not four total free units. A partial release can change it even
while the backing remains eligible for one-unit allocation, so full/empty
transitions alone cannot maintain the index. Intrusive links may dirty unrelated
backings; compact links avoid that particular fanout but still require paid
directory operations. This is not another authorized implementation. Only after
isolating metadata location should occupancy-biased placement, extra geometry or
birth epochs be considered.

## Debate outcome and evidence that changes the verdict

The advocate and skeptic agree on testing availability before affinity, charging
neighbour updates and using static collection profiles rather than future
lifetimes. We also agree that root composition, independent module ownership,
individual reclamation and direct access survive physical sharing. A common
region does not authorize reading sibling state or resetting live occupants.
The current retained/transient upgrade boundary remains a hard arena boundary;
this synthetic allocator does not qualify crossing it.

The remaining disagreement is prioritization: the advocate keeps coarse birth
epochs as a later hypothesis; I require evidence that they predict execution
co-use beyond what dense reuse already achieves. I also retain compact linear
descriptor scans as a serious control rather than assuming lists/bitmaps must
win because their CPU work is bounded.

I would strengthen the compact-metadata recommendation if matched workflow,
transport, mixed and large-reducer traces show smaller complete `A+D` sums and
tails with bounded memory, all index maintenance paid and unchanged semantic
work. I would abandon universal mixed packing if dense remains ahead after
metadata search is fixed, especially on the map paths. I would accept a coarse
affinity/epoch policy after it improves held-out structured phases, tolerates
wrong hints and delayed survivors, and pays for all additional controls and
partial tails. None of these simulations alone establishes Store ownership,
rollback or upgrade correctness or an RRT throughput improvement.

## Follow-up: source review and selected compact-summary results

Reviewed the selected model SHA-256 `012d9eba8092afb9…` and policies
`475db21e94af1265…`; full hashes and commands are in the result receipts. The
32-byte row fits its declared address, previous/next indices, occupancy mask,
flags and reserved identity/lifecycle bytes. Probe reads, selected-header reads,
both mask writes, row initialization, reused rows and mirrored chain-neighbour
updates are paid. The bank displaces descriptor capacity instead of extending
the directory for free. I found no missing physical access in those paths.

The simulator owner reports 40 passing tests. I reviewed the tests for fragmented
one/four-unit fits, identical packed/compact payload-placement digests and probe
counts, summary-capacity rejection, descriptor displacement, absolute 64 KiB row
crossings and dirtying both release locations. This is source/test review; I did
not rerun the owner's tests or simulations.

The selected seed-1 packets use identical `cleanup_batch=32` workloads within
each comparison. Values below are modeled heap surcharge in millions:

| Trace | Dense | Shared packed | Shared compact |
| --- | ---: | ---: | ---: |
| Workflow turns | 156.16 | 79.36 | 79.36 |
| Transport/ACKs | 167.36 | 98.88 | 98.88 |
| Mixed | 149.36 | 141.60 | 117.44 |
| Uniform reducer | 47.36 | 74.96 | 50.40 |
| Large reducer | 82.56 | 326.64 | 85.92 |

The [compact packet](../results/compact.json) and
[large packet](../results/compact-large.json) preserve exact payload-placement
digests between the packed policies, as well as trace, work and final-state
equivalence. Thus the large reduction isolates paid metadata placement rather
than better payload affinity: fit probes remain 14,816, while total large-case
access events fall from 3,646 to 637 and dirty events stay 437. Workflow and
transport gain nothing further because the added summaries share already paid
regions. Mixed gains 17.06% over shared packed; large gains 73.70%.

Dense still beats compact by 6.42% on uniform reducers and 4.07% on the large
reducer; packed geometry also retains its higher memory requirement. The large
case creates 256 backings in each of two canisters, using half of each canister's
512-row bank. It does not test growth beyond that fixed per-canister cap. These
results strengthen the compact-metadata hypothesis and
preserve the rejection of a universal winner. They do not earn extra affinity
axes, a production-scale table-growth design or a claim about IC throughput.
