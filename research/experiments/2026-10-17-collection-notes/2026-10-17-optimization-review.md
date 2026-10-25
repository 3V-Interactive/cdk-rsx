# Independent optimization review — 17 October 2026

This round starts at `acbb2d7b46bbf7d06575b63801cc26e57fffd836`, with the
[accepted 23:40 comparison](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md) as its
measurement baseline. Independent inspection matched all 176 Rust, Cargo and
toolchain inputs under `ver1/` in that run's archive to the starting tree.

The source approvals below distinguish correctness from performance acceptance.
The selected combined candidate passes independent native/IC qualification and
full benchmark provenance review. Recommendation: **accept the restored 00:50
candidate with its documented performance tradeoffs**. The narrow Actor A/B did
not improve the overall choice. Reviewers made no builds or production edits.

## Reviewed candidates

| Candidate | Source review | Exact patch SHA-256 |
| --- | --- | --- |
| [Grouped allocator handoff](../2026-10-17-allocator/candidate.patch) | Pass | `83d87122d692dcb2da26c63115796e1a41c9b42e260c6ed163c7064de43ff353` |
| [Cached SDK Store](../2026-10-17-shared-access/cached-host.patch) | Pass | `ca5639020eb83b0df5c3ec8b6eb73a465175e0d2ad11b739c0727ce338975310` |
| [Actor admission proof](../2026-10-17-shared-access/actor-admission.patch) | Pass | `9e292f368a7590428dea7d76026adf68e4bc6c32f38c5728e1c96a6a044bb913` |
| [Packed branch mutation](../2026-10-17-map-rebalance/candidate.patch) | Pass after borrow-check correction | `b42e6119defe0d9af6eefaf91f5741027a64ef2037c39f441a469c5c0f93574c` |
| [Descendant leaf pools](../2026-10-17-map-pool/candidate.patch) | Pass | `14845e8819a81deaf494789741c8dd6749c4e41c40d811b36a59b513756d586f` |
| [Bounded prefix clear](../2026-10-17-prefix-clear/candidate.patch) | Pass | `d92642928298a5b55745dc9b169101eeb813a1f8552f1e7e74f8239d948d1aae` |
| [Bounded read fusion](../2026-10-17-metadata/fused-bounded-read.patch) | Pass after correction and cache simplification | `6c5239372b11239e22f3af642d8bbe3b7977eb6bfd52794344f301ff518ff7a0` |
| [Stable-only read fusion](../2026-10-17-metadata/stable-only/fused-stable-only.patch) | Pass | `7d23d46d6deea679711f04a9c39aa42177493de0ad20ffa0fd441e406e226eed` |
| [Derived sequence tail](../2026-10-17-sequence-header/source.patch) | Pass | `61c9cfd9c2794062f8bd9dadf29155818bae90237262ce1027673a60ae29df3b` |

Allocator handoff removes a repeated free-list search and temporary refill
publication. The selected extent remains detached until initialization; unused
siblings receive their proper group headers. Independent live bits, generation,
zeroing, accounting and release remain unchanged. Reviewed focused tests exercise
both placements, coalesced zeroed reuse, stale handles, neighboring groups,
reopen, exact-order refill and trim/refill.

The SDK cache retains only the Store's maintained geometry/capacity, identity
and bounded immutable metadata locations. Scoped descriptor/block/payload
admission remains temporary. `HostedStore` returns the Store before releasing
the lease; binary startup resets TLS and runtime heap. IC traps restore cache,
lease and both backings together, and queries discard their changes. Actual
SDK-owned growth across messages, growth followed by a trap and reuse in both
placements, async cleanup, and successful/rejected upgrades must be qualified.
Raw `memory-demo` growth tests bypass this cache and cannot substitute for them.

The separate [SDK growth qualification fixture](../2026-10-17-shared-access/sdk-growth-qualification.patch)
also passes source review (`06f941f8a3a478ee892ad7f588cf54c1df7fc18b3a55e7902f11eec21785025c`).
It exercises SDK-owned growth in both backings across messages, repeated query
discard, traps while the Store is checked out, exact stable-image rollback,
retry and growth after upgrade. Its rejected keep-upgrade case fails during
pre-upgrade drain; it must not be described as a late conversion failure after
startup. Fresh compilation and IC execution remain required.

