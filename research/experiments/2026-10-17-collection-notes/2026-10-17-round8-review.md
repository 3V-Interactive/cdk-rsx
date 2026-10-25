# Independent review: round eight

Baseline: `80b18c3`, with the accepted [114639 comparison](../../archive/benchmarks/reports/bench-2026-10-17-114639-comparison.md).
Production remains read-only to reviewers; the measurement owner runs builds and
benchmarks. Candidate source approval permits an isolated experiment, not final
selection. **Final recommendation: ACCEPT.** Exact selected source, the repeated
combined suite, native/static checks and all 27 fresh actual Wasms pass independent
review. The accepted scope is the four collection changes; rejected experiments
remain research only.

## Measurement boundary

Reporter `ff111383…c69fb` and baseline pin `29915129…a8483` pass independent
review. The reader is unchanged. The only directional allowance is the exact
previously approved workload-description string and its pinned old/new host
runner and source-manifest pairs. All other protocol, runtime, catalog, request
and numerical checks remain strict. Twenty baseline pins, the controlled
32-input host build and eighteen offline checks agree. The immutable 114639
control is not rewritten or generally normalized.

## Review boundaries

Hash growth hints must guide future growth without allocating the requested
capacity up front. A hint cannot establish allocation authority or override the
compiled codec/layout contract. Review covers empty, underestimated and oversized
hints, saved state and reopening, both placements, collision handling and clear.
Packed mutations remain a separate candidate so their costs are distinguishable.

Store allocation experiments reuse only facts established by successful
initialization and publication. Complete resource/allocation identities, extent,
pool promotion, free/retire/reuse and rollback remain the authority boundaries.
Generic pool growth must retain bounded slot geometry and ownership; it must not
give built-in collections special privileges.

Map object layouts must distinguish fixed object size from canonical wire size
through every read/write path and the schema fingerprint. Edits must preserve
callback rejection before mutation, reference occurrence accounting, cursor
revisions and variable-value fallback. Radix borrowed mutation steps may return
owned scalars, never a backing loan across a write; dense parent indexes are only
needed when child occupancy changes.

RTree removal-output reuse is reviewed for first-match traversal, budget/error
behavior, condense/reinsert ordering and consumption only after successful fill.
An early source inspection finds no algorithm change; exact frozen source and
targeted coverage remain required before release.

This review separates measured gains from remaining regressions, records
committed memory separately from temporary peaks, and preserve exact source and
artifact identities. No existing unrelated worktree is part of this review or
cleanup scope.

## Source releases

- Fresh ordinary-allocation admission: source `68b55ee5…fe09c6`, tests
  `dca00fd9…d0aef5` pass exact reconstruction and authority review. Seeding follows
  initialization and chain publication; promotion/free eviction and active
  descriptor admission remain. Four tests cover both placements, cold/new-scope
  reads, cache eviction, bounds, identity reuse, retirement and control promotion.
- RTree removal outputs: source `de1b02b4…3df9bd`, test `8abab28a…f57646` pass.
  Distinct caller-owned buffers are consumed only after success; failure exits
  before stale output use. Traversal, budget and condense/reinsert order remain.
  Overlapping rectangles force earlier misses before the target; image/cursor,
  rollback and reopen controls cover both placements. No duplicate corpus gate
  is needed for this output-location change.
- Packed Map edits: patch `1b473ce6…ff424` reconstructs four files exactly from
  `80b18c3`. Borrowed descent returns only a scalar location; callback rejection
  precedes mutation. The existing fixed reference-free profile preserves slot
  extents, representative-key ordering and zero-width revision publication.
  NodeStore delegates only for that compiled profile. Target-only decode counts,
  representative keys, rejection, stale cursors, zero widths and reopen are
  covered; object-codec generalization remains a separately measured candidate.
- Radix borrowed mutation: patch `70fee65b…dfb8f8` reconstructs both source/test
  files exactly. Prefix/node loans end before retaining, releasing or writing;
  structural changes alone materialize the node. The twenty-byte terminal write
  preserves prefix/children, and dense positions resolve against the unchanged
  admitted parent when a child is removed. Three tests cover terminal shapes,
  zero/all-zero objects, overflow prefixes, reference ledgers, decoder avoidance,
  rollback and stale cursors in both placements. Formats and public APIs stay
  unchanged.
  Test-only successor `30d1ba28…7805b` explicitly instantiates `[u8; 16]` in the
  terminal-shape fixture; the original inferred `[i32; 16]` correctly allocated
  an external value. Exact comparison preserves production and all assertions.
