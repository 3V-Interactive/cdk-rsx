# Store, collections and cdk-rsx qualification

The historical [public Candid integration](../../rrt/research/optimized-candid-adoption-2026-10-19.md)
has fresh production RRT/HRRT heavy-sixteen measurements, differential codec
tests, standalone no-patch dependency checks and an actual codec lifetime/KEEP
fixture. The populated application screen compares 96 intervals / 856 updates
per build at sizes 100 and 100,000: identical business outcomes, no instruction
regressions in measured rows and an unchanged independent upstream control.
The complete source, artifact and lifecycle boundaries are in its
[qualification packet](../../rrt/research/qualification/optimized-candid-production-2026-10-19/README.md).
These receipts predate public Wire and do not qualify the new public protocol.
The current native SDK gate covers bounded Wire encode/decode, exact metadata,
constructor validation and owned-argument contracts; actual public-call and
upgrade receipts must identify the new Wire source and artifacts.
The persistent RRT result retains its small completion-time regression; the
screen does not replace the historical full collection-API matrix below.

The current [compact-value and Reactor-body qualification](../../rrt/research/final-compact-body-qualification-2026-10-19.md)
pins the complete composed source, canonical artifacts, exact heavy 8/16-canister
and Chat work, and actual IC lifetime/upgrade checks. It retains the observer's
one-round scheduling change in full8 and Chat's small average-latency regression;
ordinary binaries determine completion time. The separate
[SDK regression screen](../../rrt/research/qualification/final-compact-body-sdk-2026-10-19/README.md)
covers 96 rows, 288 measured intervals and 2,568 calls with exact instruction,
outcome and reported-memory equality to its qualified control. The final focused
native tests and broader component checks are recorded separately, not summed
into a claimed new full-workspace test count. Earlier receipts below qualify
their frozen sources, not every subsequent runtime change.

The earlier combined RRT memory checkpoint has a content-checked
[native SDK gate](../../rrt/research/perf-round1-sdk-combined38a2-native.md):
1,017 tests/doctests, zero failures and three ignored documentation examples.
The separate [focused gate](../../rrt/research/qualification/combined-native-content/receipt.json)
passes 35 Store tests and 129 Reactor/Rechain/Takt tests; these counts overlap
other test cohorts and are not a unique-test total. Its
[populated SDK endpoint screen](../../rrt/research/performance/sdk-combined-content-app-screen/README.md)
matches all 2,568 calls' actions, outcomes and inspected state without an
instruction regression. The [ranked-edge lifecycle campaign](../../rrt/research/qualification/perf-round1-ranked-edge/)
qualifies that individual format change. Full matched heavy eight- and
sixteen-canister RRT and populated Chat pass the
[combined performance gates](../../rrt/research/phase4-ic-results-2026-10-19/README.md),
with exact completed work and empty application/transport tails.
The [ValueSlot IC fixture](../research/experiments/value-slot-ic/README.md) passes
ten checks on the same compiled SDK inputs: inline and fallback ownership,
late-trap rollback, two changed-binary KEEP upgrades, same-size nested contract
rejection, stale copies and bounded reclamation. Its three canonical builds
take 61.865 seconds and its actual IC run takes 5.339 seconds. These lifecycle
checks are separate from throughput. The
[combined Takt lifecycle rerun](../../rrt/research/qualification/perf-round1-phase4-takt/README.md)
passes all sixteen unchanged checks in 7.943 seconds, using four canonical Wasms
and 326 unchanged source inputs. It covers typed conversion, absolute waits,
namespace/history preservation, definition and memory-contract rejection, callback
trap isolation, physical-handler lifetime and unresolved ReadOnly request
addresses across timeout, KEEP and late reply. Root independently verified all
24 canonical output hashes and all sixteen successful checks. The only captured
input difference between that frozen runtime and the integrated branch is the
separately tested provisional-builder refactor; compiled runtime inputs match.
The
[build-provenance audit](../../rrt/research/build-provenance-audit-2026-10-18/README.md)
distinguishes directly revalidated artifacts from historical dependency-origin
evidence. These results do not retroactively qualify older or different sources.

The [1 GiB runtime heap](../../research/2026-10-18-runtime-heap-1g.md) passes
the full native/static check: **1,517 Rust test executions in 275 groups**, no
failures and three ignored cases, plus tooling, architecture and actual wasm64
authoring probes. The [PocketIC qualification](../../research/experiments/2026-10-18-runtime-heap-1g/qualification.md)
covers 100–120 MiB populated allocations, async lifetimes, query discard, trap
rollback, reuse, post-upgrade zeroing, a sparse 900 MiB allocation, high retained
addresses and both old-geometry rejection layers. The
[matched application matrix](../../research/experiments/2026-10-18-runtime-heap-1g/bench-split/README.md)
passes 3,852 updates with identical outcomes and inspected state. RSX summed
complete-endpoint instructions change +0.00978%; the worst individual increase
is 344 instructions (+0.03002%). This is not a densely populated 1 GiB heap or
a rerun of every collection API workload. Earlier receipts retain their source
boundaries.