Actor admission rechecks public catalog identity, owner, serial and liveness,
then reuses its binding-time proof only at the same revision. All catalog
payload/lifecycle mutations advance a checked revision; supplied revisions
cannot reset it. A mismatch performs the full lifecycle/schema checks without
refreshing the proof. Some unrelated allocator/graph bookkeeping does not advance
revision; this is a catalog-admission proof, not a checksum of every owned byte.

Packed branches preserve separator/minimum propagation, root collapse and
left-node survival. Encoded keys remain owned while branches are rearranged;
leaf ledgers remain the sole owners of key references. Reviewed tests include
independent byte-layout models and fixed-width reference-bearing keys with custom
ordering across splits, replacement, reopen, merge and collapse.

Leaf pooling relies on an important shared invariant: only new right leaves
are pooled, merges preserve the left node, and root collapse chooses child zero.
Thus the original ordinary leftmost leaf survives until the map is empty.
The final prefix-clear proposal preserves that invariant: its nonroot batch
leaves at worst a one-entry occupancy deficit, which existing rebalance repairs.
Tests cover root identity, pool reuse, stale cursors, retirement, references,
topology and reopening. Combining future subtree deletion with pooling must
preserve this invariant or deliberately change root promotion.

The optional [combined Map patch](../2026-10-17-map-combined/candidate.patch)
also passes exact-source review at
`808396a8cac9894fc0bf74bc889f57a81712b89d365207dec98a6aca8f60f623`.
All 12 patched files reconstruct from `acbb2d7`. Prefix removal counts survive
encoded-branch repair, minimum propagation and child-zero collapse remain
unchanged, and merges preserve the left node before freeing the right. All
focused branch, prefix, reference, pool-collapse and scan-window test bodies are
preserved; only internal helper destructuring adapts to the branch abstraction.
This is source readiness, not evidence that the three changes should be combined.
Pool performance screening subsequently rejected that production direction;
source correctness does not establish a useful performance tradeoff.
The [reduced packed-plus-prefix patch](../2026-10-17-map-packed-prefix/candidate.patch)
also passes at `b78948f97631e124b6c06192e129c3be493a3af5c8cd67d9f6c1d383b62f4276`:
all eight files exactly equal sequential application of the two approved patches
to `acbb2d7`. It contains no Store changes, pool helpers/tags or schema change.

Read fusion preserves independent live authority and checks the same header,
owner, incarnation, kind and length before exposing the actual payload. Its
intentional contract change permits a bounded private pre-copy, including adjacent
bytes, before length rejection. No adjacent bytes reach the callback. This must
be measured across small and large objects because fewer backing calls can copy
more bytes or touch additional regions.
The stable-only refinement restores the original retained admission, bounds and
scratch route before entering fusion. Choosing that route from the address tag
grants no authority; both paths still admit resource ownership and placement.
Its source and test patch (`8dd661e0cd95b175d22ab6e3622e8829573c57a02ca42176c4231a471dd9dc31`)
were independently regenerated exactly from `acbb2d7`. No new threshold,
caller opt-out or public API is introduced. Final combined measurements must
still disclose stable paged-scan costs.

The shared sequence tail is derivable from first-slot offset and length because
interior chunks are full. Reducing length modulo 32 before addition avoids
overflow after admitting `first < 32`. Removing its serialized word shrinks the
control payload from 64 to 56 bytes and removes ordinary tail header writes;
slot/public metadata publication still advances revision. Deque, HistoryRing
and AppendLog schema identifiers all change, without old-format adapters.
Reviewed tests cover every first-slot residue, chunk boundaries, mixed endpoints,
ring wrapping, log pruning, reopening, extreme-length arithmetic and stale
cursor publication through existing controls. Allocated block size may remain
unchanged; source simplification alone does not establish an IC speedup.

## Findings corrected before measurement

