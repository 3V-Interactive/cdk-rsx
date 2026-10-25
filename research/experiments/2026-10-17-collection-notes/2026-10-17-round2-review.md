# Independent review — optimization round two

Baseline: `d8635bfe951e98561d0b25703155a030d6e7054d`, the accepted
[00:50 matrix](../../archive/benchmarks/reports/bench-2026-10-17-005041-comparison.md).
The [frozen baseline receipt](../../archive/artifacts/2026-10-17-round2/baseline.json)
identifies the full API and Map point controls. Earlier 23:40 results are
historical context, not this round's comparison baseline.

Review is independent of implementation and execution. Reviewers make no
production edits or builds. Source approval permits measurement; it does not
establish a performance win or replace final combined qualification.

**Final recommendation: ACCEPT the four-change optimization composition measured
by `014045`.** Exact source, native/static checks, actual IC lifecycle receipts
and the complete benchmark matrix pass review. Eighteen workload regressions
remain explicit below. The four new collections are a separate, later source
and qualification phase.

## Initial findings

The accepted baseline has 56 whole-body and 321 inner regressions against its
predecessor. Material residuals are concentrated in RTree paged traversal and
population, with smaller NodeStore regressions. Most other inner residuals are
small fixed costs hidden by reduced surrounding scope work. These are measured
workload differences, not attribution to individual helpers.

Full paged traversals perform repeated page materialization inside one measured
message. Removing node admission work may help, but does not by itself prove
that allocation, scratch traffic or generated code is responsible. The previous
no-Actor screen improved some scans while worsening most selected calls;
restoring unnecessary catalog work was not selected as a remedy.

The main review boundaries for this round are:

- Mutable allocator links cannot inherit the lifetime proof of immutable
  metadata-location caches. Detached extents, coalescing, zeroed reuse and
  incarnation/live-start authority must remain consistent.
- A bounded cache can reduce allocator traffic while increasing stack size,
  initialization or accessed memory regions. Its representation and eviction
  policy need measurement across sparse and dense workloads.
- Private descendant access must start from an admitted collection. Persisted
  cursors must validate resource identity and revision before consuming private
  links; mutation/free/reuse cannot leave an admitted cursor usable afterward.
- Cache borrows must end before invoking callbacks that can perform nested
  reads. Direct payload borrows cannot overlap mutation or backing growth.

These are proof and measurement questions, not a request for repeated runtime
checks. Compiled format facts should remain compiled, and third-party collection
authors must retain the same usable Store interface.

## Source reviews

| Candidate | Review | Exact patch SHA-256 |
| --- | --- | --- |
| [Ordinary-read code generation](../2026-10-17-round2-read-codegen/candidate.patch) | Pass; released for measurement | `45636ce31987502eb79e04d55d05b54b1667a33a9c380cdf7200c7af78bab6aa` |
| [RTree private descendants](../2026-10-17-round2-rtree/candidate.patch) | Pass; released for measurement | `7b82022cd4d74ed34bb73e408e211b33b5da8728eacff0ad93aad16572b1ae3d` |
| [Four inline cache entries](../2026-10-17-round2-cache/inline-four.patch) | Pass; released for measurement | `482b70a51c98cdbb3e78884ca6bffa8e0adfc4ecac720ef3783935a0410fe44c` |
| [Scalar decoder inlining](../2026-10-17-round2-scalar-inline/source.patch) | Pass; released for measurement | `efd72f68d8c2fce10813fee0bf4d9efbbcc525ba547a844603beeb55827655c8` |
| [Scoped sequence reads](../2026-10-17-round2-sequence/source.patch) | Pass; released for measurement | `3eb0ec02dab0f18f291092b625dda2881c2bf42f84f9f0b65407482654f4cf5d` |
| [Compact immutable admission cache](../2026-10-17-round2-cache/compact-read/compact-read.patch) | Pass; released for measurement | `021ba7bbd704005defe0e95ec198a307ae28fae7b57942171aa52cd37b5eade1` |
| [Allocator predecessor stripes](../2026-10-17-round2-allocator/candidate.patch) | Pass; released for measurement | `f53d9d9f27df673c9f909a14e8e86e16f36642295260b0d76a6bdc0a4d944d93` |

The first candidate adds only `#[inline(always)]` to `live_arena` and
`decode_block`. Two reviewers verified the immutable-baseline patch. Executable
Rust statements, checks, public interfaces, persisted layouts, cache lifetime
and callback ordering are unchanged. Generated Wasm may nevertheless change in
size, instruction scheduling or memory accesses; source equivalence does not
establish that it is faster.

