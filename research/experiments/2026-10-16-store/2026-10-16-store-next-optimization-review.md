# Independent review of the next Store optimizations

Status: integrated source review and final native, build-contract and actual-IC
qualification **pass** for Store format 8 / object ABI 2, including the bounded
sequence index/chunk affinity policy. No known architecture/correctness blocker
remains in the reviewed implementation. The final evidence is the
[accepted-affinity qualification](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/qualification.md),
independently audited below. Performance acceptance remains a separate conclusion;
correctness qualification does not imply that every workload became faster.

The intermediate review and measurement stages below are chronological evidence.
Their earlier pending gates were resolved by the final qualification section;
earlier diagnostic artifacts remain evidence for their recorded source versions.

The review covers shared bounded reads, Map traversal, reusable private
allocations, sequence mutation, and mixed fixed/variable module objects. The
application contract remains one persistent root, opaque child attachments,
short scoped access, explicit conversion, and IC-owned execution rollback.
Production code is read-only for this reviewer and its delegated reviewers.

## Review boundaries

| Area | Required proof |
| --- | --- |
| Immutable reads | The authority comes from a sealed immutable scope, not a caller-supplied flag. No pointer, borrowed slice or access view escapes its valid scope. |
| Cursor caching | Immutable scopes may reuse admitted facts. Cursors that permit intervening writes must still detect same-resource mutation and stale identity. |
| Payload windows | Bounds and the byte budget are established before copying. Keys-only traversal does not read value payloads. Retained lending cannot alias a mutating or growing native backend. |
| Private allocation reuse | Owning resource, placement, slot membership and current incarnation stay authoritative. Reusing a slot cannot revive a stale public handle. |
| Reclamation | Whole-resource retirement eventually releases every pool allocation and outgoing edge. Bounded work and backlog counters remain accurate. |
| Sequence mutation | Private links are read only under the collection's liveness proof; every removed link is replaced before return/publication. Edge multiplicities and externally allocated values remain correct. |
| Mixed objects | Fixed offsets, dynamic descriptors and maximum object size are compiled and part of the recursive ABI. Installed bytes still require dynamic length/bounds checks. |
| Narrow field replacement | Decode only the old selected field when needed, retain added occurrences before publication, then release removed occurrences. Other fields' references are unaffected. |
| Integration | Store format and object ABI change together without compatibility readers. Root upgrades, retained/stable rollback and normal application bindings remain supported. |

## Design boundaries

The mixed-record representation uses a compiled fixed prefix, placing
fixed-width object fields directly in that prefix. Variable fields have bounded
offset/length descriptors and deterministic packed canonical tails. The initial
optimization is narrow access to fixed fields beside dynamic fields; replacing a
dynamic field may still encode the complete object. This is a deliberate scope
boundary, not a claim that variable-field replacement is already optimal.

Generated and transparent wrappers, including the versioned child-module codec,
forward the object contract and encoding rules. Canonical field fallbacks first
convert object bytes correctly; they do not interpret the new prefix/tail
representation as canonical record framing.

The implemented read path uses a sealed query-scope capability and bounded owned
payload windows. Update-capable cursors continue revision checks. Direct backend
lending remains callback-scoped. Implemented lifetimes, reentry behavior and
cache invalidation passed source review.

The pool interface now uses resource-owned 4-KiB backing slabs and private payload
addresses for fixed structural slots. Public generational block handles remain
separate. Required evidence includes slot reuse, partial pool reuse, whole
resource retirement, both placements, reference-bearing values, and trap/rollback.

## Implemented slices reviewed

### Bounded reads and Map traversal

The immutable token captures its exact Query access. Its fields and constructor
are private, and obtaining it through the sealed access trait requires the
unconstructible infrastructure key. Update access does not issue the token.
Raw and update-capable cursors still check identity and revision before using
cached payload data. The new shared `read_window_into` helper checks its byte
budget before accessing the backend and reads directly into a bounded owned
buffer, avoiding a second stable-memory scratch copy. Backing/admission failure
clears partial output; Map publishes a new cached offset only after success.