- Map object values: patch `5fd968fd…e6d53` passes exact reconstruction and
  independent codec review. Reference-free `OBJECT_SIZE <= 4096` selects the
  value representation consistently across publication, lookup, slots, cursors,
  structural mutation and schema identity; keys keep their wire codec and Rust
  ordering. Tests cover object-only and padded values, zero width, fallbacks,
  derived records, NodeStore and typed conversion. Combined patch
  `5d321f19…94f7` matches the two reviewed changes plus the required slot-encoder
  dispatch interaction; its tests are unchanged.
- Group-backed private-pool growth: patch `3b1af948…7d74` passes exact replay
  and authority review. Four-KiB slab geometry remains fixed; the new control
  layout uses Store format 10 without a legacy reader. Refill begins with no
  eligible fragments, and every grouped slab release returns either the whole
  merged extent or one largest fragment of at least four KiB. This preserves the
  global sixty-KiB free-fragment bound across partial chunks. Three tests cover
  sparse shrink, mixed ordinary/hinted calls, zeroing, reopening and retirement.
  Group and pool reserved-byte counters overlap and must not be added.
- Packed Hash mutations: production patch `68b540ef…a6ecc` reconstructs both files
  exactly. Borrowed routing returns owned facts before encoding and writes;
  count below 32 proves the final slot and bit-31 bounds. Stored representative
  keys and collision/external/split fallbacks remain. Checked or private batches
  publish payload and metadata together, with preflight and cursor revision
  publication. Tests cover full leaves, holes, collision promotion, object
  codecs, callback rejection and survivor data. The earlier unbuilt patch is
  preserved as research history.
  Native discovery then found the deliberate rejection escaping the outer
  `Store::write`, which correctly traps. Test-only successor `5a83a2cd…bbf37`
  asserts that error inside the scope and preserves all event/cursor checks;
  production is byte-identical. An incorrectly anchored intermediate test patch
  was rejected before build. The original failed native receipt remains.

- Hash growth hints: patch `37352f47…b0b4b6` passes exact replay and consumer
  review atop the approved growth patch. Saved `aux[0]` controls only future
  refill policy. Zero keeps ordinary allocation; a changed estimate publishes a
  revision, while an identical setter is a no-op. Comparisons and `max` avoid
  overflow. Recursive splits, collision promotion and replacement allocation all
  use the same admitted metadata policy. Tests cover lazy empty/sparse backing,
  extreme and underestimated hints, clear/reopen, cursor behavior and disposal.
- The separately authorized embedded-pool alternative `bc8a5b35…21cc3` also
  passes exact source/test review. Its private heads are confined to orders 4–7;
  no saved fragment reaches order 8. Active release maintains the same spare
  bound, and reclamation drains owned fragments before the control is freed.
  Public group admission still rejects pool controls. Here pool reservation
  includes materialized and spare bytes once; actual group counters are untouched.
  Four tests include deliberately reclaiming the control before later slabs.
  This is an alternative experiment, not a second selected implementation.
  Final successor `9be1ab95…586b3` changes only the authority comment; exact
  reconstruction confirms executable source and tests are unchanged.
  Direct-return successor `25c6e38a…d4e48` is separately source-approved: active
  release returns its already-unlinked coalesced extent directly and subtracts
  that reservation once. The extent includes the freed slab, so private spare
  bytes cannot increase. Retirement, layout and tests are unchanged; the
  measured rejection is recorded below.
- Optional packed/hint composition `3206748a…1f9d9` reconstructs four files
  exactly. Fitting writes remain allocation-free and preserve hint metadata;
  only the existing full/structural fallback computes refill policy. Both tests
  and the binding are unchanged from their reviewed inputs. Composition review
  does not substitute for either standalone measurement.

These releases authorize isolated native and performance gates only. Selection
and final combined qualification are separate.

## Completed standalone evidence

The [RTree 131508 comparison](../../archive/benchmarks/reports/bench-2026-10-17-131508-comparison.md) passes
independent numerical, memory, provenance and rendered-report review. Across
132 cases, both intervals have 36 improvements, 96 ties and no regressions;
all 7,920 operation and 120 population memory metrics tie. Improvements are
confined to removal operations. The candidate has one trial against three
control trials and 26 passing native executions. Final combined qualification is
recorded below.

The [Map packed 131802 comparison](../../archive/benchmarks/reports/bench-2026-10-17-131802-comparison.md)
also passes independent numerical, memory, provenance and report review. Its
1,098 cases have 138 improvements, 950 ties and ten losses in both intervals;
all 65,880 operation and 360 population memory metrics tie. The residuals are
retain operations: the largest relative body increase is twenty instructions
(0.001033%), while the largest absolute increase is 27,602 instructions across
98 full-retain calls. Native qualification reports 33 passing executions. This
is a one-trial standalone screen, not additive evidence for the final combination.

