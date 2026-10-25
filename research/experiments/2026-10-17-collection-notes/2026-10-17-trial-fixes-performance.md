# Complete performance gate for the application-trial fixes

The final complete matrix passed after correcting a retained Cell clearing
regression. All 2,940 cases and 8,820 samples qualified against the fresh matched
baseline. No committed memory or capacity increases remain. The largest body
increase is 0.9277% for retained Cell 10,000 clearing; the next is 0.3170% for
its population, and every other case increases by at most 0.01436%. Positive
residuals are real and fully reported. This is not a claim that every operation
is instruction-identical or faster.

The rejected first candidate had a 45.75% clearing increase. The narrow format-10
allocator correction removes the extra cold-region read while retaining smaller
Object allocation classes and eager coalescing.

## Matched controls and scope

The fresh baseline is SDK `976a31e317b35953af70900d293b7ef6d938d47f`.
It includes the accepted Candid and recursive-contract work. The first candidate
uses SDK source inventory `93e8e12466f1ec91d4397434691ce5668051f4033f50984914ea0bc6c4f158ac`.
The format-10 correction is
`b2adedc802cc78ca6602f2f2705ecbc373388e0d9a6b7b6a8c9fc62fb6d2be05`:
only `storage.rs` and its new focused native test module differ from that first
candidate inventory.

Each complete run covers all 13 collection families, sizes 100, 10,000 and
100,000, both retained/stable placements, and three trials: **78 cohorts,
2,940 cases, 8,820 samples and 31,902 measured trial-message observations**.
The latter are 10,634 distinct step positions repeated three times. Every
catalogued operation is included. There was no silent matrix reduction.

The same short source-only snapshot path and shared target were used. No
production source was rewound. Immutable source archives, compiler-emitted
dependency audits, prepared Wasms, build logs and publication tools accompany
each result. Candidate overlays refresh mtimes, and build logs record actual
Store/SDK recompilation. All benchmark fixture, protocol, runner and catalog
sources match. The sole benchmark lockfile difference is the generated edge
from Store to its already present `ic_principal` dependency; no package versions
or sources change. The comparator checks this structurally.