Map's owned windows are bounded to 4 KiB, and moving to a new leaf clears the
previous window. Key-only traversal does not fetch payload slabs. Bounded ranges
do not decode values after their upper key. No borrowed backing pointer is held
inside a cursor, so the existing short-borrow application model is preserved.

Review found one failure-recovery blocker in the initial implementation: a
malformed next leaf could append partial keys before decode returned an error,
leaving those keys paired with the previous leaf's payload cache on retry. The
implementation now clears partial state on failure and has a regression test.
This repair concerns transient cursor state, not a persistent transaction layer.

The reviewer inspected ten new read-window and scan test definitions, including
budget rejection before backend reads, nested scratch lending, stale identities,
reference-bearing values, upper bounds and malformed-leaf retry. Their execution
was subsequently reported by the implementation owners: 30 focused Map tests,
three window tests and 16 doctests passed. The independent reviewer ran no builds.
Integrated final qualification was a separate gate at this stage and is recorded
below.

### Mixed records and selected-field reference accounting

ABI 2 adds compiled prefix and maximum object sizes. The layout reserves inline
space for fixed-width fields and eight-byte descriptors for canonical variable
tails. Dynamic fields retain the whole-object projection/update fallback; fixed
fields use their compiled ranges even when another field is dynamic.

Cell metadata checks the actual length against the prefix and maximum. Whole
object decoding rejects gaps, overlaps, missing and trailing tail bytes. Object
size checks are separate from canonical codec bounds. A dynamic declared maximum
may exceed one allocation's capacity when the actual value fits; its fixed
prefix must fit. Versioned modules and transparent wrappers propagate the new
contract and encoder.

Fixed reference-bearing field replacement decodes the old selected field,
computes occurrence counts, retains additions, publishes that field, then
releases removed occurrences. It does not remove references owned by unrelated
fixed or variable fields. Whole-record replacement remains responsible for all
fields when a dynamic field changes.

Reviewed native test definitions cover narrow traffic beside an 8-KiB payload,
alias visibility, reopen, independent tail growth/shrink, reference multiplicity
inside one fixed field, variable-tail attachments, field reordering, transparent
wrappers, nested canonical tails, and malformed descriptor ranges. The actual-IC
probe additionally combines mixed object changes, duplicate child attachments,
deferred movement, queue chunk reuse and an explicit trap across both placements.
Its execution and rollback evidence were separate qualification gates at this
stage; the final actual-IC qualification below covers them.
The owner reports seven new mixed-codec tests and three mixed-field tests passed,
alongside nine existing Cell, 17 object-layout and three typed-projection tests.
The new coverage includes the direct actor-root path and an object representation
larger than its canonical wire maximum. Four negative build fixtures cover
prefix/maximum inconsistency, an object maximum exceeding u32, inconsistent fixed
bounds, and a prefix that cannot fit a Cell allocation; the final qualifier owns
their recorded execution.

### Private pools and sequence integration

Store format 8 expands descriptors from 224 to 240 bytes, adding the pool
registry without moving existing descriptor fields. Slot/page arithmetic uses
the shared descriptor-size constant; 64 descriptors still occupy the same
16-KiB buddy class. Pool controls and slabs remain ordinary resource-owned
backing allocations, with dedicated flags that public payload/root access rejects.
Promoting an allocation invalidates any cached ordinary payload authority.

Private slots are headerless structural payloads inside 4-KiB slabs, with local
free bits and a bounded 128-entry operation-scope pool-identity cache. Their raw
addresses are unsafe implementation links, not new public handles. Release
resolves slab alignment relative to its arena and checks the resource, placement,
live backing allocation, geometry and live slot bit. Public identities retain
incarnation checks. There is no claim that an obsolete unsafe private address can
be distinguished after the same slot is reused; collection structure must exclude
such obsolete links.

