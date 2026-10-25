# Experiment-design audit: selecting a placement policy

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed 2026-10-19 at repository commit `6f9876d3dd69a6a2bfd9851bca7dfde91cc9b6f9`.
This is a fresh skeptical review of the whitepaper, simulator, workload notes,
existing reviews and raw results. It adds 175 small Python replay rows, including
three explicit capacity failures, under [audit-experiment](../audit-experiment).
It changes no shared model, production code or existing results, and runs no
Cargo or PocketIC work.

**Finding:** the compact-summary ablation is credible within its stated model,
but the policy search is too narrow to select the best allocator. A missing
simple baseline and an untested geometry both change the ranking. Address offset,
key seed, population, setup horizon and phase weighting also matter. These are
experiment-coverage findings, not evidence that the region-set arithmetic is
incorrect. The existing documents already disclose many of the underlying limits;
disclosure prevents overclaiming but does not determine their ranking impact.

All charges below are millions of modeled `80,000 × (A64 + D64)` instructions,
not complete instructions, throughput or conventional cache cost.

## What the new probes establish

### 1. A stronger simple baseline was missing

The original dense allocator uses 64 KiB size-class segments. The
collection proxy uses small segments but adds hashed collection separation.
Neither isolates **globally shared small size-class segments placed sequentially**.

The audit's `shared-segmented` policy uses the existing 4/16/64 KiB segment sizes,
shared size classes and an 8-byte-aligned sequential arena. It uses the existing
object headers, directory, controls, free-slot links, available lists, neighbour
updates and empty-segment reuse. It has no explicit 64 KiB backing containers, so
their header scanning, unit masks and unusable backing tail do not exist. Small
segments can still share the same absolute 64 KiB charge region. This is another
abstract allocator hypothesis with the model's ordinary empty-segment reuse;
it supplies no free relocation, coalescing or placement oracle.

Seed 1, cleanup budget 32, default 4 KiB offset:

| Workload | Dense | Shared sequential segments | Shared compact | Reserved MiB: segments / compact |
| --- | ---: | ---: | ---: | ---: |
| Workflow turns | 156.16 | 79.36 | 79.36 | 0.2266 / 0.2500 |
| Transport/ACKs | 167.36 | 101.92 | 98.88 | 0.6719 / 0.7500 |
| Mixed | 149.36 | **114.08** | 117.44 | 1.7813 / 2.0000 |
| Uniform reducer | **47.36** | 47.84 | 50.40 | 5.2266 / 5.6250 |
| Large reducer | **82.56** | 84.56 | 85.92 | 30.2422 / 32.2500 |

The simpler baseline captures the entire workflow-only gain and most transport
gain. It beats compact on mixed total charge by 2.86% and on uniform reducers by
5.08%, with less reserved capacity. Compact's mixed maximum is lower:
1.12M versus 1.28M. This is a tradeoff, not universal dominance. The large-case
comparison uses a common 128 KiB directory.

Across seeds `1, 2, 3, 7, 11, 19, 37, 71`, segments beat compact on mixed and
uniform reducer totals in all eight matched comparisons. The savings range is
2.53–3.14% for mixed and 3.13–7.46% for uniform. Segments versus dense on uniform
reducers changes sign: segments win five seeds and lose three, ranging from
2.83% better to 3.81% worse. A one-seed statement that dense is best on that
family therefore does not extend to all these plausible allocation geometries.

This does **not** refute the original same-placement compact-versus-scattered
metadata result. It refutes treating explicit packed backings as necessary for
the small-record benefit, or treating the selected compact candidate as the
strongest available shared baseline.

### 2. Offset changes the new baseline's ranking

Seed-1 mixed totals, otherwise identical traces:

| Arena offset | Dense | Aligned dense | Shared segments | Shared compact |
| --- | ---: | ---: | ---: | ---: |
| 0 | 148.72 | 148.72 | 119.28 | **117.44** |
| 4 KiB | 149.36 | 148.72 | **114.08** | 117.44 |
| 16 KiB | 155.28 | 148.72 | **115.36** | 117.44 |
| 32 KiB | 162.24 | 148.72 | 120.80 | **117.44** |
| 60 KiB | 171.20 | 148.72 | 145.44 | **117.44** |

The original zero/4/16 KiB controls were useful, but did not test this baseline
and did not span the full absolute-offset range. The aligned policies are
invariant here because their backing starts round up to an absolute boundary;
their high-water padding still changes. A few favorable seeds at one offset
cannot substitute for an offset sensitivity.

Do not declare the segmented control best from its default-offset wins. A cheap
next control is sequential small segments with a paid, explicit rule preventing
a hot extent from straddling a tracked boundary. It must include resulting
padding, holes and empty-segment reuse, rather than silently aligning every
small segment to 64 KiB.