The exact runner SHA-256 is
`713dd75b90d605a773e849ecd6e00a000e9a20e8795cd3da03545377b86bcf2c`.
PocketIC 16.0.0 SHA-256 is
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`;
its exact replica source revision was not established. Both use pinned
rustc `1.101.0-nightly (7df81381d 2026-10-14)`, LLVM 23.1.3, and identical
canonical wasm64 release flags, memory profiles and counter boundaries.

Body and inner are separate measured instruction intervals. Their difference
combines admission, finalization/Store return and endpoint bookkeeping; it is
not a separately measured entry interval or exclusive SDK cost. Read cases use
updates executing `root::read`. Operation totals sum every measured message,
excluding prepare/finalize calls and memory queries. Memory values are committed
before/after and maximum observed message-boundary snapshots, not transient
peaks, allocation traffic, dirty-region counts or stack high water.

## Rejected first candidate

| Interval | Improved cases | Unchanged | Increased |
| --- | ---: | ---: | ---: |
| Body | 11 | 1,859 | 1,070 |
| Inner | 11 | 2,923 | 6 |

All instruction, complete-step and memory samples repeat exactly three times
on both sides. The 1,064 positive cases without inner changes consist of +4/+5
body instructions per measured message. These are real outside-inner compiled
path residuals, not noise and not evidence of additional runtime validation.
The six positive inner cases are Cell population/clearing operations. Every
positive row, including absolute and relative values, is retained in the
[first comparison tables](../../archive/artifacts/2026-10-17-trial-fixes/performance/comparison).

The material row is retained Cell 10,000 `set_empty`: body
181,525→264,573 (+83,048; +45.7502%), inner 96,087→179,130
(+83,043; +86.4248%). Other positive body changes are at most 0.526%.
There are no committed memory or capacity increases. Cell populated allocation
falls 51,968→35,584 bytes at 10,000 and 281,344→150,272 at 100,000 in
both placements. Exposed capacities remain unchanged.

## Causal trace and allocator correction

The [native byte-address traces](../../archive/artifacts/2026-10-17-trial-fixes/performance/empty-trace)
use the same Cell/root layout. Both policies place the payload at offset 57,856.
The smaller 16-KiB block has a free sibling at 74,240; clearing reads its group
and list links in the next 64-KiB retained region. The former 32-KiB block stops
coalescing without those reads. This native trace identifies addresses, not IC
metering charges; allocation alignment alone is insufficient to infer IC region
access costs.

Format 10 uses one previously unused alignment bit in existing shared free-head
words. A set bit proves the head is the sole member. An unset bit can represent
one or more members. The FREE node remains authoritative. Shared singleton
claim/coalescence can detach using maintained metadata without reading its
payload links. Group-private heads remain plain; no successor read, persistent
field, cache, scan, compatibility adapter or deferred coalescing was added.

The fixed native trace has 25 events versus 30 in the rejected candidate, reads
and writes only region zero, and preserves 35,584→19,200 allocated bytes.
The old-Object control has 19 events and 51,968→19,200 allocated bytes.
The six focused tests cover list transitions, retained/stable and shared/group
isolation, FREE authority, reopening, old-format rejection, host-simulated
whole-message rollback, eager coalescing and initialized larger reuse. They pass.
The preceding all-Store run passed 234 Rust executions before the last two focused
tests were added. Final full native/static and actual IC lifecycle qualification
are recorded separately by the cleanup lane. Its final native/static run passed
1,329 Rust executions, codec/authoring and builder checks, and four Wasm safety
controls. One research-wrapper retry removed inherited Rust flags so the unchanged
Wasm checker could set its intended flags; no production source or tool changed.
All 14 freshly rebuilt format-10 application Wasms also passed actual PocketIC
lifecycle/rollback/KEEP qualification; both owned servers were reaped. These are
fresh 10→10 KEEP tests. The earlier 21 focused IC probe semantics remain
first-source evidence and are not counted again as format-10 checks. See the
[final qualification packet](../2026-10-17-trial-fixes/cleanup/final-format10/report.md).

## Focused actual IC screen

The explicit diagnostic screen covers complete Cell/Map catalogs at 100 and
10,000, both placements, three trials: 404 cases and 1,212 samples. It is a
precursor to full qualification, not a substitute. All samples and memory
boundaries repeat exactly; no memory metric increases.

| Retained Cell 10,000 `set_empty` | Body | Inner |
| --- | ---: | ---: |
| Baseline | 181,525 | 96,087 |
| Rejected first candidate | 264,573 | 179,130 |
| Format-10 screen | 183,209 | 97,766 |
| Final screen minus baseline | +1,684 (+0.9277%) | +1,679 (+1.7474%) |

The correction saves 81,364 instructions in each interval versus the rejected
candidate. Smaller-block freeing still performs an additional eager coalescing
step; the surviving residual is explicitly retained. Stable clearing adds 14
body/9 inner instructions. Positive Map allocation/free changes are at most 85
body instructions and below 0.006%. Overall 54 cases improve, 231 body cases
match and 119 increase; 336 inner cases match and 14 increase. See
[all screen tables](../../archive/artifacts/2026-10-17-trial-fixes/performance/singleton-screen-comparison).
Its [receipt](../../archive/artifacts/2026-10-17-trial-fixes/performance/singleton-fix/screen-receipt.json)
verifies all 404 frozen SDK files, 434 source inputs and reaping of all owned
drivers/servers.

## Archives and publication

- [Fresh baseline report](../../archive/benchmarks/reports/bench-2026-10-17-185445.md) and
  [raw archive](../../archive/benchmarks/results/2026-10-17-185445/merged/api.json.gz).
- [Rejected first candidate report](../../archive/benchmarks/reports/bench-2026-10-17-190539.md) and
  [strict comparison](../../archive/artifacts/2026-10-17-trial-fixes/performance/comparison/summary.json).
- [Focused screen report](../../archive/benchmarks/reports/bench-2026-10-17-193210.md) and
  [strict comparison](../../archive/artifacts/2026-10-17-trial-fixes/performance/singleton-screen-comparison/summary.json).
- [Final full report](../../archive/benchmarks/reports/bench-2026-10-17-194923.md),
  [dated matched tables](../../archive/benchmarks/reports/bench-2026-10-17-194923-comparison.md),
  [raw results](../../archive/benchmarks/results/2026-10-17-194923/merged/api.json.gz), and
  [strict comparison](../../archive/artifacts/2026-10-17-trial-fixes/performance/comparison-fixed/summary.json).

Baseline publication initially rejected a source snapshot missing two report-only
classification witnesses, `convention.md` and `ver1/docs/verification.md`.
Their exact baseline bytes were restored and publication retried without
repeating measurements or weakening validation. Frozen-current counterparts
were separately preserved. Neither document is in the benchmark compiler input
closure; failed publication logs and witness hashes remain in the experiment.

Warm-cache host build/runtime durations include shared-machine and orchestration
effects. They are not matched compiler-cost measurements or IC latency claims.

## Final complete comparison

The final summary SHA-256 is
`1edbf492120f249ebb9aa9dc560b64adc18cb1690cf80e073eff4d8c0e6ff390`.
The [independent IC acceptance review](../2026-10-17-trial-fixes/ic-runtime/performance-acceptance.md)
accepts these explicit residuals and qualification limits.
The full matrix reproduces the targeted Cell result exactly. All body, inner,
complete-message steps and committed-memory samples repeat exactly three times
on both sides. All 10,634 distinct message positions are compared separately;
their largest percentage increases are also the same two Cell rows above.

| Interval | Improved cases | Unchanged | Increased |
| --- | ---: | ---: | ---: |
| Body | 278 | 1,859 | 803 |
| Inner | 278 | 2,538 | 124 |
| Body message positions | 4,457 | 1,859 | 4,318 |
| Inner message positions | 4,460 | 3,853 | 2,321 |

The 124 positive inner cases comprise six Cell, 30 Map, 22 NodeStore, two RadixMap,
two RTree and 62 Set cases. All are enumerated with old/new values, absolute
change and percentage in the dated matched tables. The non-Cell increases are
small allocation/free-list path residuals introduced by the narrow correction;
the correction-only comparison isolates its two source changes (allocator plus
native tests), though it does not separately meter each internal branch or read.
The largest non-Cell percentage is stable NodeStore 10,000 `remove-batch`:
9,093,542→9,094,847 body (+1,305; +0.014351%) and +1,300 inner
(+0.014433%). The largest non-Cell inner percentage is retained NodeStore 100
`remove-single`, +36 (+0.015015%).

Absolute totals can accumulate across large workloads: stable NodeStore 100,000
population adds 150,572 body (+0.004224%) across 196 measured messages, and
stable Map 100,000 `copied` adds 150,560 (+0.004734%). These totals are not
hidden by dividing them into per-entry averages. Of positive body message rows
with unchanged inner, 1,886 add five instructions and 108 add four. The
outside-inner interval remains composite; no exclusive SDK-entry attribution is
made. All other positive message positions, including positive steps inside an
overall improved operation, remain in `steps.csv`.

Compared directly with the rejected first candidate, the correction improves
270 case totals, leaves 2,548 equal and increases 122, in both intervals.
The complete operation-memory, population-memory and changed step-boundary
tables are byte-identical between the two candidate comparisons: the correction
preserves all Object allocation gains and does not defer freeing. See the
[correction effect](../../archive/artifacts/2026-10-17-trial-fixes/performance/correction-effect/summary.json)
and its [source/memory proof](../../archive/artifacts/2026-10-17-trial-fixes/performance/correction-effect/source-proof.json).

Against the baseline, 177,588 operation-memory comparisons are equal, 108 decrease,
and none increase; 324 are unavailable on both sides. At individual before/after
message boundaries, 429,580 comparisons are equal, 68 decrease, none increase,
and 1,072 are unavailable on both sides. Every decrease is allocated block bytes
in Cell. Backing capacities do not increase. The 10,000/100,000 populated Cell
reductions remain 16,384/131,072 bytes in both placements.

The [final receipts](../../archive/artifacts/2026-10-17-trial-fixes/performance/final-fixed-receipts.json)
verify all 404 frozen SDK files and 434 snapshot inputs, the real Store/SDK
recompilation, 52 emitted preparation/inspection manifests, immutable source and
artifact hashes, and reaping of all 78 drivers and 78 servers. No owned benchmark
process remains. No additional SDK optimization or benchmark workload edit was
made after the format-10 freeze.