RTree descendants reuse the existing private Store interface after checked root
admission. Every decoded cursor frame independently starts without admission;
checking one frame does not authorize another pending decoded frame. Resource,
owner, revision and query checks remain before traversal. Private accesses cover
initialized 400-byte node allocations, and mutation retains revision publication
and checked frees. The transient admission bit is never serialized; compact
frame counters are bounded by compiled fanout/depth. Focused tests exercise
current-revision forged foreign, short and reused frames, pending forged frames,
in-memory stale/cross-store cursors and small-page codec/reopen behavior. The
two-file patch reconstructs exactly from the baseline. Existing cursor equality,
condense and rollback tests remain part of qualification.

The cache candidate changes the existing inline capacity from one to four; it
adds no cached fact or lifetime. Immutable Store-level addresses stay separate
from mutable scope-local admissions. Removal fills inline vacancies from the
spill map, preserving uniqueness and the invariant that a nonempty spill implies
a full inline array. Existing invalidation paths remain unchanged. Reviewed
[focused tests](../2026-10-17-round2-cache/inline-four-tests.patch), SHA-256
`d848240d0bbf96d9004b941ca577b6dfe09317029de5b28f750e21b5c1a112ba`,
cover pinned, evicted and still-cached spill entries, nested reads, reuse and
retirement with both direct and copying backings. Reported native `Read`/`Write`
sizes grow from 704/704 to 2,432/2,216 bytes; `Store` grows from 184 to 328.
These are native type sizes, not measured Wasm peaks or evidence of a performance
win. Cold initialization and broad-workload costs remain part of its screen.

The separate compact-read patch stores only admitted length and flags in the
immutable scope's block cache. Both ordinary and cold stable paths retain the
same full admission before caching; object access still rejects control flags.
Write caches and invalidation are unchanged. Review verified all eight hunks
against the immutable baseline and their composition with the inline-four patch.
The focused test patch
`98c2f5b298605c8b7368aa630f0253d2747a694f2b5614c246449fb0e4cf6262`
covers cached bounds and control-allocation rejection in both placements.

Scalar decoding adds one compiler attribute to the existing safe `get64`
function. Two reviewers verified the sole attribute addition; its slicing,
conversion and bounds behavior are unchanged. Static call-site counts are code
generation evidence, not instruction attribution.

Sequence views own a bounded header/radix-window cache, with no Store interface
or persisted-format change. Only the existing sealed immutable scope permits
reuse without metadata admission; update views re-admit typed metadata and
discard cached links on revision mismatch. The cache borrow ends before value
decoding while the encompassing read still excludes mutation. Full radix windows
are initialized allocation bytes. Views deliberately become non-`Copy`; ordinary
method syntax stays the same. This increases per-view storage and first-lookup
copy size, which the screen must measure rather than treating caching as an
automatic improvement.
Reviewed [sequence tests](../2026-10-17-round2-sequence/tests.patch)
(`2d990804a609210f49a6e01ce522846ed6e65e2a678f958f68300cc1d2ac2185`)
cover alias mutation, reuse, empty/refill and Ring/Log positions. The
[retirement supplement](../2026-10-17-round2-sequence/supplemental.patch)
(`515c3880f781473a4577219603659f8ea7d8e6d9da196451871d31b42fd52700`)
warms all three views, replaces their owning attachments and retires/reclaims
the old resources. Cached views must still reject them in both placements.

Allocator predecessor stripes move later arenas' mutable backward links beside
their buddy metadata, keeping each band's bootstrap arena inline. All predecessor
read/write sites route consistently; these contents remain uncached. Independent
live bits and incarnations still authorize headers, so stale interior side words
cannot revive an allocation. Detached free heads already have zero predecessors;
initializer callers need no duplicate zeroing write. Free-list insertion still
resets new starts. Delayed growth exposes only existing arena data, and future
stripes are zero-initialized before their arenas become usable. Review checked
mixed inline/side list mutations, coalescing, groups, retirement/reopen and
metadata/gap rejection tests. This deliberately changes Store format 9 to 10:
an unreleased prototype reset, with no old-format adapter or migration path.

## Reviewed measurements

The [ordinary-read screen](../../archive/benchmarks/results/2026-10-17-round2-read-codegen/comparison/summary.json)
passes independent evidence review. Across 470 complete selected cases, 396
improve in both body and inner instructions; 74 Deque controls are unchanged and
none regress. All 228 population-memory comparisons are unchanged. All 104 Map
point cases improve in both intervals with three identical trials and matching
outputs/memory. Ordinary point median gains are small: approximately
0.026–0.050% retained and 0.048–0.150% stable. RTree 100k full paged scans improve
approximately 0.64–0.76% retained and 1.36–1.62% stable; population improves
0.51%/0.85%. Sparse controls also improve, so this screen finds no sparse/scan
tradeoff.