The preceding [compact runtime codec allocator](runtime-memory.md) passes the
[full native/static check](../../research/experiments/2026-10-18-candid-allocation/native-check.json):
**1,513 Rust test executions in 275 groups**, zero failures and three ignored
cases, counting repeated feature configurations separately. Build tooling,
authoring contracts and actual wasm64 compile probes also pass. Its
[actual IC lifetime qualification](../../research/experiments/2026-10-18-candid-allocation/codec-lifecycle.md)
uses two fresh wasm64 binaries and verifies decoded values across await,
interleaved compact exhaustion/fallback, query discard, traps inside and after
allocation scopes, reallocation, reuse, and changed-binary KEEP. That receipt pins
its SDK and fixture bytes; it is not a rerun of the subsequent Wire conversion. The
[matched application report](../../bench-2026-10-18-candid-allocation.md) keeps
complete endpoint instructions, capacity measurements and remaining regressions
separate from those correctness checks. The [matched broad gate](../../research/experiments/2026-10-18-candid-allocation/api-qualification/README.md) also passes all
1,024 cases across thirteen encoded families and both placements at size 100,
with identical outcomes and reported memory counters. Its summed whole-endpoint
instructions increase 0.2613%, with a maximum individual increase of 2.2627%;
these one-trial results retain all regressions.

The SDK now supports wasm64 canisters only. The
[removal record](../../research/2026-10-18-wasm64-only.md) identifies checks for
this revision: 1,509 native test executions across feature configurations and
ten fresh actual IC application artifacts, including upgrades and rollback. All
184 focused Map cases match the prior wasm64 instruction, cycle and memory counts.
Earlier dual-target receipts below remain historical evidence.

The preceding [integration review](../../research/2026-10-18-housekeeping.md) passes the full
native workspace: **942 tests in 161 groups**, zero failures and three ignored
examples. Formatting passes after correcting the inherited module ordering.
The locality diagnostic now handles coherent control-cache reads correctly;
Store algorithms and formats are unchanged. Separate tooling checks cover both
Wasm profiles, including real standalone builds and compile-time contract failures.
The new broad-suite observer passes 1,024 PocketIC cases across all thirteen
families and both placements at size 100, including original/observed identity,
184 cases across both 100,000-entry Map placements, and 184 wasm32 Map cases at
size 100. These are one-trial protocol qualifications, not a repeated full-matrix
performance comparison. A later test-only dependency fix also preserves all
361 Collections tests with default features disabled; Store's optional derive
feature remains disabled in that check.

The final [standard check](../../research/experiments/2026-10-18-housekeeping/final-check/receipt.json)
passes 1,510 Rust test executions in 275 groups, including repeated feature
configurations, plus the required static/build gates. A focused fresh retained32
control also passes raw access and three KEEP transitions; its body/cycle counters
remain distinct from complete endpoint measurements.

The historical [wasm32 option](../../research/experiments/2026-10-18-wasm32-option/runtime-qualification.md)
shared the modern runtime and Store with the wasm64 target. That option has since
been removed. Its platform,
Store and Collections passed **807 native tests in 115 groups**; the integrated
SDK, derives and Wasm tool passed another **80 tests in 20 groups**, with three
ignored examples. Authoring, codec contracts, Wasm compile-time contracts and
the SDK architecture checks pass with the pinned compiler. The build-orchestration
and concurrency tests also passed. These counts identify separate test scopes,
not repeated totals from the historical campaigns below.
The [integrated-check receipt](../../research/experiments/2026-10-18-wasm32-option/integrated-checks.json)
also records the corrected compiler invocation and the inherited module-ordering
format-check failure, separately from passing runtime tests.

Actual [wasm32 application qualification](../../research/experiments/2026-10-18-wasm32-option/apps32/)
and [wasm64 application qualification](../../research/experiments/2026-10-18-wasm32-option/apps64/)
use ten fresh canonical artifacts per target. They cover generated-root conversion
and KEEP, old-state recovery and fresh writes after rejected replacement, async
callbacks/timers, query growth discard, update growth rollback and the runtime
drain gate. The separate three-artifact platform fixture qualifies sparse retained
windows near the wasm32 limit, stable64 offsets above 4 GiB, collections physically
above 3 GiB and rejection of both cross-target KEEP directions. Neither fixture
establishes a densely populated multi-GiB graph or automatic cross-target conversion.

The [matched application benchmark](../../bench-2026-10-18-143100-app-targets.md)
uses identical source and requests on both targets, including 210,000 records
across three maps and complete endpoint counters. The
[representative Map campaign](../../research/2026-10-18-representative-map-traces.md)
adds 61,440 calls over three independent request seeds. The broad 13-family API
catalog now records complete endpoint counters as well as body/inner profiles;
its new protocol has separate qualification in the integration review. The
native-retained comparison remains component-only. Consult the
[harness coverage table](../../bench/README.md) before comparing them.

The [integrated retained optimization](../../research/experiments/2026-10-18-retained-upgrades/selected-qualification.md)
passed **791 native tests in 113 groups** and **ten fresh actual IC artifacts**.
The SDK merged in `c5bc5b7` is byte-identical to the measured `827e275`/`83ef596`
SDK. These runs cover retained layout/access changes, compatible KEEP, conversion,
physical-format rejection, failed activation and continued use of the latest
committed state. The public comparison contains twelve controls, 600 isolated
measurements and 4,608 consecutive updates; component-only measurements retain
their own source boundaries. The report preserves regressions and distinguishes
body counters from whole-call cycle debits. Test totals below describe earlier
scopes and are not cumulative counts for this revision.