The [packed Hash 135116 comparison](../../archive/benchmarks/reports/bench-2026-10-17-135116-comparison.md)
passes full independent review: 522 rows yield 144 improvements, 306 ties and
72 losses in both intervals; all 31,320 operation and 240 population memory
metrics tie. Outputs and step snapshots match every control trial. Population
improves about 32.5–35%; the worst body residual is 164 instructions/0.08714%,
the worst inner percentage is 0.41333%, and the largest absolute loss is 17,680
instructions across 98 clear updates. Native 58, exact no-hint source, four
Wasms, source guards and cleanup pass. Selection for combined qualification is
reasonable, retaining the one-trial and scalar-profile limitations.

The [Radix 140600 comparison](../../archive/benchmarks/reports/bench-2026-10-17-140600-comparison.md) passes
full numerical and provenance review: 306 cases have 206 improvements, 90 ties
and ten losses in both intervals. Outputs match all three control trials, and
all 18,360 operation and 120 population memory metrics tie. Losses occur only
at 100 entries: population adds 78,697 instructions (2.6975% retained body),
insert32 adds 22,240 (1.4734%), and new put/insert/swap each add 695. At 10k and
100k there are no losses. Larger population, insertion and clear gains justify
combined qualification with that small-map tradeoff explicit. Native 40,
source/artifact identities and cleanup pass; the preserved initial failure and
exact type-annotation-only test successor do not change production source.

Object-only Map 135730 passes numerical/provenance review: 150 improvements,
948 ties and no regressions across 1,098 scalar cases, with unchanged committed
memory. Native 98 and source/artifact identities pass. Its separate record
companion also passes evidence review, but has eight regressions among 72
scenarios, all involving 100k-entry Record16 point operations or mutations.
Retained get adds 79,631 inner instructions (about 23.55% body); edits rise
21–35% depending on collection/placement. Full scans improve 30–31%, and allocated
bytes fall 32.62%, which is not a total-IC-memory claim. The largest three-trial
body range is 1.56%. The exact packed/object composition still has the retained
Record16 get increase of 79,631 instructions/about 23.56%; replacement remains
20.46% slower retained and 27.92% slower stable. The parent therefore rejected
both object profiles despite their scan and memory gains. Only packed edits with
the existing wire-value representation remain selected provisionally. The new
ordered Record8-to-Record16 qualification field consequently exercises generic
wire behavior, not the rejected object encoding. The combined ordinary and
record evidence audits now pass: 1,098 ordinary cases have 198 improvements,
890 ties and ten retain losses, with unchanged committed memory. All 432 record
observations and 72 scenario medians recompute, including six remaining Record16
regressions. The record scope is sequential population, one middle point key and
three repetitions. Exact final-source removal checks pass, as recorded below.

The minimal ordered-record lifecycle extension passes source review at patch
`699f26c0…e6b3cc` and readiness `e085f4a1…1d2310`. Its nine-file replay covers
derived Map edit/replace/put, late trap after scope finalization, independent
full-value oracles, retries, KEEP and typed V1-to-V2 conversion. With the selected
Map profile, these records use canonical wire widths 28 to 44 bytes; reported
object widths 8 to 16 describe codec capability, not stored representation.
Existing scalar tests exercise fixed slots. Fresh actual execution now passes,
as recorded below.

Fresh allocation admission 140751 passes independent evidence review but is
rejected. Its 2,940 cases have 28 improvements, 2,706 ties and 206 losses in both
intervals. All available committed-memory metrics tie; unavailable Bloom metrics
remain unavailable. Retained 100-entry RTree population rises 98,255 instructions
(3.4966% body); the largest absolute increase is 129,965,839 body instructions
for stable 100k RTree population. The greatest relative benefit is below 1%.
Native 128, exact source/artifacts and cleanup pass. The candidate and its test
are absent from final production source.

The first hint suite completed all 2,940 runtime cases but failed publication:
its frozen API inventory did not classify the two added policy methods. Reviewed
policy patch `117b7d1c…8b839` classifies exactly those methods outside ordinary
timing and preserves the full timed catalog. Native correctness is not described
as performance coverage. Recovery requires a separately reviewed, exact
publication lineage; the original shards, source manifest and failure receipt
remain immutable. Dedicated getter and changed/no-op setter timing remains a
final-gate requirement if the hint is selected.

That recovery is now independently verified. All 78 original shards reproduce
the same 2,940 cases: fourteen improvements, 2,638 ties and 288 losses in both
intervals. All 177,696 available operation-memory metrics tie; 324 remain
unavailable. The exact source/archive, 26 Wasms, runtime, requests and cleanup
checks remain intact, and the original failed receipt is unchanged. This is a
default-unhinted standalone screen, not a measurement of the hint's intended use.