Reclamation accounts for a slab using its own geometry and bitmap, without
dereferencing its control allocation. Thus generic retirement can reclaim a
control before one of its slabs without following freed memory. Creating a new
control reloads the resource descriptor after backing allocation, preserving the
updated allocation-list head and revision.

Sequence chunks and indexes use those private slots while external value
allocations remain checked ordinary blocks. The bulk front-discard optimization
skips only inline values whose compiled reference depth is zero. Reference-bearing
or external values continue normal per-value edge/free handling, and the final
pop performs normal index/chunk maintenance. Sequence cursors check revision
before dereferencing cached private links.

Owners report 42 focused sequence tests passed. An initial retirement test
incorrectly compared against a baseline before persistent global infrastructure
existed; its corrected fixture warms and retires an empty Queue/Cell before
comparing exact allocation totals. That correction does not permit leaked pool
allocations: the test still requires zero private slots/reserved bytes and no
remaining live/retired resources. The pool owner also reports five focused unit
and six integration tests passed on its final source. Integrated qualification
was still pending at this earlier stage.

Review caught and resolved a second blocker during the slab initialization
optimization. Initializing only slab metadata could leave prior allocation bytes
in unclaimed slots, while a forged backing `BlockId` could still use a safe read
API to observe them. Read and Write block admission now reject pool controls and
slabs before caching authority. Promotion revokes earlier ordinary block/object
cache entries, and all safe read, lend, bounded-lend and block-length paths funnel
through that admission. Safe root installation, payload writes and direct frees
also reject the protected backing. Only private allocator code sees it.

Public allocations still initialize their complete accessible capacity. A pool
initializes its metadata and clears each complete slot when claiming it. The
regression fixture deliberately reuses a dirty 4-KiB backing, confirms unclaimed
bytes remain dirty internally, requires public access denial, and checks that a
claimed slot is zeroed. This tests the actual optimized path, not a fresh zeroed
memory shortcut.

The one-empty-slab-per-class retention policy is an intentional performance
tradeoff. An emptied resource using chunk and index classes can retain two 4-KiB
slabs plus their controls until resource retirement. Whole-resource retirement
reclaims these allocations, but they are real steady-state overhead for many tiny
or empty collections. Measure that workload before making a universal memory
improvement claim. No additional speculative optimization is required for the
current correctness sign-off.

## Qualification requirements

The final qualifier owns builds and actual PocketIC execution. This review does
not substitute native tests for Wasm/IC evidence. Required IC probes
cover mixed-object growth/shrink and reference replacement, pool allocate/free/
reuse followed by a trap, retained/stable restoration, and a current-format
explicit root conversion. Benchmark runs must follow a frozen-source review;
correctness sign-off and measured speedup are separate conclusions.

## Earlier diagnostic evidence review

The independent review verified the accepted native diagnostic cohort in
`research/artifacts/2026-10-16-store-sessions-pools/diagnostics/`: all 15 artifact
hashes listed across its baseline/final manifests, 40 matching case/checksum
rows, joined traffic totals and physical allocation deltas, the shared copied
harness, and identical before/after manifests for 50 compiled inputs. Those 50
inputs also matched the live source at review time.

These diagnostics measure logical native backing requests and System allocator
requests. They establish neither IC page-fault counts nor IC instruction gains.
The report correctly discloses unchanged within-chunk push/pop traffic and the
larger initial pool reservation. A subsequent pool policy change must preserve
this cohort as evidence for the earlier source rather than relabeling it as
measurements of the changed implementation.

The orchestrator subsequently reported 546 integrated native test executions
passing. Actual-IC pilots nevertheless found layout-sensitive sequence read and
prune regressions. Correctness sign-off did not imply performance acceptance;
final actual-IC qualification was then pending the placement-policy decision.

## Active allocation slab follow-up