The initial [direct retained collection implementation](retained.md) had a native
qualification: **799 passed test executions in 114 suites**, no failures and one
ignored example across Store, Platform, Store Derive and Collections. The
authoring, codec-contract and SDK static checks also pass. Coverage includes
100,000-entry native collections, segmented growth, reference models, direct
layout validity and padding, scoped-borrow compile failures, mixed stable/native
opaque modules, aliases, final detachment, reopen, rollback simulation and
bounded native Map value conversion. This count is not a rerun of every SDK
package or the older full benchmark matrix below. Its actual IC qualification
and comparisons are tracked separately in
[`bench/retained-native`](../../bench/retained-native/README.md).
The subsequent stable-wrapper conversion test also passes: one test exercises
four placement/budget scenarios with nested Map/HashMap conversions, shared
aliases, reopen at every bounded step and post-upgrade mutation. Its helpers
delegate to the existing engine; they add no point-operation checks.

The [initial actual IC run](../../bench/retained-native/benchmark-2026-10-18.md)
passed four fresh wasm64 artifacts and all 45 cohorts / 1,215 samples. All 289
SDK/benchmark input fingerprints matched before build, after build and after
execution. Lifecycle checks cover KEEP adoption, explicit native Entity layout
conversion, incompatible native ABI rejection with old-code recovery, writes
after upgrade, growth followed by trap rollback, actual query-write discard,
mixed stable/native modules, aliases and final-detachment reclamation. The
independent IC review verified the receipts. Public single-call and admitted
warm-loop results have different boundaries; neither this evidence nor the
same-algorithm heap control establishes universal standard-library heap parity.

The [consecutive-call follow-up](../../bench/retained-native/consecutive-2026-10-18.md)
adds 8,640 actual updates across the same 45 cohorts, with no intervening canister
diagnostics or snapshot resets within each 32-call sequence. All 1,215 isolated
samples reproduce the earlier counts exactly. Whole-update cycle debits are
reported separately from endpoint instructions. Additional matched Map controls
compare 32 ordinary lookups within one message against 32 separate calls; an
admitted batch remains a separately labelled measurement. These runner-only
changes reuse the exact qualified Wasms with verified compiled-input hashes.
The [key-distance follow-up](../../bench/retained-native/key-distance-2026-10-18.md)
also passes 192 isolated measurements and 1,536 consecutive calls across four
100,000-entry Map controls. Identical traces compare neighboring and widely
separated keys through ordinary lookups, with whole-update cycle debits recorded
separately. The unchanged heap lookup interval drops by exactly 80,000 instructions
after touching the same key within one execution; this does not measure physical
RAM residency or establish a complete memory-fault trace.

The selected [bulk-construction source](../../research/2026-10-18-bulk-construction.md)
passes all five final qualification phases: **1,388 Rust test executions**, 262
suites, three ignored examples, required static/feature checks and **30 fresh
actual PocketIC correctness Wasms**. The
[packet](../../research/artifacts/2026-10-18-bulk-migration/qualification.json)
pins all 361 SDK inputs to `08c42ef5…`, commands, logs, artifacts and process
cleanup. It preserves the earlier failed compile and superseded successful
correctness runs separately.

[Current API coverage](../../research/artifacts/2026-10-18-bulk-migration/performance.json)
contains 3,072 cases / 9,216 samples across 78 cohorts. Eleven families inherit
execution only after selected Wasms match the actual measured bytes; HashMap and
HashSet have a fresh selected-source canonical run. This is a disjoint evidence
selection, not a new single-run canonical publication. Matched ordinary-operation
preservation covers eleven families; Hash has a separate 480-row matched gate,
including exact later reads and memory. Small increases remain explicitly
recorded. Source-consuming migration and Hash regrouping are rejected experiments.

Dedicated actual IC gates cover ordered copies/Set merges, allocation-group
reuse, late-trap rollback and 128 MiB conversion in both placements. Fresh selected
Map artifacts match the measured migration artifacts exactly; their lineage is
explicit. Prefix instructions, full charged installation cycles, committed
memory and instrumented peaks retain separate scopes. See the dated report for
all residuals and the rejected experiments' reproduction patches.

The preceding [Store follow-up](../../research/2026-10-17-store-next.md) passes final
native/static checks: **1,349 Rust executions in 260 suites**, three existing
ignored examples, 95 negative build probes, isolated feature checks, 34 builder
tests and Wasm authoring checks. The shared 356-input source inventory is
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
This inventory covers a different set of inputs from the earlier 404-file
qualification inventories below. The complete
[matched benchmark](../../bench-2026-10-17-225442-comparison.md) also passes:
2,940 cases / 8,820 samples, 90 instruction cases lower, 2,850 equal, none higher,
with unchanged available committed-memory/capacity measurements. All 10,634
individual message-step positions have no increase. The tiny constructor savings
are a preservation result; migration and Principal-field gains have separate
fixtures. All **30 freshly built correctness Wasms** pass actual IC lifecycle
qualification, including root/nested conversion, KEEP, aliases, raw conflicts,
anchor disposal and sparse-address marker preservation above 4 GiB. Separate
final-source controls pass the 128 MiB conversion/late-trap oracle in both
placements, a fresh default-config stable upgrade and all four oversized Stack
cases. The [packet](../../research/artifacts/2026-10-17-store-next/qualification.json)
records the successful batches and cleanup. An earlier dedicated-collection
wrapper passed its runtime cases but failed the dependency-mutation guard; its
research-only pinned-lock fix and successful full rerun are recorded explicitly.
No SDK source changed for that retry; original receipts remain intact.

