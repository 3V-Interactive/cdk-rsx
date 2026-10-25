# Retained performance and upgrade-safety experiments

**Integration update, 2026-10-18:** the user subsequently authorized merging the
qualified branch `b12e473` into main. Its SDK is byte-identical to the measured
`827e275`/`83ef596` implementation. The account below preserves the experiment
phase and its original authorization boundary; it is historical, not an instruction
to leave the qualified implementation unmerged.

2026-10-18. Experiment and qualification round complete; these branches are
candidates for review, not merged SDK changes. The heap-to-checkpoint/lazy-restoration
campaign was cancelled.

The source baseline is experiment snapshot
`2cbf820e30d630586d378ea7179bd3cc16befef3`, which captures the existing uncommitted
direct-retained implementation over main `8d99e4a`. Main's implementation and index
are not the experiment branches. Research-only notes may be added to main.

## Lanes

| Lane | Worktree under repository `tmp/` | Scope |
|---|---|---|
| Collection layout | `2026-10-18-heap-persistence/worktrees/direct` | Compact separate leaf/branch pools; matched retained, stable and heap controls. The directory name predates cancellation of the copying experiment. |
| Store access | `2026-10-18-retained-upgrades/worktrees/access` | Remove proven redundant native revision publication; investigate fused admission with unchanged ownership and bounds guarantees. |
| Upgrade contracts | `2026-10-18-retained-upgrades/worktrees/contracts` | Audit and address missing physical-format/layout checks before adopting saved memory. Reuse existing schema contracts rather than duplicating them. |
| Direct private links | `2026-10-18-retained-upgrades/worktrees/links` | Follow-up fork of split-pool commit `053899e`: test compressed retained offsets instead of per-node directory lookup, with explicit alignment/range proofs and a distinct collection format. The contracts agent starts this lane after completing its first candidate. |
| Qualification | `2026-10-18-retained-upgrades/worktrees/qualification` | Independently test old/new Wasms, rejection and rollback; combine candidates here for testing only. |
| IC review | Research notes only | Review replica-specific costs, upgrade ordering, format assumptions and measurement claims throughout. |
| HashMap and Vec | `2026-10-18-retained-upgrades/worktrees/sequences` | Tile hash/key/value slots for point locality; reuse admitted segments during iteration; measure deletion, clearing and growth tradeoffs. |
| Entry diagnostics | `2026-10-18-retained-upgrades/worktrees/entry` | Locate instruction work before the ordinary body timer and repeat distant-key lookups using a separately labelled fixed-stack transport. |

All compiler and IC source repositories are read-only. At most five subagents
work concurrently. No candidate will be merged into main during this campaign;
the user requested comparison before considering a merge.

## Acceptance evidence

- Fresh or source-verified baseline artifacts and freshly built changed artifacts.
- An explicit untimed no-op update after each snapshot restore and before each
  measured sequence. Record it separately and sample the starting cycle balance
  afterward. Do not insert warmups between the 32 consecutive measured updates.
  Apply the same protocol to all controls; per-message IC memory-access charges
  still apply. Earlier runs without this warmup are historical screens.
- Lookup body instructions and observed whole-update cycle debits, kept separate.
  In particular, the previous 14.6k heap lookup result was a body interval.
- Same, near and far key-space access at 100k entries, including actual separate
  updates and multiple operations in one update; relevant writes and other native
  collections for shared Store changes.
- Successful compatible upgrades preserving existing attached data; explicit
  conversion for changed representations; rejection of incompatible native and
  allocator/platform formats before their adoption.
- Failed upgrades preserve the old executable and its latest committed values,
  followed by successful reads, writes and allocations. Existing alias,
  retirement, query-discard and trap behavior remain covered.
- Source-level review of contract completeness, mutation observers and lifetime
  assumptions. Static facts stay in generated/compile-time contracts; no new
  per-lookup schema comparison or full-heap startup scan.

The [Motoko investigation](2026-10-18-motoko-eop-signatures.md) distinguishes
structural type compatibility from a versioned physical heap/allocator format.
This campaign does not promise persistence of arbitrary Rust standard-library
objects or enable raw pointer graphs without an explicit representation contract.
It does not add a second garbage collector or a local rollback journal.

