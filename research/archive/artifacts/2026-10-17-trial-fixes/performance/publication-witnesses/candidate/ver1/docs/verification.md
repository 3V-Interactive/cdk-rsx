# Store, collections and cdk-rsx qualification

The current [populated-app trial fixes](../../research/2026-10-17-trial-fixes.md)
passed a combined native/static run with 1,303 Rust test executions, three existing
ignored examples, 94 invalid and seven valid codec probes, three isolated
Principal feature configurations and 34 builder tests. The final fixed-size
Object specialization then passed all 39 focused Object tests. Fourteen freshly
prepared application Wasms passed actual PocketIC installation, mutation,
conversion, KEEP and the new maintenance result. A fresh focused IC probe passed
21 semantic checks and 366 repeated timing samples against preserved controls.
Real simultaneous builds of recursive V1/V2, with identical public interfaces,
produced complete artifact sets byte-for-byte equal to the qualified serial pair.

The [fix record](../../research/2026-10-17-trial-fixes.md#qualification) links exact
source inventories, artifact hashes and the small specialization, harness and
isolated-lockfile deltas. The full native suite was not rerun after that final
specialization; the focused tests and final IC artifacts qualify that change.
The complete thirteen-family matched benchmark and five application-author
reruns remain in progress. Do not substitute the focused growth controls or an
earlier source's measurements for those gates.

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
workspace count. This illustrative collection was **not separately deployed**;
actual IC coverage uses the 13 app/qualification artifacts, 12 collection
artifacts and two committed-clear/boundary artifacts described here.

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
Generated Candid metadata must match the typed endpoints and final exports
exactly. All default artifacts contain actual SIMD operators. Qualification
probes remain outside normal application roots and business endpoints.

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