The preceding [populated-app trial fixes](../../research/2026-10-17-trial-fixes.md)
passed final native/static qualification with **1,329 Rust test executions in
249 suites**, three existing ignored examples, 94 invalid and seven valid codec
probes, three isolated Principal feature configurations and 34 builder tests.
The tested source is the 404-file inventory
`b2adedc802cc78ca6602f2f2705ecbc373388e0d9a6b7b6a8c9fc62fb6d2be05`,
including the format-10 shared free-head proof. All fourteen freshly prepared
application Wasms passed actual PocketIC installation, mutation, owner-local
conversion, KEEP, rollback and explicit maintenance completion. Both servers
were reaped. These are fresh format-10 to format-10 lifecycle checks, not a
migration from an earlier Store format.

The [final qualification packet](../../research/experiments/2026-10-17-trial-fixes/cleanup/final-format10/report.md)
records one research-wrapper failure explicitly. The initial top-level command
exited one because an inherited empty `CARGO_ENCODED_RUSTFLAGS` masked the unchanged
Wasm checker's intended flags. After unsetting both Rust flag variables in the
wrapper, the unchanged Wasm checker and the remaining recursive fixture passed.
The counts above combine those recorded batches; they do not claim that the
original top-level command exited successfully. No SDK source or oracle changed.

