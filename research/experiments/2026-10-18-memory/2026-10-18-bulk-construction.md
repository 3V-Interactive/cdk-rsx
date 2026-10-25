# Bulk construction, allocator reuse and migration selection

Status: selected changes integrated and qualified on 18 October 2026.
Baseline SDK: `1eadee2`; selected 361-input SDK inventory: `08c42ef5…`.
The [experiment index](../2026-10-17-bulk-migration/README.md) owns the
source pins, independent reviews, reproducible fixtures and raw receipts.

Five separate worktrees investigated the shared allocator, consuming migration,
ordered construction, hash construction and the IC execution model. Candidates
were measured independently before assembly. Store remains collection-independent;
no persisted layout change, extra journal, reservation hint or runtime policy
registry is required by the selected candidates.

## Selection

| Workstream | Decision | Reason |
| --- | --- | --- |
| Allocation-group trim | Integrate | Drain the eight possible small free classes once; preserve release order and accounting. |
| Map conversion writer | Integrate | Buffer the current leaf/right spine while preserving actual ordinary payload growth, compact promotion and split history. |
| Map copy / Set ordered merges | Integrate | Reuse the writer where ordered unique output is proven; IC gains at 4,096 entries outweigh small measured setup/codegen costs. |
| Hash batching / frozen source scan | Integrate | Compile-time bounded owned arrays share a writer in original insertion order; conversion reads the frozen source directly and uses ordinary target insertion. |
| Consuming migration P0/P1 | Reject | Genuine memory reuse and rollback work, but later ordinary operations regress. Keep exact patches as research only. |

All selected components passed the final integrated checks below. Grouped Hash
target construction was removed after its later-operation regressions; the
selected implementation does not retain a fallback policy or runtime switch.

The ordered authoring gate covers 36 construction and 36 replacement scenarios,
plus 216 later-operation rows, each repeated from the same restored state three
times. All 11,232 memory comparisons match. At 4,096 entries, complete construction
uses 43.69–68.03% fewer instructions and cleanup plus reconstruction improves
40.90–68.03%. Empty/singleton setup has a small fixed cost: construction adds at
most 6,204 instructions (maximum relative increase 1.963%), replacement at most
6,314. Later single operations add at most 109 instructions; sixteen separately
scoped gap inserts add at most 1,728 in total (0.00782%). The
[ordered IC gate](../2026-10-17-bulk-migration/ic/ordered-authoring-gate.md)
records those accepted tradeoffs explicitly.

## Isolated results

The existing typed PocketIC 16 client ran canonical wasm64 artifacts using the
pinned compiler and replica. Instruction intervals are explicitly identified:
post-upgrade entry through startup binding is a migration prefix, not the entire
charged installation. Actual queries are distinct from update-executed reads.

| Gate | Measured result | Limits / residuals |
| --- | --- | --- |
| Allocator trim / reuse | 66 of 66 scopes improve; trim saves 0.13–20.14% | Exact state and all 13 memory counters preserved. |
| Automatic final free / reclamation | 12 of 12 scopes improve | Separate from complete collection conversion. |
| Zero-budget trim | Six scopes cost 30 extra instructions | Accepted negligible constant; retained +0.564%, stable +0.0353%. |
| Scalar Map migration | Final integrated prefix uses 1.81–55.24% fewer instructions | 38 later operations equal; four maximum inserts cost one extra instruction. |
| Payload Map migration | Final integrated prefix uses 16.62–38.04% fewer instructions | 42 later operations improve, 18 equal; all 2,262 memory comparisons equal. |
| Consuming P0 | Store allocated peak 947,037,440 → 541,493,504 bytes | Instrumented accounting only; later costs up to 21.28% higher, rejected. |
| Consuming P1 | Holding old index allocations removes most large stable penalties | Retained insertion remains 6.45% higher; rejected. |

Map gates include exact data, aliases, source reopens, reference counts, lookup,
scan, overwrite, insertion, removal and the previously failing payload-growth
boundaries. In the final integrated 100-entry Map control, complete charged installation
cycles rise 0.26940% retained / 0.26475% stable for scalar values; payload cycles
fall 0.02785% / 0.04188%. The [final combined gate](../2026-10-17-bulk-migration/ic/final-combined-gate.md)
keeps those raw charges separate from prefixes and earlier isolated receipts.

The actual 128 MiB logical Map upgrade transforms 96 MiB and adopts 32 MiB.
Its prefix falls 36.94% retained / 38.04% stable, with identical committed Store
counters and backing extents to baseline. A late cleanup trap restores callable
V1, its executable, all data and memory counters; the following successful
upgrade checks every transformed byte. A fresh stable run also passes under
PocketIC production-default rate settings. Ten explicit ticks are observed;
they are not a count of DTS slices.

## What the failed consumption experiment taught us

Lower live bytes, lower peak allocation and a faster later layout are separate
properties. The consuming candidate reuses 3,358 exact old allocation starts with
fresh incarnations at the large cohort. Actual IC traps after early, middle and
final source release restore the callable old executable and its data.

Nevertheless, a persistent trace shows an identical 43,344-byte payload write
occupying one 64 KiB retained tracking region in the baseline and two after
consumption. The complete persistent write union rises from three regions to
four. Large stable controls also change allocator-metadata page footprints.
Holding old index blocks alone cannot guarantee favorable target placement.