The focused pool-policy repair also passes source review. Native tracing found
that freeing an old full slab wrote the `prev` link of the distant partially
filled allocation slab. The class control now records that active allocation
slab separately from the reusable-slab list. Freeing an old full slab therefore
does not update the active slab's list links.

The active slab always has zero list links. Allocation uses it until full; when
there is no active slab, it detaches a reusable list head or creates a new slab.
The claim that fills a slab clears the active pointer. Freeing a full slab puts
it on the reusable list. The existing one-empty-slab budget covers both the active
and listed cases; freeing an excess empty active slab clears its pointer before
releasing the backing. Public backing protection, slot clearing, counters and
control-independent retirement remain unchanged.

Three additional tests exercise untouched active backing when old full slabs
become reusable, reopen followed by active-to-full and reusable-to-active
transitions, the shared empty budget, and capacity-one classes. The owner reports
44 focused pool/sequence/log test executions passed after this change. The
independent reviewer ran no builds. Actual-IC remeasurement and final integrated
qualification required this revised source; the earlier diagnostic cohort remains
evidence for the earlier policy.

The refreshed post-active, pre-affinity diagnostic cohort was independently checked again:
40 listed artifact hashes, all 40 joined access rows, matching 50-input manifests,
and all 60 region summaries recomputed from their ordered CSVs (20 cases across
baseline, pre-active and post-active implementations). All 12 single-read traces
were byte-identical before/after the active-slab fix; all eight prefix removals
had zero additional write regions after it. This separates its mutation-locality
effect from the independent read-placement problem.

## Bounded index/chunk affinity review

Universal padding of sequence indexes to the chunk allocation size is rejected.
The wide-value experiment increased native index-read region spread and memory
usage. The bounded refinement shares the index's allocation class with data only
when `256 <= chunk_bytes::<T>() <= 512`; outside that interval the index allocates
256 bytes. Its logical radix layout remains 256 bytes in every case. Thus padding
is at most twice the logical index width and is determined by the compiled value
type, not a runtime user setting.

Exact isolated-source review passes: every index construction receives the same
`T`, private operations stay inside the logical layout, and the allocator clears
the whole claimed slot when reusing it for either role. Reference visitation,
cursor revisions, external value allocation and whole-resource retirement do not
change. With the current chunk geometry the sharing interval covers fixed slot
widths 8 through 15; width 7, width 16, external-value links and wide fixed slots
retain compact index allocations. The reviewer directly checked the isolated
42-test native log. Boundary/wide diagnostics, production integration and final
qualification remained separate gates at that isolated-review stage.

The six bounded-candidate u64 Wasm artifacts are not byte-identical to the
universal-padding artifacts. The implementation owner correctly launched fresh
IC measurements rather than transferring those measurements from source
similarity. Native boundary diagnostics restore the compact layout's exact
statistics and ordered reads for Fixed7, Fixed16, Fixed64 and the variable-inline
64-byte profile. External 1024-byte values are covered by source/native sequence
tests, not by this six-profile ordered-range diagnostic. Fixed15, still eligible
for sharing, remains a measured tradeoff: its
native allocated capacity rises 1.284%, and its indexed 32-read trace touches
more 4-KiB regions even though request counts, byte counts and 64-KiB unions stay
unchanged. These are native requested ranges, not measured IC faults or timing.
The bounded policy does not guarantee every eligible cold-read workload improves.
In particular, both eligible Fixed8 and Fixed15 profiles spread their radix-only
reads over 30 requested 4-KiB regions rather than the compact index's three. The
bounded policy limits padding and preserves excluded profiles; it does not
preserve compact-index 4-KiB locality for eligible types.

Production integration source review subsequently passed. The sequence source
and five updated existing test files are byte-identical to the reviewed bounded
candidate. The new `sequence_affinity.rs` test explicitly covers Fixed7, Fixed8,
Fixed15, Fixed16 and external Fixed1024 in both placements. Exact private-slot
byte totals establish the selected index stride, and exact drained slab/block/
byte totals establish one versus two classes. Two grow/drain/reopen cycles also
exercise cross-role slot reuse, stale cursors and complete resource retirement.
The final `accepted-affinity/` qualification cohort below completes the
correctness sign-off for this integrated production source.

