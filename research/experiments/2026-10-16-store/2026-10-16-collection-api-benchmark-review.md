# Collection API benchmark: independent review

Date: 2026-10-16. This review concerns the API expansion after the collection
crate split. Earlier benchmark evidence remains immutable and does not qualify
the expanded source.

**Source, correctness qualification and full benchmark review pass.** The focused
smoke and completed 6,012-sample aggregate pass independent numerical and
provenance review. No builds
or benchmark executions are run by this reviewer.
The review reads implementation, host oracles, reporting code and frozen
execution artifacts. Benchmark-only inputs have their own freeze and must be
reconciled with their eventual measured results.

## Scope and measurement design

The intended full matrix covers Map, Set, Deque, HistoryRing, AppendLog,
NodeStore, RTree, Cell and Blob, retained and stable placement, input sizes 100,
10,000 and 100,000, and three trials. Cell and Blob sizes mean payload bytes;
the other sizes mean populated entries.

[The runner](../../../bench/runner/src/bin/api.rs) installs wasm64 artifacts, populates
and verifies each baseline, then restores an identical populated canister
snapshot for each case. Optional preparation and postcondition checks execute
outside the measured interval. Bounded cleanup/copy cases may comprise several
messages; their instruction totals must equal the recorded steps.

[The common endpoint](../../../bench/common/api_endpoints.rs) times ordinary scoped
module access. Its outer interval includes root admission/finalization; its
inner interval includes field projection, dispatch, collection operations and
result consumption. Candid transport, snapshot management, host verification and
memory observations are outside these intervals. Read workloads are update
calls using immutable scoped access. These counters are not complete canister
message billing, elapsed time or cycle charges.

Host expectations use ordinary ordered maps, integer sequences, byte patterns
and geometric membership rather than the persistent collections under test.
Returned NodeStore identities receive an additional untimed lookup check.
Traversal output is bounded to counts/checksums or small pages; spatial
checksums are independent of tree order. Checksums provide practical result
validation, not a collision-free proof.

## Findings during source review

- Set's zero-budget clear originally declared zero normalization operations,
  which the runner would reject. The owner changed zero-item cases to one call
  and corrected metadata/construction units. No fictitious processed key is
  used to normalize an empty operation.
- The initial report validator trusted the runner's own `expected_cases` and
  configured matrix. Coherently removing a whole method variant, collection or
  dimension could therefore still produce a complete-looking report. The
  coverage checker now requires the exact default dimensions, with an
  explicitly named subset mode, and enforces a separate per-kind case catalog.
  Method coverage alone cannot detect a missing hit/miss or early/full variant.
- Non-Map state initially recorded placement from the compiled feature rather
  than the saved collection. Constructors now independently assert the actual
  placement of saved collection references before timing; copied destinations
  also receive untimed checks. The state counter remains explicitly named as
  declared placement, while installation establishes the underlying fact.
- Map metadata and NodeStore EOF rows need call units when no entries are
  traversed. Both findings have been corrected and checked in source.
- The initial source scanner could silently omit public functions with
  `const`, `async` or `unsafe` modifiers, and methods moved into nested source
  directories. Those omissions are fixed. Qualified iterator traits are
  recognized; other new trait implementations require review unless they are
  explicitly classified structural traits.
- The reporter now checks consecutive message memory boundaries and explicitly
  labels focused configurations. Run directories, source archives and result
  artifacts reject overwriting prior evidence.
- Calling the publisher directly initially bypassed independent API coverage
  validation. Publishing and check-only validation now require the same gate;
  its inventory, checker and scanned binding sources must match the measured
  source manifest. The coverage attestation binds the input hash and the exact
  checker/inventory are archived. Reports display and link the exclusions.

The source inventory must account for all scoped inherent methods, public
iterator helpers and overridden iterator trait methods. General Rust iterator
adapters are representative compositions, not an enumerable promise to time all
of `std::iter`. Constructors, value helpers, codecs and lifecycle operations
need explicit classification and setup/test witnesses; an excluded raw method
must not silently disappear from a claim about the public application API.
Read-only extraction matches 175 source declarations and 183 classifications:
174 scoped methods, one capability projection, four separately timed
constructors and four representative standard iterator compositions. Every
current per-kind catalog covers its required methods, including macro-generated
forward/reverse cursor helpers, without duplicate case names.
The current inventory explicitly separates the untimed setup constructors from
Map/Set construction workloads, and classifies geometry/identity helpers,
representation traits and rejection tests. Two constructor labels were
corrected to their actual names, `BlobBuilder::create` and `RTree::create`.
Sequence predicate workloads use loops over the fallible iterator; their labels
correctly identify iterator stepping rather than claiming to time the standard
library's `find`, `any` or `all` methods.

