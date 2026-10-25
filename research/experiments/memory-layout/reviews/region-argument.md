# Case for another region-placement simulation

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed 2026-10-19. This is an allocator-theory argument and a proposal for
Python simulation, not a production design or an IC speedup claim. Read against
`memorywhitepaper.md`, the theory review, workload notes, simulator source and
the recorded core, large, adverse and workload-sensitivity results.

The strongest defensible claim is that mixed-size packing and compact allocator
controls have survived an isolated metadata-layout test, reported below.
Semantic cohorts have not earned a default policy. The objective is the union
of absolutely aligned 64 KiB regions
accessed and written in each physical execution:

`C = 80,000 × Σ_e (|A_e| + |D_e|)`.

Payload, ownership, allocation, free-list, summary and directory accesses all
belong in those same unions. Regions touched earlier in a different execution
provide no discount. Lower allocator CPU time, fewer pointer instructions and
better conventional cache behavior do not independently establish lower C.

## What the evidence supports

These are seed-1 modeled surcharges in millions from the original packets;
the cleanup-batching follow-up is a separate comparison.

| Trace | Dense | Shared mixed-size backings | Cohort mixed-size backings |
| --- | ---: | ---: | ---: |
| Workflow turns | 215.04 | 138.24 | 154.88 |
| Transport and ACKs | 185.28 | 116.80 | 155.36 |
| Mixed | 224.88 | 219.36 | 219.84 |
| Uniform reducer | 166.40 | 193.68 | 190.08 |
| 100,000-record reducer | 201.60 | 501.04 | 462.56 |

The first two rows are real evidence against dismissing mixed-size packing.
They also reject the stronger assertion that semantic cohorts are its essential
ingredient. The large reducer row rejects the current complete mechanism, but
does not identify payload packing as the cause: shared packed and dense both
have 945 payload-access region events, while shared packed has 4,736 total
access events and 14,816 backing-fit probes. Reading each backing's local
64-byte header makes an allocator scan a scan of charged 64 KiB regions.
The metadata and payload counts overlap; they cannot be added as independent
charges. See [large.json](../results/large.json) and
[workload-sensitivity.json](../results/workload-sensitivity.json).

The memory penalty survives even if search is fixed. Current 4 KiB packing
reserves fifteen units per backing: the 64-byte backing header and 4,032-byte
tail consume 6.25%, before subslab headers and slot rounding. The large shared
packed case reaches 33,947,648 high-water bytes against dense's 29,892,608.
An index cannot recover those geometry bytes.

## Primary mechanisms worth borrowing

The citations support mechanisms, not IC performance predictions.