The fusion helper was initially placed in the wrong implementation block.
Its generated patch also accidentally reversed the allocator candidate because
the author diffed against the changing working tree. Both were corrected; an
independent in-memory diff against `git show acbb2d7` now exactly matches the
approved fusion patch. Candidate identities must name immutable baselines,
not whatever happens to be installed for another measurement.
The final pre-measurement refinement copies a cached block once rather than
looking it up twice. Mutable scopes still admit the current descriptor before
cache reuse; cache borrows end before callbacks. Its exact patch was again
independently regenerated against the immutable baseline. The previously
reviewed `a875e5c0…a897c` patch is superseded by the table's hash.
Compilation also required explicit unit result types in three panic-only
rejection-test callbacks. The corrected fusion test patch is
`aaf555ae15b9548ed4d4723d2eb09b33ada0ca28e933047aaeee3ee9b2d11e6d`;
independent comparison confirms only those three type annotations changed.

The packed-branch candidate initially failed compilation at two overlapping
borrow expressions. Its corrected patch saves each count into a local before
mutably accessing the encoded buffer; expressions and operation order are
unchanged. Independent reconstruction of all six patched files directly from
`acbb2d7` matches the candidate exactly. The initial patch/failed log remain in
the discovery evidence; the table names the corrected source.

The new [candidate gate](../performance-candidates/gate.py) initially
accepted an arbitrary full reference while labeling it the accepted baseline.
Its corrected frozen version (`c0acab55981da296b1383db628134e26e85bde1b334b504252a9ead344ebcca6`)
uses an explicit neutral baseline identity with its path/hash. Independent review
passed complete catalogs, frozen inputs/receipts, per-kind union planning,
trial-independent medians and successful-only contained journal cleanup.
One-trial screens report no repeatability claim. Historical gates are unchanged.
The independent [candidate-report helper](../performance-candidates/report-candidates.py)
review also passes at
`5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`.
It preserves one-trial limitations, lists body or inner regressions, distinguishes
combined from incremental references, and checks gate/point source, Wasm and
PocketIC parity. Four completed candidate inputs were checked independently;
generated screen reports do not establish final acceptance.

### Historical diagnostic collector qualification

Review of the new profiler uncovered a result-extraction aliasing defect that
also exists in the older isolated profiler. Its `finish()` keeps a mutable
reference to global phase state while `collect()` allocates result vectors;
the instrumented allocator enters a phase span and creates another mutable
reference to that same state before checking whether recording is inactive.
Stopping recording before extraction therefore does not make the borrow sound.
The issue is in diagnostic collection after timing, not production Store code;
no observed corruption is claimed, but affected instrumented binaries cannot
provide qualified attribution evidence without corrected reproduction.

The initial [profile](../../archive/artifacts/2026-10-16-map-insert-profile) and
[v2 profile](../../archive/artifacts/2026-10-16-map-insert-profile-v2) manifests bind collector
SHA-256 `c4b1a8cc2a818451a582774064c829e4e385f8c93e31037ae68022ab9605682e`.
The [final profile](../../archive/artifacts/2026-10-16-map-insert-profile-final)
archive and compiler-input audit bind
`8845ecdb51924b9863ccd9f38f353d37a7ee81515cd0d4800cfccc4c72a98c13`.
Both versions contain the defect. Each run has 324 enabled-phase samples;
v2 and final also have 94 enabled-trace samples. Phase percentages, instrumented
timings, derived observer ratios and trace-based attribution from those modes
require corrected reproduction. Frozen sources and results remain unchanged.

Each historical run's 324 control samples compile with `profile = false`:
`Span::enter` returns before accessing global phase state. Their raw control
intervals are unaffected by this defect. The accepted ordinary collection
benchmarks do not compile these diagnostic collectors at all. Their correctness
and instruction comparisons remain independent; no broad benchmark invalidation
is warranted. The rejected first 17 October collector checkpoint is separately
marked in its [status record](../../archive/artifacts/2026-10-17-current-profile/STATUS.md).

## Recorded evidence

The [allocator screen](../../archive/benchmarks/results/2026-10-17-allocator-handoff/comparison/summary.json)
passes independent reconstruction of 548 instruction comparisons and 190
population-memory rows. It has 80 improvements, six constructor regressions of
128 instructions (at most 0.0494%), and 462 unchanged cases. All population-memory
deltas are zero. This is explicitly a one-trial screen, without a repeatability
claim. Its separate 104-case point matrix has three matching trials: eight tiny
split/batch improvements and 96 unchanged cases; ordinary single-insert and
lookup medians do not change.