Results, rejected candidates and remaining limits will be recorded with their
source revisions. The canonical whitepaper should describe a candidate only if
it is subsequently selected and implemented in the main SDK.

## Continuing toward ordinary heap performance

The first screens are intermediate results, not the end of this work. The
FORMAT 3 direct-link Map removes the split-pool candidate's warm-read regression:
its 16,384-lookup admitted hot interval is 18,416,005 instructions, compared with
17,682,103 for the matched ordinary `std::BTreeMap` control (about 4.2% higher).
Its scan and distant-read bodies improve substantially over the original retained
Map, but 128 inserts still cost 12.0% more body instructions and 2.2% more cycles
than the original retained layout. These are historical component-screen results,
measured at `d4111b2`. Subsequent FORMAT 3 qualification included the abort-safety
correction `ef31e50`; later component and selected-combination results follow below.

Work proceeded in five parallel roles: final FORMAT 3 upgrade qualification;
Map insertion and traversal improvements; shared Store admission and metadata
access; HashMap/Vec versus ordinary heap controls; and independent IC review.
Ordinary standard-library collections are the performance target. Identical-core
heap controls help locate overhead but cannot by themselves establish that target.
Track both admitted algorithm work and ordinary public operations, including
separate update calls, and retain every measured regression.

The user's primary acceptance workload is **one lookup per independent update,
with consecutive keys spread across the 100,000-entry map**. The earlier 14.6k
heap versus 444.2k retained body result motivated this work. Warm-loop parity
does not satisfy this requirement. Reproduce that access pattern under the
current matched protocol, and reduce actual lookup work and region accesses;
do not move collection prewarming outside the body timer to improve its number.

There is a measurement issue to resolve rather than hide: the populated std
BTreeMap control's empty no-op update costs 14,361,744 cycles, versus roughly
7,649,400 for the retained and same-core controls. No map lookup occurs in that
method. The source does not rebuild or clone the std map on entry. Until the
outside-body cost is attributed, its very low lookup body counters cannot be
treated as evidence of equivalent complete-call savings. Whole-call cycle
debits and body instructions remain separate measurements; no-op debits are not
subtracted to manufacture a net operation cost.

The subsequent [entry profiling](2026-10-18-retained-entry-profiling.md) measures
the excluded prefix directly and compares fixed-stack-wire lookups. It confirms
substantial pre-body work and narrows the raw distant-key lookup gap to about
45% above std in that diagnostic. It does not replace the ordinary endpoint
benchmark or establish universal heap costs. The remaining experiments target
the actual control/data-region amplification.

## Later component screens

These are separate matched experiments, **not additive savings or a combined
SDK result**. Every map was populated in earlier committed calls. Point means
include all 32 independent update calls, repeated in three trials.

| Candidate | Operation | Baseline body instructions | Candidate body instructions | Qualification or tradeoff |
|---|---|---:|---:|---|
| Height-grouped Map pools, `8a8afd1` | Distant-key lookup, separate updates | 401,776 | 324,422 | FORMAT 4; incompatible FORMAT 3 upgrade rejected with old state preserved. One additional 64 KiB allocation; full scan adds about 80k instructions. |
| Tiled HashMap, `2cef81c` | Distant-key lookup, separate updates | 335,787 | 175,667 | About 1.09× matched std HashMap body; whole-call cycles differ by about 0.3%. Full clear becomes more expensive, detailed below. |
| Reused Vec segment admission, same candidate | Scan 100k entries | 7,115,142 | 5,615,307 | Point access unchanged; scoped iterator change. |
| Store control copies, `f758264` | Distant Map lookup, separate updates | 401,603 | 321,728 | Initial version; stable batch-write regressions led to the range filter and bounded sorted index below. |

The control-copy experiment saves about 80k instructions from each native single
lookup, consistent with avoiding one tracking-region charge; aggregate counters
do not identify individual faults. Its first version increases stable 128-insert body
costs by 8.7% for Map, 2.6% for HashMap and 13.8% for Deque. The follow-up skips
cache overlap searches for writes outside cached address ranges. It preserves
the read gain and roughly halves the stable-write residual. Do not describe the
original cache as a general performance win.