Review verified the explicit 00:50 controls, sole `storage.rs` source delta,
approved patch, 336 archived inputs, 117 compiler inputs, eight actual Wasms,
88 native passes and all cleanup receipts. Candidate RTree Wasms eliminate the
two helper calls; the retained artifact is 188 bytes smaller. The source and
measurements support including this candidate in combined qualification, not
accepting it as a separately qualified final implementation.

The [RTree screen](../../archive/benchmarks/results/2026-10-17-round2-rtree-access/comparison/summary.json)
passes independent review against 00:50: 101 of 132 cases improve in both
intervals, while 31 controls add 20–328 instructions. The largest percentage
residual is 0.314% body/1.761% inner. All 114 population-memory comparisons are
unchanged. At 100k entries population improves about 40% retained/39% stable,
full paged traversal about 47–75%/41–71%, windows about 10%/13%, and point hits
about 9%/12%. These are combined effects of private descendant access and compact
transient frames, not isolated attribution to a single check. Review verified
the exact two-file patch, 337 archived inputs, 89 compiler inputs, two Wasms,
28 native passes and six cleanup receipts. No unrelated Map rerun is claimed.
This supports the shortlist, subject to combined qualification.
The full paged workload retains its cursor in memory inside one update, so frame
proofs survive between pages. Decoded client continuations intentionally lose
those proofs. These gains do not establish identical speedups for separate
client query calls.

The [inline-four screen](../../archive/benchmarks/results/2026-10-17-round2-inline-four/comparison/summary.json)
passes evidence review but supports rejection. Of 892
API cases, 235 improve whole-body cost and 657 regress, despite 801 improving
internally. Every one of the 104 Map point body rows regresses. All 418 memory
comparisons are unchanged. Ordinary lookup measurements add 6,249 retained or
6,514 stable instructions outside the inner interval while saving 620/371
inside it. This establishes additional surrounding-scope cost, not that stack
initialization alone caused it; construction, destruction and layout remain
possible contributors. Review verified the exact source/test patches, 337
archived inputs, 139 compiler inputs, 14 Wasms, 168 native passes and 22 cleanup
receipts. The candidate is rejected; no inline-width tuning is implied.

The [compact-read screen](../../archive/benchmarks/results/2026-10-17-round2-compact-read/comparison/summary.json)
passes evidence review: 505 body rows improve, 310 are unchanged and 77 regress;
inner counts are 509/310/73. All 418 memory comparisons are unchanged. Map points
show 80 improvements and 24 unchanged cases in both intervals, with exact
three-trial repetition. Inserts are unchanged; lookup medians improve about
0.17–0.46%. Several RTree 100k paged cases improve 23–25%, but this overlaps the
private-descendant work and cannot be added to its standalone gains. Residuals
include retained NodeStore 100k prefix/middle scans at +2.06%/+1.38%, paged scans
at +0.71%, and small stable Map reverse-page increases. Review verified the
original one-entry inline cache, exact source/tests, 336 archived inputs,
139 compiler inputs, 14 Wasms, 165 native passes and 22 cleanup receipts.
Combined evidence must decide whether these tradeoffs remain worthwhile.

The [sequence-view screen](../../archive/benchmarks/results/2026-10-17-round2-sequence-windows/comparison/summary.json)
passes independent evidence review and supports rejecting the default cache.
Of 588 cases, 24 improve and 564 regress in both instruction intervals; all
342 population-memory comparisons are unchanged. The useful gains are the
18 indexed-batch rows, approximately 4–29% retained and 12–23% stable. The other
six improvements save only ten instructions on Deque tail pages. Every single-get
control regresses, including approximately 1.10% body/1.65% inner at 100k.
Review matched the exact source, initial tests and retirement supplement,
336 archived inputs, 104 compiler inputs, six Wasms, 58 native passes and all
18 cleanup receipts against 00:50. No Map rerun is claimed. This result rejects
putting the cache in every ordinary view; an explicit batch operation remains
only a possible future experiment.

The [scalar-inline screen](../../archive/benchmarks/results/2026-10-17-round2-scalar-inline/comparison/summary.json)
passes independent evidence review: all 470 API cases improve in both intervals,
all 228 population-memory comparisons are unchanged, and all 104 Map point rows
improve with exact three-trial repetition and unchanged outputs/memory. Ordinary
insert, hit and miss calls save exactly 304 instructions. Their median body gains
are approximately 0.046–0.087% retained and 0.048–0.150% stable. Review matched the
sole attribute addition, 336 archived inputs, 117 compiler inputs, eight Wasms,
88 native passes and 12 cleanup receipts. This supports combined qualification;
it does not turn a standalone screen into full lifecycle qualification.