### 3. The default 4/16 KiB geometry was not selected experimentally

The audit changes only the compact policy's small/medium subslab sizes; all
placement controls and physical accesses continue through the shared model.

| Workload | 4/16 KiB | 8/16 KiB | 16/16 KiB |
| --- | ---: | ---: | ---: |
| Mixed | 117.44 | **108.96** | 129.52 |
| Uniform reducer | **50.40** | 50.64 | 54.64 |
| Large reducer | **85.92** | 88.16 | 86.56 |
| Size boundary | **108.80** | 119.68 | 132.48 |

The 8/16 geometry improves mixed by 7.22%, retaining its 2 MiB reservation and
1.12M maximum, but regresses other families. A 4/32 KiB control equals 4/16 in
these traces: they do not exercise the affected medium classes. That equality
is a coverage finding, not evidence that medium geometry is irrelevant.

These new geometries are discovery results on seed 1. They require held-out
workloads and parameters before selection. They nevertheless show that a
default geometry can hide a larger improvement than the new policy mechanism.

### 4. Cohort identity and cold-role partitioning can be isolated

The original cohort pair changes both cohort identity and cold-role separation.
The audit holds compact summary accounting fixed and varies the cohort bucket
count. One bucket preserves cold-role separation while removing hot cohort
separation; comparing it to four buckets isolates the latter incremental change.

| Trace | Shared compact | Cohort compact: 1 bucket | 4 buckets | 16 buckets |
| --- | ---: | ---: | ---: | ---: |
| Mixed | 117.44 | 126.80 | 133.92 | 139.36 |
| Wrong affinity | 117.44 | 126.80 | 187.28 | 292.32 |
| Uniform reducer | 50.40 | 52.00 | 53.84 | 60.16 |

On mixed, cold-role partitioning accounts for a 9.36M increase and adding four
hot cohort buckets adds another 7.12M. The default count of four is neither an
isolated affinity test nor an empirically established optimum. Under wrong hints,
the count strongly controls the damage. Two/eight-bucket results are also saved.
These traces reject the tested cohort mechanisms; they do not prove that every
possible co-access predictor is useless.

### 5. The tested population is close to a different limit than the headline bank

The selected large comparison uses 3,839 of 5,500 available descriptors per
canister, despite using only 256 of 512 backing summaries. Half the summary bank
remaining therefore does not mean twice the current population fits.

The audit holds one canister's population and work equal across policies:

| Records per canister | Common directory | Dense | Shared segments | Shared compact |
| --- | ---: | --- | --- | --- |
| 50,000 | 128 KiB | succeeds | succeeds | succeeds |
| 75,000 | 128 KiB | succeeds | succeeds | **descriptor exhaustion** |
| 100,000 | 128 KiB | succeeds | **descriptor exhaustion** | **descriptor exhaustion** |
| 75,000 | 256 KiB | succeeds | succeeds | succeeds |
| 100,000 | 256 KiB | succeeds | succeeds | succeeds; 509/512 summaries used |

The capacity probe uses 64 reducer operations and cleanup 32. Its 50,000-record
compact case uses 3,822 descriptors; the selected 384-operation workload uses
3,839. Both are below the explicit bounds. At 100,000 records the enlarged
directory leaves only three summary rows, so larger-population, larger-header or
mixed-churn tests are needed before extrapolation. No failure was hidden or
counted as a fast result.

These are intentional fixed-capacity errors, not allocator corruption. Their
ranking impact is substantial: a policy which cannot admit the population is
outside the feasible set. Test the first exhausted table and all growth costs;
do not merely enlarge the candidate's table or discard its failed rows. A paid
directory-growth or shared-overflow mechanism is a new hypothesis.

### 6. Excluded setup changes the relevant amortization horizon

The audit includes the existing setup executions without changing their object
operations, placement or final state:

| Workload | Dense setup | Compact setup | Dense setup + measured work | Compact setup + measured work |
| --- | ---: | ---: | ---: | ---: |
| Workflow turns | 0.96 | 0.64 | 157.12 | 80.00 |
| Transport/ACKs | 1.92 | 1.28 | 169.28 | 100.16 |
| Mixed | 5.12 | 4.48 | 154.48 | 121.92 |
| Uniform reducer | 12.80 | 13.76 | 60.16 | 64.16 |
| Large reducer | 72.32 | 82.24 | 154.88 | 168.16 |

This sensitivity preserves those rankings. It increases the large compact-versus-
dense deficit from 3.36M to 13.28M; steady-state-only tables omit a meaningful
cost for a short population horizon. Conversely, existing long-lived populations
can legitimately amortize construction across much more work.