## Final accepted-source qualification and provenance

The final native logs have now been independently tallied: 550 workspace, 278
no-derive and four Shop V1 test executions passed, with zero failures (832
overlapping executions, not 832 unique tests). The accepted static-contract log
contains 75 rejected invalid contracts and four successful positive fixtures.
The Wasm build-contract log rejects three invalid access/lifetime fixtures and
accepts a scoped read that releases Store before suspension. Source-policy and
format checks also passed. The independent reviewers ran no builds; this sign-off
checks the qualifier's executed evidence against the frozen source and artifacts.

All 13 newly built Wasm artifacts passed the application and Store suites on
PocketIC 16.0.0. The
[application report](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/apps-report.json)
and [Store report](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/ic-report.json)
record these relevant boundaries:

| Boundary | Executed evidence |
| --- | --- |
| Application composition and conversion | Quickstart, Shop, Workflow and World install and upgrade; Shop performs root V1-to-V2 conversion through Branches and Inventory, adopts settings/descriptions, creates pricing memory, and cleans up before accepting calls. |
| Mixed object fields and pooled reuse | Dynamic tail lengths 1, 32768, 0, 4097 and 17 beside fixed fields; duplicate child replacement and movement; 768 queue entries per placement with 512 removed and refilled; changed-binary keep upgrade and further mutation. |
| IC rollback | A late trap restores both complete exposed Store backing images; an ignored persistent mutation error also traps prior scopes. This is not a claim about comparing every byte of the entire Wasm heap. |
| Root installation and time slicing | A 4,104,926,853-instruction installation spans three execution rounds. Queries during the paused upgrade observe the old snapshot; queued updates execute after V2 installation and cleanup. A late failed upgrade restores both Store images and the old binary. |
| Larger nested graphs and retirement | 1,024 nested modules, 1,024 opposite-placement Cells and an 8,192-resource retirement backlog; bounded reclamation completes, and the selected lookup geometry has the same measured instruction count before/after backlog and reclaim. This is one repeated path, not an arbitrary-graph performance proof. |
| Explicit dynamic conversion | 32 unique child modules in 33 parent entries preserve an alias; a resumable conversion survives changed-binary installation during copy, rejects old handles and reclaims omitted descendants. This fixture establishes correctness and restart behavior, not upgrade throughput. |
| CDK async integration | Cross-subnet calls, callback rollback in both arenas, cleanup, stop/quiescence checks, private timers, restored registration and post-upgrade calls; Store access is released across suspension. |
| wasm64 addressing | Actual retained and stable high-address probes, keep-upgrade preservation and rollback; retained addressing crosses 4 GiB. The stable probe uses sparse adapter markers, not 4 GiB of Store collections. The configured 6-GiB retained test limit is not a claim that a complete 6-GiB heap was populated. |

The independent provenance audit verified all 51 artifact hashes (41 application
and 10 Store artifacts) against their archives and report manifests. Both
243-entry before/after build manifests match each other and the corresponding
frozen inputs. All 253 qualification inputs and 359 final source inputs match
their archives and live files; four embedded harness hashes match archived source.
All 20 hash/size records in
[execution provenance](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/execution-provenance.json)
match, including reports, logs, archives, both executed runners, qualification
source and the PocketIC executable. Inspector/toolchain reports agree with the
artifacts, and the recorded server executable identifies as PocketIC 16.0.0.

No correctness blocker remains. The implementation still deliberately uses
whole-object fallback for dynamic field projection/replacement, integrates private
pools into sequences rather than every collection, retains up to one empty 4-KiB
slab per class, and trades compact-index 4-KiB locality for shared allocation
classes in eligible sequence profiles. Performance reports must preserve those
limits and distinguish native requested ranges from actual IC measurements.