A primitive `StableHash` inlining experiment was rejected: generated code lost
the specialized eight-byte hash path, increasing warm HashMap lookup cost by
12.2%. Its measured negative result is preserved in the sequences lane. The
selected hash source does not include that change.

Tiling has a real bulk-clear tradeoff: clearing 100k entries rises from
6,348,082 to 12,540,348 body instructions and from 20,428,758 to 32,813,290
whole-call cycles. Single deletion improves by 48.5% in body instructions;
128 distant deletions and delete/reinsert churn improve by roughly 11% in body
instructions and 7% in cycles. All three mutation trials repeat exactly, with
the full 100k-key domain verified afterward. Favoring point access is a candidate
selection judgment, not a claim that every HashMap operation improves.

The full [HashMap/Vec report and compressed evidence](../2026-10-18-retained-sequences/README.md)
are preserved directly under repository research, including the rejected inline
experiment and the capacity-preserving clear/delete/churn comparison.

## Selected and qualified combination

SDK `83ef596` combines the reviewed Map and HashMap/Vec changes with a sorted
array of at most 32 control-copy entries, replacing the cache's general BTreeMap
index. The final cache screen uses the unchanged cohort code with fresh V1
artifacts; its baseline reproduces all 1,737 earlier measurement rows exactly.
The corrected index preserves empty-read behavior, immutable snapshots, overlap
patching, root replacement and free/reuse invalidation.

Compared with the no-cache baseline, stable 128-insert whole-call cycles remain
**1.20% higher for Map, 1.27% for Deque and 0.70% for HashMap** (body increases
2.46%, 7.56% and 1.05%). These are accepted candidate tradeoffs for the large
read benefit, not a claim of improvement on every operation. The cache has a
16 KiB payload budget, 32 entries and a 4 KiB root-copy eligibility limit;
larger directories or many modules can lose the steady-state gain. Store reopen
starts with an empty cache.

The unchanged entry diagnostic on this exact SDK passes all 384 distant-key
calls and source guards: retained Map improves from 800,789 to **643,035** direct
instructions, versus **556,295** for matched std BTreeMap. The remaining gap is
15.6% in that diagnostic, rather than equality. Observed whole-call cycles are
8,122,009 versus 8,104,530, a 0.216% gap diluted by fixed message costs. Keep those
metrics separate from ordinary endpoint body counters.

Final qualification passes 791 native tests, ten fresh Wasm variants and six
expected rejection/activation failures with latest committed data, executable
identity and subsequent mutation/allocation recovery preserved. Compatible,
business-only, root-field and repeated KEEP upgrades, native value conversion,
query discard, growth rollback and nested ownership tests pass. This does not
claim an exact before/after Store-counter assertion for every rejected variant.

The twelve-control public suite passes 600 isolated and 4,608 consecutive update
measurements, with three identical trials and unchanged source guards. Primary
separate far-key means improve from 401,603 to **244,039** body instructions for
retained Map, 335,787 to **95,471** for HashMap and 175,491 to **95,301** for Vec.
Normal std BTreeMap's body is 12,100 here, but its whole-call debit is 22.62M
cycles versus retained's 9.11M; the entry diagnostic explains why those body
intervals do not establish a 20-fold difference in actual cold lookup work.

Map adds 65,536 allocated Store bytes and 1,048,576 committed main-memory bytes;
the other controls' measured memory totals remain unchanged. Keep the population
tradeoffs too: total population body instructions increase 4.15% for stable Map,
3.55% for stable HashMap and 15.42% for stable Deque. Those population sums have
no measured whole-cycle totals. Native population body increases are below 1%.
Main's SDK remains unchanged by these experiments; the qualified candidate is
ready for review in its isolated branch.

The [final qualified report](../2026-10-18-retained-upgrades/selected-qualification.md)
contains the twelve-control comparison, all measured tradeoffs, upgrade proof
and compressed raw packets. Candidate and documentation commits are `8f0ba52`
and `b12e473` on `experiment/retained-upgrades-final-20261018`; its SDK remains
byte-identical to selected `83ef596` and frozen qualification source `827e275`.