This is still an optimistic population control: setup is one giant physical
execution per canister. It does not model budget-limited population, conversion
or rebuilding across many executions. Test matched incremental setup batches
and growth/churn windows, and report construction separately from amortized
cost per fixed amount of useful work. Do not repeat the same steady-state
charge algebraically and call it observed persistent churn.

## Further threats to selecting the best model

**Seeds are narrow sensitivity, not application-level statistical replication.**
Workflow-only and scalar transport traces are literally identical at seeds 1 and
7. Random keys vary in the map cases, but arrival bursts, delays, consumer order,
sizes, setup order and execution caps remain deterministic. Correlated executions
within a trace are not independent samples. Use paired full-trace differences
over independent workload instances; report sign changes and worst regressions
before confidence intervals. Do not bootstrap individual executions as though
they were independent canister workloads.

**Candidate discovery and selection currently use the same small workload family.**
Compact summaries were proposed after diagnosing scattered-header scans, which
is a valid causal experiment. Selecting a general default from the same traces
needs a separate test. Freeze the candidate set, geometries, memory constraints
and selection rule, then evaluate held-out population/size/batching/lifetime and
hint-quality combinations. Newly discovered 8 KiB and sequential-segment wins
belong to discovery too. More seeds of the same generator do not remove model-
selection bias, and no finite matrix establishes a universal optimum.

**Totals and tails describe an execution mixture.** The large dense/compact
gap is 3.36M: 2.56M is cleanup, 0.32M reducer admission and only 0.48M reducer
turns. Thus 76.2% of the gap comes from cleanup; reducer-turn totals differ by
only 0.62% (77.76M versus 78.24M). A broad map-geometry redesign is not implied
by the total alone. Conversely, the workflow-only total has 192 ingress
executions and 48 turns, so it heavily weights admissions. With only 26 measured
executions in the reducer traces, nearest-rank p95 is the second-largest value.
Report phase totals, maxima, useful work and phase-specific distributions. Do
not sum different workloads into a universal score without explicit application
weights. The current whitepaper already warns against that sum.

**The one-arena and omitted-access limits can change rankings.** Scratch and
retained-like records currently share one allocator, while the actual runtime
has a hard lifecycle partition. Restore the partition first, then omitted
engine indexes and authority/reference operations. Fixed common costs merely
dilute percentage savings; accesses which overlap different policy regions can
reverse the union ranking. Use the same logical work and compiled object-size
assumptions across those arms. This remains a cheap simulator ablation, not a
requirement to begin with full PocketIC qualification.

**Fixed work per turn does not establish work per instruction budget.** The
current comparison deliberately fixes execution boundaries. Test this causal
placement question first, then a separate budget-driven scheduler using the same
offered work, fairness and ordering. Include policy-dependent allocator/search
work and count how many physical executions are needed to finish. Budget feedback
may amplify a saving or shift metadata and payload unions enough to alter the
ranking. Do not reset region sets at a DTS slice or grant a candidate more
logical work for free.

**Ordinary metadata work is distinct from expensive region transitions.** A
compact O(n) scan can be an excellent first-access optimization; rejecting it
only for conventional cache or CPU complexity would answer the wrong question.
However, repeated scalar probes still consume execution budget. Keep paid
region unions primary and separately expose probe/operation counts and bounds.
For close candidates, use conservative per-extra-operation break-even estimates
or focused instruction calibration. Never charge 80,000 per repeated metadata
range, and never present Python replay time as Wasm execution cost.

**The current finite burst is not repeated fragmentation pressure.** Long
lifetimes and a few retained results do not establish steady growth under
successive refill/drain cycles. Hold one delayed ACK/result in each generation,
reuse other holes for different sizes, and repeat until occupied capacity and
high-water growth either stabilize or reveal drift. Also change co-access of
already-live objects: `hint-deterioration` only changes hints on later admissions.
Keep population, logical accesses and frees equal within each policy comparison.

## A fair test of periodic compaction

Compaction is an untested extension to the current nonmoving model. It can be a
useful candidate if evaluated as a complete online policy, rather than as an
instant repacking oracle or a free postprocessing step.

1. Fix a causal trigger and bounded maintenance budget before evaluation: for
   example every fixed number of allocations, or a threshold based only on
   already maintained occupancy. Charge collecting any access statistics,
   selecting victims and destinations, occupancy scans, directory reads and
   all maintained indexes. Tune intervals on discovery traces, then hold them
   fixed on test traces.
2. Preserve original admission, logical effects and free times. Charge source
   reads, destination allocation/initialization/copy writes, old-slot retirement,
   free lists and occupancy, and every required handle or inbound-link update.
   The current direct-access contract does not allow Python's object dictionary
   to repair references for free. A relocation table introduces its own reads,
   writes, capacity and lifetime; a reference scan introduces its own traffic.