The exact accepted baseline, six measured Wasms, 331 archived source entries,
109 declared compiler inputs, test-patch content and ten-worker cleanup receipts
were independently checked. The isolated runtime differences are confined to
the two approved allocator files. This evidence supports a small simplification,
not a claim that allocator handoff solves the main performance gap.

The [cached SDK Store screen](../../archive/benchmarks/results/2026-10-17-cached-store/comparison/summary.json)
also passes independent reconstruction: all 758 body comparisons improve,
all inner operation counters remain unchanged, and all 342 population-memory
deltas are zero. Unweighted family median body reductions range from 0.58%
(Set) to 2.91% (Blob). This is another one-trial screen. Its separate
[104-case point comparison](../../archive/artifacts/2026-10-17-performance-candidates/cached-store/points-comparison.json)
has three identical trials and improves every body interval while leaving inner
counters, outputs and memory unchanged. At 100k entries, eight-position insert
medians fall from 667,714 to 660,404 retained and 717,382 to 709,964 stable;
hit medians fall from 395,563 to 391,569 and 288,970.5 to 284,868.5. This is a
roughly 1% whole-call improvement, not a faster Map algorithm.

The cache screen's isolated source delta is exactly the approved SDK `wasm.rs`
patch against `acbb2d7`. Independent review checked the accepted baseline hash,
330 archived sources, 131 compiler inputs, 12 measured Wasms and all 18 workers'
receipts/owned cleanup. Source and screen evidence do not replace the required
SDK growth, query, trap, async and upgrade qualification.

The incremental [Actor-admission screen](../../archive/benchmarks/results/2026-10-17-cached-store-admission/comparison/summary.json)
must retain its tradeoff: against cached SDK alone, 529 of 548 body rows improve
and 19 regress. All regressions are NodeStore. Retained insert batches rise
2.17% at 10k and 2.03% at 100k; retained full paged scans at 100k rise about
0.92%, and population rises 0.41%. Against the original accepted baseline,
534 rows improve and 14 regress. All 190 population-memory rows per comparison
remain unchanged. The [complete comparison rows](../../archive/benchmarks/results/2026-10-17-cached-store-admission/comparison/instructions.csv)
preserve absolute body and inner costs.

Its [104-case point comparison](../../archive/artifacts/2026-10-17-performance-candidates/cached-store-admission/points-comparison.json)
has three exact trials and improves both body and inner counters, with unchanged
outputs/memory. Against cached SDK, ordinary inserts save 3,347 body and 945
inner instructions; hit/miss lookups save 3,576 body and 1,064 inner instructions.
Review verified 330 frozen source entries, 109 compiler inputs, six Wasms and
ten-worker cleanup. Relative to cached SDK, the source delta is only the approved
Store binding/module change and its tests; workload, compiler, runner and Map
implementation are unchanged. The NodeStore regressions are comparable results,
not a changed benchmark protocol.

The NodeStore regressions occur inside the measured operation despite lower
outside-operation admission cost. The patch adds no NodeStore loop work.
Source inspection establishes that skipping the catalog block read changes
which allocation occupies the scoped block cache's inline first entry and which
entries use its `BTreeMap`; transient Actor size also changes by one `u64`.
The removed read uses a 104-byte stack buffer, so it does not prime Store scratch
or the object cache. Catalog descriptor admission remains unchanged.
The Actor itself is inline in generated TLS, so this is not an additional Actor
heap allocation. More specifically, the paginated scan regressions repeat two
materializing vectors per page (`Map::range`, then logical node IDs/values),
whereas streaming full iteration/IDs still improve slightly. Cache shape,
transient vector allocation placement or compiler effects are plausible causes,
not measured attribution. Restoring unused catalog reads as accidental
warming is not justified. Acceptance still depends on the combined broad suite,
with these residual costs disclosed.

The [prefix-clear screen](../../archive/benchmarks/results/2026-10-17-prefix-clear/comparison/summary.json)
passes independent reconstruction of all 304 rows: 26 improve, 18 regress and
260 are unchanged. All 76 population-memory rows are unchanged. At 100k entries,
full bounded Map clear improves 24.18% retained and 27.22% stable; Set improves
27.39% and 30.13%. These remain 98 calls. The 18 ordinary-deletion regressions
are at most 0.214% (10,266 instructions for a 32-entry Set endpoint batch);
they remain visible in the [raw comparison](../../archive/benchmarks/results/2026-10-17-prefix-clear/comparison/instructions.csv).
Its 104 point cases have three exact trials and are identical to the accepted
baseline, including counters, outputs and memory. Review checked the exact
approved Map-only patch, 330 archived sources, 102 compiler inputs, four Wasms,
27 native test passes and all four workers' cleanup receipts. This supports
shortlisting bounded batching, with final combined qualification still required.