## Frozen correctness qualification

The [qualification record](../../archive/artifacts/2026-10-16-collection-api-expansion/qualification/qualification.md)
and [execution provenance](../../archive/artifacts/2026-10-16-collection-api-expansion/qualification/execution-provenance.json)
pass independent reconciliation:

- All 292 frozen source/configuration/harness inputs match both the live files
  and source archive. The manifest SHA-256 is
  `da4eb61337dfaefb3c1b7e58cd7b295ac6f8f7d55ca69b220e67ddcd6f4ea6e7`.
- Both 281-input application/IC build guards match before and after compilation,
  match the qualification guard, and are consistent with the larger source
  freeze. Four harness hashes embedded in reports match those frozen sources.
- All 51 report artifact hashes match archived and live files, including the 13
  freshly built Wasms actually executed on PocketIC 16. All 89 provenance
  records, covering 86 distinct paths, match recorded hashes and lengths,
  including both exact native runners and the server executable.
- Parsed native logs contain 602 workspace passes, four Shop V1 passes, 131
  Store passes without derive and 187 Collections passes without derive: 924
  overlapping executions, zero failures and three ignored documentation
  examples. This is not a count of distinct tests.
- Static-contract logs contain 86 rejected invalid programs and five valid
  controls. Wasm authoring logs contain three rejected programs and one valid
  control. Formatting and dependency/source policy pass.

The existing application/IC suite exercises root and nested conversion, alias
preservation, placement, reclamation, mixed-object mutations, async callback
recovery and rollback in both arenas. One actor conversion consumed
4,104,318,543 instructions over three scheduler rounds. A queued update waited
for V2, queries during the paused upgrade saw the old snapshot, and late failure
restored both backing images and the old executable. Retained byte equality
covers the exposed Store extent, not runtime state or spare Wasm capacity.

The added native tests cover reference-bearing bulk work in both placements
with reopening, callback mutation followed by cursor invalidation/fusion, and
the new raw/scoped operations. Actual compile-negative controls reject escaping
Sequence/Node ID iterators and mixing Set views from two distinct Store scopes.
Independent source inspection confirms that iterator state keeps the sealed
access capability private, query admission is reused only within that scope,
update iteration retains revision checks, and user-facing iterator steps return
owned results after the short borrow ends. No Store or SDK production-source
change is hidden in this API expansion, and no Store defect requiring a
collection workaround was found.

These 13 Wasms are application and lifecycle qualification, not a claim that
every expanded operation is instantiated in each binary. Broad operation
performance and benchmark-canister coverage are recorded separately below.

## Focused smoke execution

The [smoke report](../../archive/benchmarks/reports/bench-2026-10-16-204839.md) covers input size 100, both
placements and one trial. Its 668 samples contain 650 API cases plus 18
population cases and comprise 670 measured messages. This is explicitly a
focused configuration, not the pending 6,012-sample default suite. One trial
provides no repeatability evidence.

All 319 frozen input hashes match the source archive. The 18 archived Wasms
match the executed-artifact hashes and byte lengths; all 151 compiler-emitted
local dependencies occur in the freeze. All 179 inputs shared with correctness
qualification have identical hashes. Runner and PocketIC executable hashes
match. The published inventory/checker/generator match the smoke's input freeze,
and its coverage attestation binds the raw input hash and labels the subset.

The only input change between the smoke and full-suite freezes is the driver script setting
`POCKET_IC_MUTE_SERVER=1`: a detached PocketIC server had kept the shell's output
pipe open after measurement completed. I checked the exact archived/live diff.
No counter interval, canister operation or oracle changed. The full run uses a
new source freeze rather than rewriting the smoke evidence.

Raw arithmetic checks pass: counters are positive, inner intervals do not exceed
outer intervals, totals equal message sums, memory boundaries are continuous,
and output verification flags are present. The smoke has 13,360 named memory
rows, including 30 cases with negative net allocated bytes. Negative differences
remain visible. Independent numeric review reconstructed every instruction,
normalization and memory CSV value and verified all 668 instruction table rows
and 668 memory table rows. No smoke report blocker remains.

## Completed full suite