3. Respect hard arena boundaries and live neighbours. If maintenance spans
   executions, include the continuation state, duplicate occupancy while moves
   are unfinished and the cost of resuming. Run a negative case in which the
   next workload phase no longer benefits from the new placement.
4. Compare identical future logical work over several predeclared horizons.
   Report complete page-charge prefixes including every maintenance execution,
   total ordinary maintenance work, application work completed, tail footprints,
   occupied regions, reusable holes and peak/high-water memory. Wasm memory does
   not shrink merely because a source region becomes reusable.
5. Calculate break-even from **joint execution unions**, not additive per-object
   or per-category charges. For horizon H, compare the complete periodic-policy
   cost through H to the no-move policy through H, including setup and all moves.
   Report the first horizon where cumulative savings cover maintenance, and
   report no break-even if that never occurs within the evaluation. A standalone
   disjoint read-source/write-destination move already pays both destination
   access and dirty terms before reference repair; overlap within one execution
   must be measured rather than assumed.

A minimal falsifier uses a few dozen regions with one long-lived survivor each,
then repeated narrow accesses and a refill phase. Compare no moves, predetermined
periodic moves and a deliberately bad phase reversal. If maintenance dominates
the complete evaluation, if no realistic horizon repays it, or if sparse-hole
reuse already performs similarly, compaction has not earned its complexity.
An optional offline packing reference may show headroom but must be labeled
future-informed; it cannot compete as an implementable online policy.

## Recommended order of follow-up

1. Add the missing shared sequential-segment control and expose geometry as an
   experimental factor. Keep the original same-placement metadata ablation.
2. Freeze a small candidate set and run paired held-out offsets, sizes, batching,
   populations and long-lived/churn instances; retain capacity failures and
   report the charge/memory/tail Pareto frontier.
3. Restore hard arena separation, engine lookup and ownership traffic, and
   incremental setup/table growth. These address larger model errors than
   adding another affinity hint.
4. Compare any paid availability index or static collection profile under the
   same geometry and capacity; do not claim the best rows of separate policies
   constitute a measured hybrid.
5. Add budget feedback and fully charged periodic compaction only as separate
   experiments with fixed logical work and explicit amortization horizons.

No new arithmetic or physical-access correctness defect was established in this
audit. The strongest new evidence is observed **ranking sensitivity**: a missing
baseline, offset reversals, seed reversals versus dense, geometry reversals and
capacity failures. Those are enough to delay selection of a single default
without delaying small, falsifiable experiments.

## Evidence and reproduction

[run_probes.py](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/audit-experiment/run_probes.py) imports the shared simulator
read-only. Every successful within-group replay asserts equality of complete
trace, final-state, event and logical-work fields. Setup inclusion changes only
`begin.measure`; that is a distinct measured trace, recorded with its original
trace digest. Policy variants are defined in the probe script and receive no
event iterator or future access information.

The 175 rows are [baseline](../audit-experiment/baseline.json),
[seeds](../audit-experiment/seeds.json), [offsets](../audit-experiment/offsets.json),
[geometry](../audit-experiment/geometry.json), [cohorts](../audit-experiment/cohorts.json),
[setup](../audit-experiment/setup.json) and [capacity](../audit-experiment/capacity.json).
[summary.csv](../audit-experiment/summary.csv) flattens the key measurements;
the capacity JSON retains unsuccessful rows and their explicit errors. All packets
identify the same source snapshot as the selected official compact results:

- Model: `012d9eba8092afb94c2af53bf63e1194bf01d55374e769033c0c168406636705`
- Policies: `475db21e94af1265c8b7f102ac9ed2e7623f92e122ab603220610b837b6dd1fd`
- Workloads: `33200bea1f590b90623052924146ed08347bdf2a7c356d754041dd2ac3b35a94`

From the repository root, run each desired suite with standard-library Python:

```sh
python3 research/memory-layout/audit-experiment/run_probes.py baseline
python3 research/memory-layout/audit-experiment/run_probes.py seeds
python3 research/memory-layout/audit-experiment/run_probes.py offsets
python3 research/memory-layout/audit-experiment/run_probes.py geometry
python3 research/memory-layout/audit-experiment/run_probes.py cohorts
python3 research/memory-layout/audit-experiment/run_probes.py setup
python3 research/memory-layout/audit-experiment/run_probes.py capacity
```

The probes completed without assertion failures. Capacity errors are retained
as explicit unsuccessful rows. These are model falsifiers and sensitivity checks;
they do not qualify a production allocator, reference relocation or upgrades.