The standalone [packed-branch screen](../../archive/benchmarks/results/2026-10-17-packed-branches/comparison/summary.json)
passes all 548 reconstructed comparisons: 234 improve, 304 are unchanged and
ten regress. All 190 population-memory metrics are unchanged. NodeStore's
32-removal batch improves about 40–42% at 10k and 32% at 100k; single removal
at 100k improves about 17–18%. Residuals are only 2–75 body instructions,
at most 0.0532% body or 0.1543% inner. Its 104 point cases have three exact trials:
24 improve and 80 are unchanged; ordinary lookup remains unchanged, while the
split candidate improves 7.07% retained and 6.09% stable. Output and memory match.
Independent review checked the corrected patch, 333 archived sources, 110
compiler inputs, six Wasms, 47 native passes and ten cleanup receipts. The source
delta contains only Map branch work and tests, with no SDK, Store, prefix-clear
or pool changes. Combined gains must still be measured rather than added.

The [pooled-leaf evidence](../../archive/benchmarks/results/2026-10-17-pooled-leaves/comparison/summary.json)
passes provenance/arithmetic review but rejects promotion: of 1,098 rows, 392
improve, 688 regress and 18 are unchanged. Some NodeStore lookups regress about
29% body cost; stable 100k single insertion regresses 14%. Point medians alone
would mislead: retained insertion improves 16.75%, yet 32 appends regress 26.42%
retained and 21.49% stable, and 80 of 104 point rows regress. Three point trials
repeat exactly with matching outputs. At 100k, allocated bytes fall by 915,200
for Map, 907,008 for Set and 1,277,696 for NodeStore; each total IC capacity falls
by 1 MiB. At 100 entries Map/Set instead allocate 256 extra bytes. Pool/private
slot statistics overlap allocated bytes and must not be added as independent
storage. Review checked 342 population-memory rows, the exact patch, 330 archived
sources, 109 compiler inputs, six Wasms, 74 native passes and 18 cleanup receipts.
These are real workload tradeoffs, not a provenance failure; pooling stays out
of the selected production composition.

The original mixed-placement [fused-read screen](../../archive/benchmarks/results/2026-10-17-fused-read/comparison/summary.json)
also passes evidence review, with 237 improved and 609 regressed body rows.
All 418 population-memory metrics remain unchanged. Stable Map point insertion
improves 11.04% and hit/miss lookup about 27%, but retained point medians regress
0.09–0.46%. Stable RTree sparse-window searches improve about 37–39%, while
full paged searches regress about 5–6%, including 26,979,833 additional
instructions in the worst 100k stable case. All 104 point cases repeat exactly
across three trials with matching outputs and memory. The approved source/test
patches, sole `storage.rs` runtime delta, 331 archived sources, 138 compiler
inputs, 14 Wasms, 19 native passes and 22 cleanup receipts were independently
verified. This original candidate remains experimental; a proposed stable-only
revision must be reviewed and measured separately. Its tradeoffs must not be
hidden by the favorable stable point medians.

The [sequence-header screen](../../archive/benchmarks/results/2026-10-17-sequence-header/comparison/summary.json)
passes all 588 reconstructed comparisons: 492 improve, 96 are unchanged and none
regress in either interval. All 342 population-memory metrics and IC capacities
are unchanged. At 100k, stable Deque single push improves 15.75% and pop 22.86%;
AppendLog single append improves 15.73%. Population improves about 7–9% across
the three families and both placements. Review checked the exact source/test
patches, sole `sequence.rs` runtime delta, 331 archived sources, 103 compiler
inputs, six Wasms, 47 native passes and 18 cleanup receipts. No unrelated Map
point rerun is claimed for this sequence-only candidate.

## Final composition source release