The [allocator-stripes screen](../../archive/benchmarks/results/2026-10-17-round2-allocator-stripes/comparison/summary.json)
passes evidence review and supports rejection. It reports 476 wins and 88 losses
in both intervals, but 464 wins save only 1–9 instructions and two more save 25.
NodeStore 100k single removal improves 17–18%; 10k insertion worsens 17–19% and
100k removal batches worsen about 2%. Map population adds roughly 30 million
instructions. The 104 point cases have 96 tiny wins and eight split/batch losses;
ordinary insert/hit/miss save only two instructions. Of 266 population-memory
comparisons, 84 change: bootstrap workloads save 256 KiB retained or 512 KiB
stable total capacity, while larger Map/Set/NodeStore workloads add 1.75 MiB
retained or 1.5 MiB stable total capacity. Allocated bytes/blocks and group
reservation stay unchanged. Review verified the two-file source delta,
336 archived inputs, 132 compiler inputs, 12 Wasms, 165 native passes and all
14 cleanup receipts. The count of improving rows does not justify this
layout's workload tradeoffs; format 10 is excluded from the selected source.

## Selected source

The selected [four-candidate composition](../../archive/artifacts/2026-10-17-round2/combined/composition.json)
passes exact reconstruction review at composition SHA-256
`4b81f03049728bab59b43b0ef1ee971573791102e57762141af37864465c8e8c`.
Applying its five approved patches to `d8635bf` in memory reproduces the live
`storage.rs`, `spatial.rs` and new `spatial_private.rs` exactly. All 305 frozen
inputs match both live files and the archive under source-manifest SHA-256
`84a51fce980c451a0e232daed0e8aa0f8d8f83979f96c6f121c01fb31c26b6b1`;
every other `ver1` input matches the baseline. The composition retains format 9
and the original single inline cache entry. Allocator stripes, default sequence
views, inline-four and the separately developed new collections are absent.
This establishes the source identity used by the completed qualification and
measurements below.

The combined [Map points](../../archive/artifacts/2026-10-17-round2/combined/points-comparison.json)
pass independent evidence review: 312 samples cover 104 cases, all improving in
both body and inner intervals with exact three-trial repetition and unchanged
outputs/memory. Ordinary insert/hit/miss median gains are about
0.08%/0.30%/0.34% retained and 0.10%/0.77%/0.76% stable. The point freeze's
337 inputs, exact installed Wasms, runner/server and cleanup receipts match the
selected composition; its 189 overlapping qualification inputs agree exactly.
No new-collection fixtures are mixed into this result.

The [full matrix](../../archive/benchmarks/reports/bench-2026-10-17-014045.md) passes independent review against
`005041`: all 6,012 samples cover the complete 2,004-case catalog with three exact
repetitions. Body and inner counters improve in 1,986 cases and regress in 18;
there are no inner-only residuals. All 972 population-memory metrics are unchanged.
Review reconstructed the raw/CSV arithmetic, complete per-step outputs and memory,
54-worker merge, 337 archived inputs, 153 compiler inputs, 18 installed Wasms and
54 cleanup receipts. Full-suite and point Map Wasms/source match exactly.

The remaining losses are nine Map and three Set reverse-page rows, adding at most
748 instructions, and six retained NodeStore scans. The largest percentage loss
is the 100k prefix scan at +1.907% body/+2.575% inner; the largest absolute loss is
the 100k 256-result paged scan at +952,190 instructions/+0.7124% body. All 132 RTree
cases improve: 100k population by about 39–40%, and same-update full paged searches
by about 41–74%. Of the 1,986 improving cases, 1,787 improve by less than 1%.
These workload results do not define a single application-wide speedup.

The [actual qualification](../../archive/artifacts/2026-10-17-round2/qualification/qualification.md)
and [execution provenance](../../archive/artifacts/2026-10-17-round2/qualification/execution-provenance.json)
also pass independent review. Native logs reproduce 982 passing executions across
overlapping configurations, with three existing ignored documentation cases.
Static contracts and wasm64 contracts pass. All 305 live/archive inputs, 294 build
guard entries, 51 archived/reported artifacts and 13 actual Wasms match their
receipts. Exact harness, runner and PocketIC identities match; both owned execution
trees stopped and their temporary directories were removed.