| Primary paper and useful section | Transferable idea and boundary |
| --- | --- |
| Bonwick and Adams, *Magazines and Vmem*, USENIX 2001, §§2.2, 4.4.1–4.4.5, [full paper](https://www.usenix.org/legacy/event/usenix01/full_papers/bonwick/bonwick_html/) | Equal-size slabs can sit above a shared backing allocator. External boundary tags separate control representation from managed resources; segregated fit avoids searching unrelated extents. Importantly, their constant-time claim is an algorithmic property. On the IC, where those tags and list neighbors reside still determines the charged union. Per-CPU magazines and false-sharing padding are not a motivation for spreading a single canister's controls. |
| Chilimbi, Hill and Larus, *Cache-Conscious Structure Layout*, PLDI 1999, §§3.2–3.2.1, [paper](https://www.cs.cmu.edu/afs/cs/academic/class/15745-s05/www/papers/p1-chilimbi.pdf) | A nearby live object can supply an allocation-time co-use hint without relocation, and an incorrect hint can affect performance alone. The transferable part is the bounded local allocation decision. Cache coloring, its cache-line geometry and its speedup figures do not transfer to per-execution region accounting. |
| Berger, Zorn and McKinley, *Reconsidering Custom Memory Allocation*, OOPSLA 2002, §§4.3, 5.1, 6.1, [paper](https://people.cs.umass.edu/~emery/pubs/berger-oopsla2002.pdf) | Producer-consumer patterns expose the lifetime cost of bulk-only regions. Reaps combine initial region-like allocation with individual deletion and subsequent reuse. This motivates preserving individual frees and paying their metadata cost; it does not justify resetting a cohort when most workflows finish or copying their CPU results into this model. |

## Hypothesis 1: relocate backing summaries before changing placement

First replay exactly the shared-packed geometry, affinity, initialization,
first-fit order and reuse decisions. Replace per-probe reads of distant backing
headers with a compact backing-summary table. A proposed 32-byte row holds the
backing address, its 15-bit allocation mask and required lifecycle or list
information; specify the complete row before running. Reserve its capacity
explicitly, charge initialization, reads, mask writes and free-row controls, and
reject overlap with existing segment descriptors. An authoritative table could
replace the header mask, but the selected experimental design retains the
mirror and pays both summary and header writes on subslab allocation and
release. It also retains the selected backing's header read/write. No second
mask or synchronization is free.

This deliberately retains O(n) fit probes. For 512 backings, 32-byte rows occupy
16 KiB before table headers and alignment, whereas scattered headers can cover
512 different charged regions. Keep direct typed object access: the summary
table participates in allocation and release, not every payload load. If the
new mechanism preserves first-fit placement, exact address or placement digests
should match after accounting for explicitly shifted table capacity.

Prediction: the largest gain is in large-population allocations that currently
walk full backings. Tiny workflows may see no gain, because a compact table can
add an otherwise unnecessary region write. Table-boundary crossings and growth
can raise tails. Fit-probe counts and ordinary metadata ranges remain necessary
outputs; fewer charged regions does not make arbitrarily long scans acceptable.

Cheap falsifiers:

1. Fill 1, 16, 128 and 512 backings, with only the last eligible for a new
   4 KiB subslab. The current scan and summary scan must choose the same hole.
   Report A/D and probe counts separately.
2. Place the table immediately before a 64 KiB boundary, then vary row count
   and directory growth. A convenient single-region table is not universal.
3. Alternate a free and allocation in separate executions with only one
   backing. Test both a bank sharing the root's already-written region and
   a bank row in another region. Only the latter adds 160,000 when otherwise
   untouched; default co-location can make that incremental charge zero.

An indexed eligible-backing list is the next alternative, not an automatic
improvement. Eligibility must mean a contiguous run of at least one or four
4 KiB units, rather than that many free units in aggregate. Heads, membership,
prev/next updates and full/empty transitions must all be charged and fit the
declared representation. Local intrusive links can dirty cold neighboring
backings; compact external links may avoid that at the cost of directory work.
Avoiding three fresh read-only regions saves 240,000, but adding two fresh
written regions costs 320,000. O(1) alone does not win this comparison.

## Hypothesis 2: combine dense collection profiles with shared small-record packing

After controlling metadata discovery, test a fixed, explicit allocation profile:
homogeneous reducer index/value collections use dense aligned full slabs;
small workflow records, queue entries and transport headers use shared mixed
backings. Large payloads retain the common large-object rule. This is a static
collection declaration or compiled profile, never a prediction of actual death
time, a promotion based on future accesses, or a separate region per role.
Charge profile selection and any additional controls. Use the same summary
mechanism for both arms so the experiment isolates geometry.

Prediction: it should preserve much of the small-record benefit while reducing
subslab overhead in large homogeneous populations. It may lose when reducer
temporary records and workflow records are repeatedly consumed together, when
small modules leave full-slab tails, or when an application has little business
data. The tested full-region `role` policy already loses badly; this narrower
hybrid must prove itself independently. Object size alone cannot predict the
answer: the existing reducer reads narrow route slots and value fields, and
those exact ranges remain the scoring input.

Cheap falsifiers are the pure workflow trace, the existing large reducer trace,
and one mixed execution that alternates a workflow transition with a reducer
commit. Include many small declared maps with runtime churn: business values
and workflow records can occupy the same size class, so separating them can
create two partly occupied slabs and extra controls. Sweep reducer population
from empty to 100,000 without changing the per-operation work. Distinguish
successful narrow lookups, misses/index-only traversals and scans. If preserving
dense reducer geometry introduces enough additional control or payload regions
to erase the workflow gain, reject this profile. Do not claim the best row of
two different policies as a measured hybrid result.

## Hypothesis 3: bounded admission epochs as optional affinity

Rank this last. Test small execution machinery grouped by birth/admission epoch
rather than tenant, workflow identity or future free time. Use a fixed number
of admissions per epoch, a global cap on the complete epoch×role×size×lifetime
product, lazy allocation and shared overflow. An inherited stamp for later
workflow allocations must be stored and read as paid policy metadata. Epochs
cannot be inferred for free from an event iterator or consulted on every field
access. Existing live objects keep their addresses and lifetime obligations.

The possible win is that fair turns advancing several recently admitted roots
may touch fewer small-record regions than tenant partitioning. This is a
testable predictor, not a conclusion from the current results. A shared packed
allocator already follows allocation order and may capture the same correlation
without stamps, bins or tails. Receive, processing and ACK happen in different
executions and sometimes different canisters; creation together does not prove
consumption together.

Cheap falsifiers: hold arrivals fixed while permuting eligible consumers;
interleave epochs round-robin; give one frame per epoch a long delayed ACK;
retain one result per epoch through many refill cycles. Report reusable holes,
occupied regions, high-water bytes, overflow and per-phase A/D. Free individual
objects at the original times; release only empty backing. No cohort reset,
relocation, GC, refreshed request identity or changed workflow ordering is
allowed. If epochs cannot beat indexed or summarized shared packing on the
correlated trace, there is little reason to enlarge the policy space.

## Debate resolution and gates

The skeptic's strongest objection is accepted: moving control summaries into a
compact paid table is a cleaner first causal test than changing first-fit into
intrusive availability lists. The initial advocate preference for indexed lists
has therefore narrowed to hypothesis 1 above. Dense shared remains the fallback;
cohort partitioning and a static hybrid remain unmeasured proposals.

All comparisons need identical logical trace, work and final-state digests;
phase totals and maxima matter alongside aggregate totals. The original reducer
packet has 384 cleanup executions and only twelve reducer turns. The matched
[32-item cleanup sensitivity](../results/cleanup-batched.json) reduces uniform
reducer executions to 26 and its dense/shared-packed totals to 47.36/74.96
million; mixed totals become 149.36/141.60 million. This preserves the direction
of those comparisons while changing their magnitude substantially. Use the
same cleanup budget for the compact-summary test before judging its result.

The current simulator also mixes scratch and retained allocations in one arena.
A selected candidate needs a hard retained/runtime-lifecycle partition: startup
clears static/BSS state and reconstructs the transient allocator, so mixed
physical packing cannot silently make retained bytes reusable by that allocator.
Sharing a physical backing cannot merge ownership, grant sibling access, free a
live neighbor, or require a module upgrade to inspect another module's memory.
No simulation here qualifies those safety or upgrade properties. No Rust,
Cargo or PocketIC work is recommended by this review before these smaller
placement hypotheses survive their falsifying traces.

## Compact-summary result and final verdict

The selected `shared-compact` experiment now tests hypothesis 1. I reviewed its
frozen source and focused tests, then inspected the recorded results in
[compact.json](../results/compact.json) and
[compact-large.json](../results/compact-large.json). Both packets record model
SHA-256 `012d9eba8092afb94c2af53bf63e1194bf01d55374e769033c0c168406636705`.
The simulator owner reports forty passing tests; the reviewed focused cases
cover unchanged allocation addresses, contiguous-run fragmentation, table
capacity, an absolute 64 KiB table crossing, paid mirrored writes and churn.

The 32-byte rows contain address8, previous-index4, next-index4, mask2, flags2
and reserved12. The 512-row bank reserves 16 KiB within each existing directory,
reducing default segment-descriptor capacity from 2,428 to 1,404; a common
128 KiB directory supports the large comparison. This trades existing directory
capacity rather than giving the candidate free storage. Row initialization and
both summary/header updates are charged. Only candidate-mask discovery uses the
compact rows; selected headers, chain neighbors and ordinary descriptors still
incur their physical accesses.

All rows below use cleanup batch 32, seed 1. Values are modeled surcharges in
millions, with identical work and final state within each scenario.

| Trace | Dense | Shared packed | Shared compact |
| --- | ---: | ---: | ---: |
| Workflow turns | 156.16 | 79.36 | 79.36 |
| Transport and ACKs | 167.36 | 98.88 | 98.88 |
| Mixed | 149.36 | 141.60 | 117.44 |
| Uniform reducer | 47.36 | 74.96 | 50.40 |
| 100,000-record reducer | 82.56 | 326.64 | 85.92 |

Shared packed and shared compact have identical payload-placement digests,
fit-probe counts and high-water bytes in all five scenarios. In the large case,
14,816 probes remain, access events fall from 3,646 to 637, and dirty events stay
437. The maximum falls from 23.52 to 7.12 million, versus dense's 7.04 million.
The 240.72-million reduction is exactly 3,009 avoided access-region events at
80,000 each. This is evidence for physically compact metadata with unchanged
linear search; it does not establish bounded ordinary allocator work.

The first hypothesis survives this screen. Mixed work gains, the two small-state
traces retain their packing benefit, and dense still leads both reducer cases
with less high-water memory. Preserve compact summaries as the next control,
then test hypothesis 2's declared collection geometry and the paid indexed-list
alternative independently. Admission epochs remain lower priority. A capped
synthetic table and one healthy schedule do not establish a universal allocator
or qualify the omitted lifecycle partition, ownership and upgrade guarantees.