The qualified replica meters first access and dirtiness in IC-specific units;
its retained tracker also covers temporary Rust heap and stack. The persistent
trace identifies a changed persistent footprint consistent with some
metering-sized residuals; it does not measure full IC heap/stack tracking or
attribute every residual instruction. We do not normalize away those charges. The
[consuming conclusion](../2026-10-17-bulk-migration/driver/conclusion.md)
and [range trace](../2026-10-17-bulk-migration/allocator/persistent-range-review.md)
record measured facts separately from future handoff/placement ideas.

Normal upgrades continue to preserve source collections until cutover and
cleanup. Deterministic time slicing does not replenish finite installation
instruction or page-access budgets. Recycling source space alone cannot make an
arbitrary 200 GB rewrite fit one installation; a migration spanning committed
messages needs explicit progress and recovery semantics.

## Hash selection

The [final Hash gate](../2026-10-17-bulk-migration/hash/README.md)
compares the selected sequential writer against the baseline using fixed,
variable, collision-heavy and reference-bearing values in both placements.
All 120 conversion prefixes decrease. At 100,000 fixed entries the prefix falls
37.92% retained / 46.27% stable; variable entries improve 12.22% / 17.85%, and
shared-Blob entries 14.44% / 21.03%. These are HashMap conversion gains; the
HashSet adoption control does not rebuild a HashSet.

All 4,080 memory comparisons and 2,352 later read comparisons match. Ordinary
writes are equal except numeric Set controls costing six instructions more
(maximum 0.00626%). Public batches mostly improve; the largest measured
reference-bearing increase is below 0.04%. Reference-bearing fresh construction
also has small increases, below 0.036%. The report preserves each row. Native
path counters verify that the source optimization removes redundant keyed reads
without changing target writes or allocation history; native counters are not
IC instruction measurements.

Complete cycle charges are a separate interval: the original 480-row gate has
ten higher charges, maximum +125.45%, alongside 110 lower ones. None are removed
or normalized. A [matched first-V2 control](../2026-10-17-bulk-migration/hash/cold-control.md)
uses twelve fresh servers and three independent trials per artifact/profile.
The worst-outlier adopted Set10k profile then costs 0.76% fewer cycles and
fixed100k costs 11.11% fewer, with identical reads and memory. The pinned replica
has full/reduced compilation charging and checkpoint-sensitive cache state;
these controls demonstrate sensitivity to installation conditions, without
proving the cache branch responsible for any original sample.

## Integrated qualification

The [final qualification packet](../../archive/artifacts/2026-10-18-bulk-migration/qualification.json)
pins all 361 SDK inputs to
`08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215`.
All five phases pass: 1,388 Rust test executions across 262 suites (three
ignored examples), static/build/feature checks, and thirty fresh correctness
Wasms run on PocketIC 16. They cover the canonical and standalone apps,
recursive contracts, actual upgrade/rollback, retained/stable addresses beyond
4 GiB, nested retirement, generic collection conversion and trusted raw lifetime
boundaries. Drivers are reaped and servers stopped/cleaned; no live owned
remainder remains. Independent IC and allocator reviewers checked source guards,
receipts and process cleanup.

The [selected current-API packet](../../archive/artifacts/2026-10-18-bulk-migration/performance.json)
covers 3,072 cases / 9,216 samples / 78 cohorts at 100, 10,000 and 100,000 entries,
both placements and three trials. It is a disjoint evidence selection:

- Eleven families contribute 2,418 cases from the expanded `005542` run. All 22
  selected Wasms are byte-identical to those measured artifacts.
- HashMap and HashSet contribute 654 cases / 1,962 samples from the fresh selected
  `011218` run. Their four changed Wasms are never qualified by the old run.

This selection does not invent a new single-run canonical publication. The
[dated comparison](../../archive/benchmarks/reports/bench-2026-10-18-bulk-comparison.md) links the original
canonical publications and complete tables.

For matched baseline preservation, the same 22 non-Hash artifacts also match the
old-catalog measurements directly. Among 2,418 operations, 34 decrease, 2,220 are
equal and 164 increase; the largest aggregate body increase is 0.00498%, and the
largest individual-step body increase is 0.00568%. All 97,584 available operation
memory comparisons and 357,568 step comparisons match. Hash uses its separate
matched gate above. These results support accepting small costs; they do not
claim every operation is cheaper or unchanged.

## Preserved failed attempts and limits

The initial provisional native build failed on stale test calls: zero tests
executed. They were fixed, then the full selected checks ran successfully. The
old `003642` benchmark completed all workers but correctly failed canonical
publication because two newly added public batch methods were unmeasured. Its
strict research comparison retains the original rejection and supports only
its old catalog. The expanded current catalog passes separately.

One historical benchmark rebuild collided with another build replacing the
shared Candid tool executable under `bench/target`; validation caught the wrong
export inventory before publication. The failure log remains, and a serialized
retry passed. Build stages sharing that target are serialized; PocketIC workers
remain parallel. A successful retry never replaces a failed receipt.

The superseded `53ddf74f…` SDK passed correctness but retained a grouped Hash
writer that failed the performance gate. Its receipts remain historical; only
the selected `08c42ef5…` SDK is described as final. Exact rejected patches,
compressed raw evidence, source manifests and reproduction instructions remain
in research. No consuming SDK API, grouped target policy, extra journal,
reservation hint or legacy compatibility path was retained.