The earlier focused IC probe passed 21 semantic checks and 366 repeated timing
samples against preserved controls on the first fixed, format-9 source. Real
simultaneous recursive V1/V2 builds, with identical public interfaces, matched
their qualified serial artifact sets byte-for-byte. The
[fix record](../../research/2026-10-17-trial-fixes.md#qualification) separates these
source boundaries. The [complete matched performance gate](../../research/2026-10-17-trial-fixes-performance.md)
passed all thirteen families, both placements and three sizes: 2,940 cases and
8,820 samples, with exact repetition. All measured committed memory and capacity
values are unchanged or lower. Body counts improve in 278 cases, match in 1,859
and increase in 803. The largest operation increase is retained Cell 10,000-byte
clearing at 0.9277%; every non-Cell increase is below 0.015%. Inner intervals and
all individual message steps remain available separately. This is acceptance
with explicit tradeoffs, not a zero-regression or universal speedup claim.

The [five application retests](../../research/2026-10-17-trial-app-retests.md)
add seventy native executions and ten fresh app Wasms, with actual public
PocketIC calls and populated V1→V2 KEEP. They cover saved ballot snapshots,
independent sibling state, shared child/Blob aliases, partial uploads that finish
or cancel after conversion, and explicit maintenance completion. Matched Tracker
and knowledge-base 100k runs also passed their original business oracles. Their
capacity and domain-scope instruction samples are separate evidence: Tracker's
10k create median increases 5.4439%, and KB's 100k rejected-path median increases
4.1618%, despite lower total seed instructions and post-conversion allocation.
KB's nine explicit cleanup calls change from hidden automatic-eight plus
explicit-sixty-four to at most sixty-four, so their timings are incomparable and
their queue checkpoints can differ. Neither whole-app comparison isolates the
Object policy. All owned app servers were reaped; exact receipts are linked from
the application record. The collection residual bound above is not an
application-wide bound.

The preceding [playground remediation](../../research/2026-10-17-playground-remediation.md)
changes recursive type-contract computation, independent-app builds and decoded
RTree cursor admission. Its final checks passed: 1,285 Rust test executions,
94 invalid and seven valid codec probes, 23 builder tests, Wasm authoring checks,
and 29 fresh correctness Wasms in PocketIC. A separate recursive fixture passed
19 native tests. The [focused performance gate](../../research/2026-10-17-playground-performance.md)
measured 1,092 cases three times with unchanged instructions and committed memory;
it does not replace the complete thirteen-family benchmark. Exact receipts and
test-only source adjustments are linked from the remediation record.

Recursive attachment performance and serialized cursor decoding costs were not
measured by that gate. A synthetic chain of 33 distinct authored types exceeded
a 90-second native compile cap; self/mutual recursive schemas compiled. This
concerns static type complexity, not runtime Folder depth.

The preceding four [round-8 collection changes](../../research/2026-10-17-round8.md) passed
native/static checks, all three fresh actual-IC qualification campaigns and the
repeated full benchmark. The [matched performance report](../../bench-2026-10-17-141508-comparison.md)
records workload costs separately from these correctness checks.

The collection-independent format-9 Store, object ABI 2, collection crate and
cdk-rsx runtime were qualified on 17 October 2026 with `nightly-2026-10-15`,
edition 2024, SIMD128, the Rust Wasm transformer and PocketIC 16.0.0. That round's
changes keep fitting Hash mutations encoded, write fixed Map edit slots directly,
return RTree removal results through caller-owned buffers and borrow Radix mutation
routes before narrow terminal writes. It kept Store behavior and public APIs unchanged.
Map format 4 keeps canonical wire keys and values; Hash format 3 and Radix
format 4 keep their existing compiled object profiles.
No compatibility reader, old collection reexport or alternate runtime remains.

The sections below describe that frozen round-8 qualification unless they name
another historical cohort. They do not qualify the later prototype identity
change or its recursive ownership cases.

## Preceding round-8 checks and provenance

| Check | Result |
| --- | --- |
| Workspace all features | 779 passed; three ignored documentation examples |
| Shop V1 | Four passed |
| Store without derive | 167 passed |
| Collections without derive | 303 passed |
| Actual-build static contracts | 90 invalid programs rejected; six valid controls passed |
| Wasm64 authoring contracts | Three invalid programs rejected; one valid scoped control compiled |
| Formatting, dependency policy and generated Wasm/Candid checks | Passed within the recorded lineage |
| Four application canisters and async fixture | Ten fresh final-source Wasms installed, called and upgraded successfully |
| Low-level IC qualification | Three fresh Wasms passed root conversion, DTS, rollback, mixed graphs, pools, backlog scaling and sparse addresses above 4 GiB |
| Collection lifecycle/conversion | Twelve fresh Wasms passed ten cases in both placements |
| Targeted mutations plus inline/pooled boundaries | Two fresh Wasms passed committed Hash32 collision/split, full-and-tail release batches, fitting Map mutation, dense Radix parent changes, late traps/retry, partial KEEP and boundary/ownership controls |

The **1,253 native executions overlap** across configurations. These are fresh
runs on the frozen selected source, not unique test coverage. The [native receipt](../../research/artifacts/2026-10-17-round8/qualification/native-summary.json)
records counts and log hashes.

The [existing lifecycle record](../../research/artifacts/2026-10-17-round8/qualification/qualification.md)
covers **348** source/configuration/tool/harness inputs. Both Wasm builds
required identical **337-input** before/after guards, including embedded crate
READMEs. Its [execution provenance](../../research/artifacts/2026-10-17-round8/qualification/execution-provenance.json)
binds both runners, PocketIC, 13 freshly executed Wasms and 51 artifact/metadata
hashes to the archived source. The [application](../../research/artifacts/2026-10-17-round8/qualification/apps-report.json)
and [low-level IC](../../research/artifacts/2026-10-17-round8/qualification/ic-report.json)
reports retain their own guards. The two additional campaigns below bring the
total to **27 actual qualification Wasms**; throughput uses separate ordinary
benchmark artifacts. Both dedicated summaries below bind their 232 shared inputs
to the final 348-input source manifest. No runtime successor was needed after
the final source freeze.

## Independent collection implementations

Cargo policy traverses normal/build dependencies and proves that neither Store
nor the six SDK/runtime crates depend on `cdk-rsx-collections`. It also rejects
removed collection paths/reexports in active source. Built-in collection tests
moved to their owning crate; all 39 moved suites retained their original tests
and assertions. Store has separate native and no-default-feature coverage.

The [external collection example](../examples/custom-collections/README.md)
depends only on Store. Its independently implemented Stack has scoped field
projections, reference-aware ownership, stale/foreign-owner checks and a generic
conversion adapter with a composite cursor. Five native tests and one
query-mutation compile-fail doctest passed, including opaque root/Notebook/Note
composition and one-item conversion steps that reopen between turns, preserve
nested aliases, order and placement. Those executions are included in the
workspace count. The later [independent Stack IC probe](../../research/experiments/2026-10-17-store-next/ic-migration/final-summary.json)
also deploys this adapter in both placements: four oversized-item cases verify
exact values, order and conversion. This qualifies the tested adapter and
contracts, not arbitrary future collection implementations.

New capability checks reject writes through generic read access and escaping
borrowed readers/writers. Queries alone receive the sealed immutable proof.
Generic conversion contracts reject excessive cursor bounds and invalid
Source/Target/Cursor/Old/New codecs during actual compilation. The private alias
trie is tested across 1,024 identities, full identity bits, replacement/reopen,
malformed branches and exact retirement accounting. Custom codecs and adapters
remain trusted implementation infrastructure.

## Native ownership, representation and access

Native suites cover 70,000 resource slots, exact installed versions, mixed-arena
ownership, aliases and edge multiplicities, move/reattach within one scope,
final detachment with live transient services, bounded retirement and reopen.
Root tests reject independent owners after actor installation and preserve only
the attached graph through explicit conversion. Contract identity includes
recursive value and object representations, not merely the compact schema hash.

Generated field tests exercise retained lending and stable copying, fixed fields
beside large arrays and dynamic tails, adjacent-field integrity, grow/shrink,
collection replacement, two service aliases and reopened state. Selected fixed
reference-bearing fields account for their own changed edge multiplicities;
tests include duplicate references within one selected field and an unrelated
attachment. Variable setters still repack the complete object; these tests do
not establish constant-time variable replacement.

Read-window tests enforce budgets before copying, allocation bounds, overflow,
owner/store identity, reuse rejection and nested reads. Map tests cover key-only
access, variable and reference-bearing values, bounded payload windows, mixed
key/entry steps, malformed later leaves and ordinary cursor invalidation. The
immutable query token cannot be forged; compile-fail fixtures reject borrowed
slice/view escape, mutation through query access and scopes crossing suspension.
Ordinary update cursors still revalidate between steps because other operations
may mutate the map.

Format-9 tests cross authority-band boundaries and reject stale interior headers
after coalescence/reuse. Map tests exercise a three-level 100,000-entry topology,
fixed-value holes and spare capacity, odd widths and variable keys, and deletion
without unnecessary ancestor writes. Private-access traces check exact initialized
extents and the absence of descendant/slab allocator-header reads. Root collapse,
re-expansion and reuse invalidate saved forward/reverse cursors in both placements.
Shared private decoding tests cover direct/copying memories, nested callbacks,
error cleanup and fresh writes; a compile-fail doctest rejects borrowed-byte escape.
Stable fused-read tests check bounded prevalidation copies, exact decoder ranges,
owner/incarnation rejection and nested callbacks. Fixed branch mutation and
prefix-clear tests cover rebalance, reference release and variable-key controls.
Compact Read tests preserve length/control checks after ordinary and fused
admission. RTree tests reject forged decoded frames, foreign ownership and stale
incarnations, including a forged pending frame after a valid frame was consumed.
They also cover live/decoded cursor invalidation, exact node extent, reopening
between pages and crossing Store identities.
The RTree caller-buffer variant also matches all 42 files in a finite native
[persistent-image/cursor corpus](../../research/artifacts/2026-10-17-round7/rtree-corpus/execution.json).
This establishes that trace's persisted bytes, not universal equivalence,
temporary heap identity or a separate IC performance result.

Pool tests cover slot zeroing and reuse, size classes and both placements,
bounded empty-slab retention, public rejection of forged interior block handles,
partial and complete resource retirement, and active-slab/list transitions. A boundary fixture checks fixed 7-, 8-, 15-
and 16-byte objects and externally stored 1-KiB values, including allocation
classes, repeat drain/refill, reopen, stale cursors and complete retirement.
Index/chunk slot affinity is limited to compiled chunk sizes from 256 to 512
bytes; wider and smaller profiles keep compact index slots.
Sequence tests cover chunk boundaries, indexed access, randomized model
agreement, drain/refill, stale cursors, variable values, reference disposal,
HistoryRing overwrite and AppendLog pruning. Derived-tail tests cover every
starting-slot residue, chunk edges, ring wrap, log pruning and reopen in both
backings. Cursor-window tests cover every chunk offset, mixed steps/pages,
zero-width and external values, lazy decoder failures, revision invalidation and
reference retirement after prefetch. Wider-profile correctness and bounded-byte
tests do not imply scalar benchmark performance for those profiles. Platform allocator tests separately
audit alignment, coalescing, free bins, tail transitions, realloc preservation
and growth failure through thousands of mixed operations.

Static contracts force actual builds, including unused declarations. New negative
fixtures reject an object prefix exceeding its maximum, an object maximum beyond
u32 framing, inconsistent fixed-object bounds and a Cell prefix beyond allocation
capacity. Existing cases enforce private handles, exact root conversion types,
inferred revisions, service binding declarations and query capabilities. Static
contracts do not prove arbitrary handwritten codecs or visitors truthful; those
remain trusted collection infrastructure.

## Expanded collection API checks

Map mutation tests compare 2,400 operations over 1,200 entries with `BTreeMap`,
exercise both placements and reopen, grow/shrink variable values, and preserve
compare-equal reference-bearing key/value multiplicities. Navigation tests cover
10,003 entries, reverse ranges, every bound shape, deletion/merge and retained
read windows. Bulk tests exercise bounded progress, continuation/reopen,
reference-aware copy/retain/clear, non-`Clone` transforms and Set algebra.
Scoped copies preserve a stable child's placement under a retained root.

Scoped collection iterators use `Iterator<Item = Result<T>>` and release Store
borrows before caller adapters run. Predicate and ordinary Rust adapter tests
mutate their source, then observe one `StaleCursor` error followed by exhaustion.
New actual-build negative fixtures reject escaping `SequenceIter`/`NodeIds`
through read/update scopes or futures, and mixing Set views from two distinct
Stores even when their root and backend types match. Lifetime constraints enforce
the latter without an added runtime identity check.

Cell replacement tests check returned snapshots, growth and saved-edge accounting.
AppendLog tests check absolute retained bounds and seek-once chunk traversal;
NodeStore tests check entry and ID-only cursors without value decoding. Scoped
Deque, HistoryRing, AppendLog and Blob tests exercise sequence access, boundaries,
invalidation and seek/read. These are native API checks; the separate benchmark
canister matrix measures the broader operation surface on the IC.

The actual app harness executes Shop's new fused Map edit after V1-to-V2
conversion and Workflow's recent-history Rust iterator adapters before/after
binary replacement. Those consumer changes therefore have native and actual-IC
coverage. Qualification does not assert that all new APIs occur in the 13 app
and low-level artifacts.

## New hash, radix and Bloom collections

Native coverage includes ordinary-model agreement, full-hash collision chains,
Hash replacement/reallocation with reference ledgers, equal-key representatives,
Radix node transitions and long/empty/binary prefixes, and Bloom epoch reuse and
observed false positives. Scoped tests cover mutation invalidation, Rust iterator
adapters and query capability rejection. An opaque-child composition fixture
moves ownership between HashMap and RadixMap inside one shared scope and keeps
root code limited to attachments and service wiring. Static contracts accept a
compiled 4,096-byte conversion cursor and reject excessive or invalid bounds.

The [dedicated IC record](../../research/artifacts/2026-10-17-round8/new-collection-qualification/qualification.md)
reports ten cases using twelve Wasms. Its
[summary](../../research/artifacts/2026-10-17-round8/new-collection-qualification/summary.json)
links 450 frozen source inputs, twelve compiler closures, 62 artifact/metadata
hashes and all execution/cleanup receipts. Independent review verified those
inputs and their 453-member source archive.

Eight cases exercise four collections in both placements: query discard,
mutation-then-trap, retry, same-artifact KEEP/rebinding and post-upgrade writes.
Boundary probes include long Radix prefixes, Hash value growth/reference aliases,
deliberate HashSet collisions and Bloom saturation/epoch clearing. Dedicated
rollback compares the full stable image, logical retained values, capacities and
Store counters; it does not compare the complete retained image. The separate
existing-suite snapshot probe below compares the exposed retained Store extent
for its tested graph, excluding the platform, runtime and spare Wasm capacity.
Temporary boundary collections are disposed within their probe rather than
preserved through upgrade.

Two more cases install different V1/V2 artifacts, compose opaque child upgrades,
convert ordinary derived Hash/Radix values from object width eight to sixteen,
persist 4,096-byte Radix cursors, then mutate and reopen V2. Hash changes from
inline to external storage with its `u64` key; Radix stays inline. Both artifacts
use the current internal formats, not a compatibility reader. These successful conversions do not separately
qualify interrupted nested-conversion recovery or failed conversion rollback;
those have their own native and existing-IC evidence. Earlier fixture-only discovery failures remain in the
[preceding integration record](../../research/2026-10-17-new-collections.md).

The same V1/V2 cases add ordered Map records stored as canonical wire values of
28→44 bytes. Both revisions exercise edit, replace and put, late-trap rollback,
identical retry and populated KEEP, with exact sorted key/value/tag checks. Their
object widths of eight/sixteen bytes describe codec capabilities, not Map storage.
This qualifies the selected generic wire path, not the rejected object-value
experiment.

## Committed bounded clear, inline values and pooled fallback

The [two-placement clear and boundary campaign](../../research/artifacts/2026-10-17-round8/clear-qualification/qualification.md)
checks committed reference-bearing Map, HashMap and HashSet clears through ordinary
SDK services. Six late traps after scope finalization restore exact stable bytes,
logical retained survivors, counters and capacities; retry succeeds. Partial
clears preserve exact 23/8/8-entry survivors and 79 Cell references across KEEP.
Zero-budget no-ops, maximum-budget drain and refill pass. Query endpoints provide
read-only diagnostics; this is not a query-clear mutation test.

The committed inline Hash fixture fills 32 groups without splitting, promotes a
true collision, then adds the 33rd group during a late-trap call. The resulting
34 pairs survive retry and populated KEEP. Removing collision members and
reinserting zero leaves 33 entries; budget-one subset checking, full drain and
refill pass as host assertions. No automatic inlining of a shrunken collision
chain is claimed. This is the selected geometry's split, unlike the historical
ordinary benchmark probe that now inserts into a nonfull leaf.

Additional probes cross a full 64-address release buffer and its partial tail
with mixed ordinary payloads and repeated references: 65 HashMap slots and 112
HashSet slots. Their source-derived counts are not runtime trace measurements.
Packed Map insertion into a freed
value slot and replacement preserve exact pairs after late trap/retry and KEEP.
A dense Radix parent exercises edge 254 at sorted index 64, child promotion and
prefix collapse while checking all survivors. These qualify the targeted paths,
not every transient allocation peak or possible tree shape.

The same campaign checks unit/all-zero fixed16 terminal presence, exact prefix
order and populated same-format KEEP. Fixed17 and variable16 values each require external slots.
Budget-one clear preserves exact survivors. The reference-bearing probe checks
complete encoded sizes 1,024 → 1,025 → 256 → 2,048 → 2,049 bytes and duplicate
reference accounting across pooled/ordinary storage. Ownership replacement and
moves followed by a late trap restore logical payloads, reference counts and
Store counters; retry succeeds. Reclamation settles intentional retirement before
its KEEP snapshot. KEEP reopens current Hash format 3 and Radix format 4; it does
not migrate earlier internal formats.

Final active private slots/bytes and retired resources are zero; **84 KiB remains
reserved for pool reuse**. The fixture also checks current Hash growth,
pruning, stale cursors and reuse with 191 directed keys. Its 267 source
inputs, two compiler closures and exact artifact receipts are archived. Retained
evidence covers logical state and counters, not a complete Wasm-memory image.

Native tests exercise exact control identity/class rejection, repeated release,
retirement and descriptor reuse without removing active resource/slab/free-bit
admission. Radix projections cover value/key/entry continuation, bounds, skipped
values, mutation invalidation and both placements. Eligibility uses compiled
object width and known reference depth, not native Rust layout. These qualify the
tested author contracts, not arbitrary custom codec implementations.

## Actual mixed-object and pool rollback

The [qualification-only probe](../canisters/memory-demo/src/typed_projection_probe.rs)
attaches one retained and one stable module to its root. Each includes fixed
control fields, a direct `BoundedBytes<32768>` tail, a separate variable Cell,
two child attachments and a Deque. It changes a scalar beside the 32-KiB tail,
then checks complete payloads and adjacent sentinels through lengths
1 → 32768 → 0 → 4097 → 17.

It replaces duplicate child attachments, moves the old last attachment within
one shared frame and verifies the old handle is rejected after final removal.
Each Deque starts with 768 entries across multiple chunks and private slabs;
one mutation removes and refills 512 entries. Every resulting value is checked.
Native tests establish private slot reuse and authority; the IC probe checks
public collection behavior through rollback and upgrades.

A late trap follows all those mutations. Logical state, the entire exposed
retained Store extent (**1,327,616 bytes**) and complete stable memory
(**1,376,256 bytes**) match their saved images byte-for-byte. The retained
comparison excludes the platform anchor, transient runtime and spare Wasm
capacity. A successful retry survives a changed-binary, unchanged-schema keep
upgrade, followed by another successful growth/reference/sequence mutation.
There is no local undo journal; the IC supplies execution rollback.

## Generated lifecycle and async runtime

The [app harness](../tests/apps/src/main.rs) installs ten prepared Wasms: two
revisions each of Quickstart, Shop, Workflow, World and the async fixture.
In that campaign, generated Candid metadata matched the public typed endpoints
and final exports exactly. Current raw controlled methods also have a separate
inventory, checked together with the public service; see the
[Wire build proof](../research/experiments/wire-sdk-probe/README.md) and
[boundary audit](../../rrt/research/ic-wire-candid-boundary-audit-2026-10-19.md).
These are different source boundaries. All default campaign artifacts contain
actual SIMD operators. Qualification probes remain outside normal application
roots and business endpoints.

Shop starts with V1 listings, stock Cells, an adopted 16-KiB Blob and stable
settings. Generated V2 hooks convert inventory/stock, preserve adopted payloads
and settings, and create stable pricing before the first business call. A
repeated V2 replacement preserves the graph. Quickstart, Workflow and World
exercise unchanged-schema binary replacement, controller guards, input bounds,
root-bound services and ordinary domain operations. Workflow preserves a 64-KiB
input/history; World preserves entities and spatial cursor behavior.

The async fixture checks cross-subnet calls, competing ingress, rejection,
singleton-tuple replies and the private timer transport boundary. Acquiring an
IC call while holding an advanced Store lease traps. **64 callbacks** trap with
a 256-KiB allocation alive, execute recovery drops and restore callback writes
in both arenas; a subsequent call succeeds.

The SDK-owned cache fixture grows both backings across three successful messages,
checks two mutating-query discards, and traps both during a write frame and after
a checked-out Store grows. Stable images and physical capacity roll back exactly;
retry and growth after a changed-binary keep-memory upgrade succeed. Its failed
SDK upgrade is a pre-upgrade drain rejection; the separate low-level conversion
probe covers a late post-upgrade failure. These are distinct guarantees.

Generated hooks reject upgrade while calls remain pending. The test observes
Stopping, drains outstanding work, upgrades, starts and calls the new binary.
Persistent data survives; transient counters reset and timer registration is
reconstructed. Native tests also check canceled invocation and timer cleanup.
Cancellation with another callback outstanding, every management/composite-query
path, replica checkpoint restart and production concurrency remain outside this
qualification; see [fork findings](../../research/cdk-rsx-fork.md).

## IC installation, time slicing and scaling

The [actor fixture](../canisters/memory-demo/src/actor_upgrade_probe.rs) executes
the actual conversion driver inside installation. It converts a retained map,
changes a stable Cell type and omits a stable Blob. A deliberate ninth-item burn
pushes the final conversion to **4,103,450,701 instructions across three scheduler
rounds** under production application-subnet settings.

An update submitted during the pause remains pending and executes against V2;
a query observes the old snapshot. Conversion and reclamation finish before
ordinary calls resume. A separate late trap after activation and cleanup also
crosses three rounds and restores the saved retained/stable images and old
executable. The old binary remains writable; retry, fresh V2, repeated V2 and
wrong-predecessor rejection pass. This does not remove finite installation,
memory or per-item limits; source and target data can coexist during conversion.

With 1,024 nested children and zero, 1,024 or 8,192 pending retirements, the
controlled nested read costs **947,991 sampled instructions** before/after
binary replacement and after draining the backlog. Store open costs
**241,463–241,568** across the sampled descriptor geometries. The backlog comparison
holds descriptor geometry fixed. This supports no global backlog/startup scan on that path;
it is not randomized graph or complete replicated-message cost evidence. The
fixture excludes replies, post-return work and other intervals specified in its
report.

The wider suite passes dynamically upgraded mixed-placement children with a
shared alias, semantic-only revisions, retained statics/BSS, transient allocator
reuse, wrong keep/replace modes and missing/corrupt anchors. Sparse retained and
stable markers above 4 GiB survive upgrade and rollback. Sparse address coverage
does not qualify fully populated multi-GiB memory.

## Reproduction and historical evidence

From `ver1/`:

```sh
./tools/check.sh
./tools/run-examples.sh
./tools/wasm-retain/smoke.sh
```

The final run also used `--no-fail-fast` for workspace tests. Application and
low-level builds ran sequentially, followed by their native PocketIC harnesses;
all source/artifact checks remained enabled. Read-only reviewers examined the
crate boundary, scoped authority, generic conversion, alias metadata, preserved
tests and execution provenance. See the current
[round-8 review](../../research/2026-10-17-round8-review.md), the prior
[collection review](../../research/2026-10-17-new-collections-review.md),
[preceding optimization review](../../research/2026-10-17-round2-review.md),
[prior private-access proof review](../../research/2026-10-16-private-map-access-review.md)
and [whitepaper](../design/kernel.md).

Performance numbers belong to dated benchmark reports and their separately
frozen cohorts. New collection implementations require separate qualification.
The preceding [114639 qualification](../../research/artifacts/2026-10-17-round7/qualification/qualification.md),
[055802 qualification](../../research/artifacts/2026-10-17-round6/qualification-final-retry/qualification.md),
[045958 qualification](../../research/artifacts/2026-10-17-round5/qualification-final/qualification.md),
[041451 qualification](../../research/artifacts/2026-10-17-round4/qualification-final/qualification.md),
[032600 qualification](../../research/artifacts/2026-10-17-round3/qualification-final/qualification.md),
[022339 qualification](../../research/artifacts/2026-10-17-new-collections/existing-qualification/qualification.md),
[014045 qualification](../../research/artifacts/2026-10-17-round2/qualification/qualification.md),
[005041 qualification](../../research/artifacts/2026-10-17-optimized-store/qualification.md),
the prior
[format-8 API qualification](../../research/artifacts/2026-10-16-collection-api-expansion/qualification/qualification.md),
[collection crate split qualification](../../research/artifacts/2026-10-16-collection-crate-split/qualification/qualification.md),
the earlier
[pre-extraction format-8 qualification](../../research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/qualification.md),
[typed-object qualification](../../research/artifacts/2026-10-16-typed-rooted-production/qualification.md),
[100k Map cohort](../../research/artifacts/2026-10-16-map-100k-consumed/) and
historical compiler experiments retain their own source and artifact snapshots;
they are not additional executions of this format-9 implementation.