The [full report](../../archive/benchmarks/reports/bench-2026-10-16-205256.md) and its
[merged raw evidence](../../archive/benchmarks/results/2026-10-16-205256-parallel/merged/api.json)
pass independent review: 54 collection/placement/size cohorts, 2,004 case groups,
6,012 observations and 22,050 measured messages. Population accounts for 9,186
messages and API cases for 12,864. All three trials reproduce exactly for every
nested request, output, counter and memory field. This deterministic result is
not a claim about wall-clock latency or different key/payload distributions.

The 319-input freeze has SHA-256
`0378bc63e2aeb23b4349ec89becc68fcfa52fbef48761277639ab0a4cff9b1ee`.
Every archived input matches the manifest embedded in the raw data and the
before-build manifest. All 18 compiler dependency records match their actual
dep-info files and account for 151 distinct local inputs. All 18 executed Wasm
hashes and lengths agree. The actual runner and PocketIC executable hashes match
the recorded provenance. After publication, `bench/run.sh` was changed to wire
the parallel launcher into future runs; independent comparison finds that sole
live difference among the frozen inputs. This later host-driver edit is not
represented as part of the measured freeze.

Execution combines 3,489 serial observations with 2,523 observations from
disjoint parallel PocketIC instances. Independent reconstruction selects 19
complete serial cohorts: Map 1,656, Set 1,080, Deque 666 and retained HistoryRing
at size 100 with 87. The interrupted final HistoryRing cohort contains 61
observations and lacks 26; all remain preserved and excluded. Eight successful
measurement shards supply the other 35 cohorts. Every final sample object
equals its selected original, with no duplicate identities, overlap, renumbering
or recomputed observation. The original serial document retains `running` status;
only the complete aggregate is published as complete.

The additional parallel Map control contains 184 observations at size 100,
one trial in both placements. Every field exactly equals the corresponding
serial trial. Its 12.446-second process interval overlaps all four other workers
in the successful retry. Both control Wasms match the serial artifacts. The
control is excluded from the 6,012-sample matrix. Five workers in each of two
attempts failed during PocketIC instance creation with long temporary paths,
before those workers produced measurement files; their logs and execution
records remain archived. Short temporary paths resolved
the Unix-socket length failure. The archived cleanup record accounts for 40
driver/server identities, all exited or zombies.

All 43 source/archive evidence records match their recorded hashes and sizes,
including original inputs, orchestration tools and control artifacts. Merge
provenance is preserved inside published `provenance.json`; the review caught
and corrected its initial omission from that publisher output. The aggregate
is 86,464,995 bytes with SHA-256
`820b56a4fd8623569051edfa947f06322434c2d2695ac9b4338cfa63dc3953ab`.

Independent numeric reconstruction verifies every exported CSV row: 2,004
instruction summaries, 6,012 samples, 22,050 message steps, 120,240 memory
observations and 40,080 memory summaries. Both Markdown reports contain the
correct 2,004 instruction rows and 2,004 memory rows, with 182 timed method labels
and 11 explicit exclusions. All links resolve. Coverage binds the exact raw,
inventory, checker and scanned sources. Body/inner boundaries, service dispatch,
bounded message totals and committed-memory limitations are stated accurately;
messages are not confused with IC deterministic time-slicing rounds. No report
or provenance blocker remains.

## Bulk-clear investigation

The separate [bulk-clear investigation](2026-10-16-bulk-clear-investigation.md)
also passes source and selected-data review. All 18 completed Map clear trials,
the six displayed instruction rows, memory figures, percentages, source hashes
and the cited individual sample hash match the recorded evidence. The note
accurately records that the suite was unfinished when it was written. The proposed synchronous
identity-preserving resource reset is consistent with current ownership and
allocator rules if it drains references and backing storage before returning,
preserves incoming attachments and disposal policy, invalidates pool caches and
publishes fresh collection metadata. It remains an unimplemented proposal;
bounded prefix removal and whole-resource reset are distinct operations.

## Memory and evidence requirements

Committed before/after snapshots distinguish Store occupancy from grow-only IC
capacity. Per-trial differences must be computed before aggregating trials.
Missing metrics remain unavailable. The greatest recorded committed snapshot
is not an intra-call peak; net occupancy is not allocation traffic. Pool/group
reservation counters overlap other totals and must not be summed as independent
memory consumption.

The completed audit reconciles the per-case matrix and method labels with timed
source calls, source/archive hashes, executed Wasms, runner/toolchain provenance,
raw steps, summaries and report tables. The focused smoke and parallel control
remain explicitly distinct from the complete suite.