The first selected composition passed independent exact-source reconstruction.
Applying its ten frozen patches
in memory to `acbb2d7` reproduces all 25 changed files. Every one of the 304
[initial qualification inputs](../../archive/artifacts/2026-10-17-optimized-store/qualification-discovery/source.json)
matches both the source archive and live tree; the remaining 279 unmodified inputs
match the baseline. The noncompiler async-probe README also matches its patch.
Manifest SHA-256:
`d70ce45eb7826dfc359472987412ca0609fa0e342b532e21ecb256388f952e74`.

Merged Store review preserves live authority, incarnation, placement, ownership,
cache invalidation and callback borrow lifetimes. Merged SDK/Actor review preserves
lease, startup reset and scope lifetimes, with the growth fixture included.
Packed-prefix overlap preserves its reviewed repair and ownership invariants.
Rejected pooled tags, helpers and alignment changes are absent; Store pool code
is unchanged from the baseline. The composition is released for native/IC
qualification and full benchmark execution, not yet for performance acceptance.

The first native run found two older collection tests that still required zero
stable copying before oversized-node rejection. The approved stable-only
contract instead permits bounded private prefetch before rejecting the header.
The reviewed [test-only correction](../2026-10-17-metadata/stable-only/tree-access-tests.patch)
(`68a6a4db570edfb3c45e241bc0e92f01bd1a65d35bc94a7094b4c713c1e8e25d`)
preserves the exact allocation-length error and decoder non-exposure. It adds
retained zero-copy/zero-lend coverage, requires exactly one stable preflight,
and tightens the maximum observed read from 65,536 to 4,032 bytes. Production
source is unchanged. The failed receipt is preserved. Independent reconstruction
of the eleventh patch and comparison of both manifests confirms that only
`collections/tests/tree_access.rs` changes; the other 303 inputs are identical.
The [current composition](../../archive/artifacts/2026-10-17-optimized-store/composition.json)
and [304-input refreeze](../../archive/artifacts/2026-10-17-optimized-store/qualification/source.json)
match the live tree and archive at manifest SHA-256
`3c2958079c5c31af2cd9348313a856bdf7eea2349098817c994bab708f8ae4ad`.
The [explicit lineage](../../archive/artifacts/2026-10-17-optimized-store/test-only-refreeze.json)
preserves the already measured point artifacts; final compilation must confirm
unchanged runtime inputs and Wasm identities. Qualification/benchmark execution
is released again after this test-only correction.

The [combined Map points](../../archive/artifacts/2026-10-17-optimized-store/points-comparison.json)
pass independent reconstruction: all 104 body rows improve across three exact
trials with matching outputs and memory. Stable insert median improves 12.60%
and hit/miss medians 29.94%/29.71%; retained insertion and lookup medians improve
about 1.6–1.8%. The two 90-file Map compiler closures, 336 archived build inputs,
actual Wasms, protocol/runner/PocketIC identities and owned cleanup were checked.
Inner counters improve in 101 rows; the three stable predicate-find last,
middle and miss cases each add 368 instructions (less than 0.001%). They must
remain visible despite their improved whole-body counts.
These point results do not establish broad-suite or lifecycle acceptance.

## Combined qualification and broad performance review

The combined candidate's [actual IC execution](../../archive/artifacts/2026-10-17-optimized-store/qualification/execution.json)
and [provenance](../../archive/artifacts/2026-10-17-optimized-store/qualification/execution-provenance.json)
pass independent review. All 304 frozen inputs match the archive and live tree;
both 293-input build guards match the freeze. All 51 artifacts, including 13
executed Wasms, match their archives and runner reports. The exact runner,
qualification-harness and PocketIC 16 hashes were checked. Both runners exited
successfully, their owned servers stopped, and their temporary directories were
removed. Native logs contain 972 passing executions across overlapping
configurations, three existing ignored documentation tests, and a separate seven
passing executions for the corrected tree-access tests.

The [SDK lifecycle receipt](../../archive/artifacts/2026-10-17-optimized-store/qualification/apps-report.json)
confirms actual cached-Store growth in both backings across three successful
messages, two repeated mutating-query discards, traps during a write frame and
after checked-out Store growth, exact stable-image and physical-capacity
rollback, retry, and further growth after a changed-binary KEEP upgrade. It also
retains callback cleanup, lease rejection, drained-upgrade and timer restoration
coverage. The failed SDK upgrade is a pre-upgrade drain rejection; the separate
low-level receipt covers late conversion rollback. These are distinct cases.