The group-backed companion core passes source/artifact, numerical and lifecycle
review but supports rejection on performance. Relative to its ordinary policy,
100k population costs about 0.26% more, eight-map interleaved population 2.8–3.1%
more, and 100k clear 34–35% more. Query controls tie; a retained update get32 case
regresses 83.45%. All six late-trap/retry/KEEP cases pass. Its 324 core and 66
interleaved observations are separate from the ordinary suite's publication
failure and from the embedded alternative. The million-entry stage is not part
of this core audit.

Rare-size-class memory characterization matters: a large map-wide count can
request a large refill for a newly encountered class.
The free-fragment bound does not bound all warm/materialized per-class reserve.
The embedded core also lost its controls, and the parent rejected both hint
implementations. Their API, allocator-format and coverage changes will not enter
the product selection. The embedded rejection receipt passes independent source,
artifact, numerical and lifecycle audit: population rises 0.0653%/0.1413%, clear
13.16%/6.69%, and retained interleaved get32 83.45%; interleaved backing grows one
MiB. There are no point-read wins. All six lifecycle cases and cleanup pass.

A research-only sparse-class probe `9e78747f…4a1508` is source-approved after
correcting two boolean cardinality assertions to call `insert`, using the actual
`dispose` API, and correcting its raw-byte codec comment. It measures native
reserve and backing deltas, not IC instruction charges. Exact product restoration
is verified: Store, the locality adapter, scoped Hash binding and both coverage
files match `80b18c3`; Hash now contains only the separately reviewed packed
candidate, with no temporary growth/probe tests. The probe's twenty raw rows and
hash guards pass independent review. Each rare class reserves 64 KiB hinted
versus four KiB ordinary, with the same 4,352-byte allocated increment and zero
immediate backing-capacity growth. Five sequential classes add 307,200 bytes of
excess reservation per map; these overlapping statistics are not additive.

## Final selected source

Composition `b9a42aab…d0df7b` independently replays five reviewed patches against
`80b18c3` to exactly ten disjoint source/test outputs: RTree removal outputs,
packed Map edits, packed Hash mutations and borrowed Radix mutations. All 348
live and archived qualification inputs match source manifest `39856fd5…d705f5`.
The canonical crate change set is exactly those ten outputs. Store allocation,
pool and placement code, scoped Hash APIs, Map navigation and object-ABI tests,
and the ordinary coverage inventory match baseline. Rejected growth machinery,
automatic object-value profiles and fresh admission are absent. The separately
reviewed ordered-record qualification extension does not alter product layout.
The final gates below qualify this exact composition.

Fresh broad native/static evidence passes independent log review: 779 workspace,
four Shop V1, 167 Store-without-default-features and 303 Collections-without-default-
features executions total 1,253 overlapping passes, with three existing ignored
doctests and no failures. Exact log hashes match the build receipt. Formatting,
codec contracts, source policy and Wasm contracts all exit successfully.

## Final evidence and acceptance

The [141508 combined comparison](../../archive/benchmarks/reports/bench-2026-10-17-141508-comparison.md) passes
independent numerical, source/artifact and rendered-table review. All 8,820
samples cover 2,940 cases with exact three-trial instructions, steps and memory.
Both intervals have 524 improvements, 2,324 ties and 92 losses. All 177,696
available operation-memory and 1,584 population-memory metrics tie; 324 and six
Bloom metrics respectively remain unavailable. All residuals are retained:
72 Hash, ten Map retain and ten 100-entry Radix cases. The worst is retained
Radix population, adding 78,697 instructions or 2.6975% body/2.7790% inner.
The combination introduces no new regression category. Single point-read
controls tie; committed snapshots do not establish transient peaks or dirty-page
costs. Standalone percentages are not additive.

The [shared lifecycle qualification](../../archive/artifacts/2026-10-17-round8/qualification/qualification.md)
passes on thirteen fresh Wasms: all 348 source inputs, 337 build guards and 51
manifest artifacts match their archives and execution identities. Both runners
exit successfully; exact SDK growth/query-discard/trap, async, conversion, KEEP,
backing-image rollback and scalability checks pass. Actor installation uses
4,103,450,701 instructions over three rounds. All owned workers are reaped,
servers stopped and temporary directories removed.

The separate fourteen-artifact audit also passes: twelve collection/conversion
Wasms and two selected-path Wasms execute twelve actual cases. Their frozen
sources, compiler closures and artifact identities match the selected source.
The added Map field checks exact values, late traps, retries, KEEP and typed
wire28-to-wire44 conversion; scalar packed paths are separately exercised.
Selected Hash split, partial clear/reference, packed Map and dense Radix controls
pass. Final dedicated states have zero active private slots, private bytes and
retired resources, retaining 84 KiB of reusable pool capacity. Full stable-image
checks and logical retained-state checks retain their documented distinction.

No correctness or evidence blocker remains. Accept the four selected mechanisms
with the measured workload limitations above. Current design prose agrees with
the source and keeps rejected hints, automatic Map object profiles and fresh
allocation admission out of the product.