Lifecycle receipts substantiate root/app upgrades, SDK growth across messages,
discarded growth queries, live-frame/checked-out Store traps, both-backing rollback,
nested conversions and reclamation. Actor installation consumed 4,103,734,841
measured instructions across three observed rounds; queued updates waited and late
failure restored both backing images and the previous binary. High-address probes
cross 4 GiB without claiming populated-capacity throughput. Matching-geometry
nested reads cost 1,038,418 instructions with and without retirement backlog.
The DTS evidence concerns installation/upgrade, not ordinary update methods.

Final [comparison-document](../../archive/benchmarks/reports/bench-2026-10-17-014045-comparison.md) review verifies
126 rendered API rows including every residual, 16 point rows, 54 population rows
with 216 memory pairs, and all 18 family totals against the reviewed CSVs. All
50 local report links and 33 listed input hashes resolve and match. Current
architecture/verification documents correctly identify this accepted source and
its limits; historical and new-collection evidence remain separate.

## Diagnostic source review

The fresh profiler's final 225-input source manifest is
`78bc2e4012d916086ac06d8c78f5fc45fe8b64488c752fdc1b8323827845f79e`.
Independent review matched all live and archived inputs and verified the only
prebuild change: Cargo.lock adds the local RTree benchmark package, with no
existing or external dependency changes. Instrumentation reverses to the exact
`d8635bf` runtime sources. The corrected collector detaches its state before
allocating output, avoiding the historical allocator-hook aliasing defect.
The 117-sample launcher changes only its experiment path and expected count
from the previously reviewed launcher; source/artifact guards and owned cleanup
remain intact. This approves diagnostic execution, not production-cost
attribution. Phase-only workloads have no ordered trace; disabled trace output
must not be reported as zero accessed pages.

The [completed diagnostic run](../../archive/artifacts/2026-10-17-round2/profile/execution.json)
passes independent source, artifact, compiler-closure and raw-ledger review:
117 samples cover 13 workloads, three modes and three identical repetitions.
All diagnostic calls report zero overflow, unfinished spans and dropped events.
The 39 profiled calls reconcile both ledgers; all 2,868 phase CSV rows match the
raw data. The 27 trace-enabled calls contain 2,454 valid events, and only those
calls appear in the separate footprint report. All 117 recorded requests and
outputs match their exact ordinary cases. All 234 before/after snapshots match
the complete recorded memory metrics, including Wasm/stable capacities and all
Store counters. The profile omits a redundant total-capacity field; its derived
sum matches that baseline field in every case. Review checked ten actual Wasms,
106 distinct compiler inputs, exact runner/server hashes and owned cleanup.

Instrumentation materially changes instruction cost: profiled/prepared-control
body overhead spans 19.5–109.2%, including 109.2% for the retained RTree full
scan, 80.8% for the stable full scan and 58.4% for Deque indexed batches.
Prepared controls remain within approximately −0.59% to +0.49% of the ordinary
baseline. Thus the traces support path/address hypotheses and gross
instrumented attribution, not production phase shares or candidate selection
without ordinary measurements. This limitation is separate from the repaired
collector's correctness.

## Evidence requirements

Every screen must identify its exact baseline, isolated source patch, tests,
compiler inputs and installed Wasms. One-trial screens are exploratory and do
not establish repetition. The final selected composition requires the full
three-trial collection matrix and actual IC lifecycle qualification. Inspect
both body and inner counters, absolute costs and committed memory, keeping all
residuals visible rather than selecting favorable points.

The baseline Map points predate a test-only refreeze. Their original identity
and strict one-test lineage must remain visible; new candidate points should
match their final runtime/compiler inputs directly. Existing historical
artifacts and reporting helpers remain unchanged.

The isolated [round-two reporting adapter](../2026-10-17-round2-reporting/report-final.py)
passes independent review at SHA-256
`31318246fce168bf87b9826175e2605579a85c9448677d92a471294aaa9aadb2`.
Its historical test-only lineage exception applies only to baseline points;
new candidate inputs require exact runtime/compiler, Map Wasm and server
identity. Negative checks reject reversed comparisons and old baseline source
presented as a new candidate. Historical reporting helpers remain unchanged.
Successor `fc9e56dffa37c5a44fb23c45981f9f4279b106a2ad20257dbb94e83e1ddce1bf`
adds only the RTree in-memory-pagination scope sentence. Removing that sentence
exactly reproduces the reviewed predecessor hash; validation and data logic are
unchanged.

The separate no-Map screen report helper
`c948698ef23163afafdee30310d45203a62ab0e5b359570f61d1d7d480fb44e2`
also passes independent review. Its rendered sequence report contains all
564 residual rows and 342 unchanged memory rows, states the one-trial/no-Map
scope and retains baseline, source, compiler and receipt checks. Historical
helpers remain unchanged.