The [full 00:50 matrix](../../archive/benchmarks/results/2026-10-17-005041/merged/api.json)
passes independent reconstruction: 54 worker outputs merge into 6,012 verified
samples covering 2,004 cases, with three exact repetitions of counters, steps and
memory snapshots. Review checked 336 archived build inputs, 153 compiler inputs,
18 actual Wasms, the unchanged measurement protocol, runner and PocketIC, and
all worker cleanup receipts. The explicit one-test refreeze lineage preserves
the earlier Map point Wasm/compiler identities; the point artifacts were not
relabeled. All 972 population-memory comparisons are unchanged, including
allocated bytes and committed Wasm/stable capacities. These snapshots do not
measure allocation traffic or intra-call peak memory.

The [complete comparison](../../archive/artifacts/2026-10-17-optimized-store/comparison/api-comparison.csv)
contains 1,948 improved whole-body rows and 56 regressions: 45 RTree and 11
NodeStore. Inner counters improve in 1,683 rows and regress in 321; 265 inner
regressions are hidden by whole-body admission savings. Many are small fixed
costs, but the complete body-or-inner table remains necessary. All seven other
families improve every whole-body row; that statement does not apply to every
inner interval.

Material residuals include 100k RTree full paged scans: approximately 4.65–5.91%
more whole-body instructions retained and 8.23–8.56% stable for the larger-page
workloads. Result-limit-one scans add 2.79%/3.44%. RTree population adds
129,136,948 retained instructions (0.87%) and 260,427,981 stable instructions
(1.74%). The largest NodeStore percentage regression is 2.69% for a 100-entry
stable scan after removal; the remaining ten are at most 1.48%.

The [no-Actor A/B](../../archive/benchmarks/results/2026-10-17-no-actor/comparison/summary.json)
also passes evidence review. Its four 100k cohorts contain 106 cases with one
trial each, compared with the three-trial 00:50 medians. Only the reviewed Actor
patch was reversed: two runtime files and their tests change in the 336-input
manifest. Review checked 96 compiler inputs, four Wasms, six native passes,
matching runner/PocketIC identities and all cleanup receipts. All 76 population
memory comparisons are unchanged. This is a diagnostic screen, not another
full qualification or repeatability claim.

Removing Actor admission improves 32 body rows and worsens 74; inner counters
improve in 37 and worsen in 69. It reduces full RTree scan cost by approximately
0.63–2.78% relative to the combined candidate, but does not remove the larger
regression against the original baseline. Sparse controls worsen, including
RTree point misses by about 2.1%, and stable RTree population adds another
3,887,521 instructions. This supports keeping the qualified Actor proof rather
than exchanging broad call savings for a partial scan improvement.

Independent [restoration verification](../../archive/artifacts/2026-10-17-performance-candidates/no-actor/restoration.json)
confirms all 304 qualification inputs, 336 benchmark inputs, 18 original API
Wasms, 51 qualification artifacts, the API runner and compiler audit match the
qualified 00:50 candidate. No experimental pool machinery or alternate Actor
implementation remains in production. The rejected screen remains archived.

**Final recommendation: accept the restored candidate.** Correctness, exact
source/artifact provenance and broad benchmark qualification pass. The shared
changes produce substantial gains without increased measured memory, while
RTree paged traversal/population and the documented NodeStore/inner regressions
remain optimization work. This is a measured prototype selection, not a claim
of universal performance superiority or causal attribution for every delta.

## Acceptance criteria

Each measured variant must bind its baseline, patch/test hashes, compiler input
closure and installed Wasms. The workload, host runner, PocketIC and compiler
must remain matched or disclose the difference. Screens retain complete selected
cohorts and correctness oracles; an isolated point win does not justify a general
performance claim.

Final selection requires the combined implementation's full collection matrix,
three verified trials, actual Wasm lifecycle qualification, and explicit
instruction plus allocated/reserved/Wasm/stable memory comparisons. Report all
remaining regressions, including smaller sizes and deletion, rather than hiding
them behind an aggregate case count. Fewer reads or modeled branch operations
are hypotheses about instruction cost, not a substitute for IC measurements.
