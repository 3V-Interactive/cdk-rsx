# Independent qualification and benchmark review

16 October 2026. This review inspects the rooted format-7 implementation's
qualification evidence without changing production code or running concurrent
builds. Historical experiment artifacts are read-only. Three independent readers
cover qualification/provenance, the module-field workload and the matched
mo:fast comparison.

## Evidence status

| Evidence | Audit status |
|---|---|
| Implementation snapshots | Original and final 333-file archives match their manifests; final current files match `final-source.json`. Only Shop's settings service changed between snapshots. |
| Previous production evidence | All 137 entries in `before-sha256.json` match. |
| Module-field baseline | 90 samples, 30 groups, three identical trials; source, Wasm, checksums and complete resulting states passed. |
| Module-field final | 90 samples; all 30 instruction and four footprint rows passed; no body/loop regressions. |
| Real application and low-level IC qualification | Final app rerun and low-level IC execution passed; all archived artifact/source/harness and executable hashes verified. |
| Native/build contracts | Logs show 489 workspace tests passed, three ignored doctests; separate no-derive 246, Shop V1 four and projection three passed. Compile fixtures detailed below. |
| Existing Map cohort | 336 samples/112 groups; controls, memory, all 112 summary rows and provenance passed. Small RSX regressions documented below. |
| Existing collection cohort | All 846 observations/282 cases, provenance, sequence tables, footprint and regressions passed. |
| Matched mo:fast rerun | 432 observations/144 cases; fresh runner, exact controls, full tables and final report ratios passed. |

All listed runs and archival reviews are complete. No numerical, provenance or
interpretation blocker remains. The final consolidated report is
[`bench-2026-10-16-173800.md`](../../../bench-2026-10-16-173800.md). Every linked
path resolves, and all 333 final production-source hashes and 137 original
evidence hashes still match at signoff.

`source-frozen.json` and its archive remain immutable evidence for the completed
module-field cohort and initial application run. The final snapshot changes only
`ver1/canisters/shop/src/settings/mod.rs` to use the generated banner setter.
`final-source.json` and its archive contain that exact revision; every one of
their 333 hashes was independently verified. Final app qualification uses that
snapshot. The benchmark implementations do not compile the Shop service.

## Comparability and timing

The module-field baseline uses the archived format-6 runtime, adding only the
new benchmark application's workspace member and lock entry. All 314 extracted
runtime-source hashes match except those deliberate workspace additions. Three
compile-time documentation includes are supplied separately and hashed. No Store
implementation source comes from the concurrent format-7 build.

Baseline and final module-field apps have the same logical fields, constructor,
root topology, two injected clients, loops, getters and verification. The
intentional API change is scalar assignment: the baseline edits the whole module
record; the final app uses its generated setter. This compares the normal app
path across a representation change, not identical encoded bytes or identical
instruction sequences.

Both module-field cohorts have exactly three identical trials per configuration.
Every checksum and complete resulting state was checked independently. All
baseline/final Wasm, source-manifest, runner, server and compiler provenance
matches. For 1,024 client pairs (2,048 field operations), retained/stable body
speedups are 3.97×/3.57× for scalar reads, 11.83×/11.88× for scalar writes and
3.25×/3.32× for Deque pushes. These access the same child repeatedly. They do not
measure 1,024 distinct objects or a wide graph. Allocated fixture bytes decrease
from 22,016 to 21,248; block/resource counts and backing capacities stay equal.

There are five workloads, three batch sizes and two placements. Every batch
contains pairs of client calls, so one pair is two field operations. Each trial
installs a fresh canister and saves its initialized snapshot. Every measured call
restores that snapshot, with no verification query between restore and timing.
The runner verifies all scalar fields, the referenced Cell and the full Deque
afterward. Body counters include generated root/Store scope acquisition and
finalization; loop counters exclude those outer operations. Neither interval
includes Candid request/reply processing or complete-message accounting.

The matched mo:fast timed runner and Motoko sources/controls preserve the earlier
fresh comparison. Final RSX Wasm, source manifest, toolchain and embedded build
metadata were refreshed for format 7. The runner's checked build inputs bind the
245-file benchmark source manifest and all 333 frozen production sources.

The first attempted matched rerun reused a cached runner containing the old
experiment directory, so it executed format-6 controls again. It is excluded
from the format-7 evidence. The owner rebuilt the runner with a distinct package
identity; its executed bytes contain the new directory and no old root path.
Every original matched experiment hash still verifies,
including its raw results: deterministic serialization preserved those bytes.
The accepted run wrote its result in the new directory and matches the newly
built RSX artifacts and refreshed checked source/build provenance.

## Actual IC qualification boundaries

The application and low-level harnesses validate before/after source manifests
and exact Wasm/inspection/toolchain artifacts before executing and before writing
their reports. Their reports contain the executed harness-source hashes. They
identify PocketIC by version; the qualification archive separately records the
exact server and runner-executable hashes without changing frozen source merely
to add report fields. In final `execution-provenance.json`, exact server and both
runner executable bytes/sizes match.
The 17:40:45 app rerun includes the final Shop setter edit. Its 41 artifact
entries, 230 source entries and embedded harness hashes all match current and
archived evidence. The IC report's ten artifact entries, 230 source entries and
two harness hashes also match. Both archives preserve equal before/after source
manifests.

The static-contract log contains 68 rejected contracts and three positive
controls, not 70 rejected contracts plus one positive control. Four additional
isolated nested `OBJECT_ALIGN` cases are rejected. Wasm compilation rejects three
invalid access/async contracts and accepts the scoped-release control. All
recorded native runs have zero failures. Test counts across feature configurations
are executions rather than unique test identities.

The new low-level typed-field probe attaches retained and stable child modules
to one named root and uses normal bound services in one shared Actor frame. It
checks generated fixed-field writes, a neighboring sentinel, a bounded string,
referenced Cell growth to 32 KiB and Deque access. A late trap follows successful
mutations in both placements; the harness compares logical snapshots, the full
exposed retained Store byte range and complete stable memory afterward, then
successfully writes and upgrades to a different
binary using the same probe schema. Application qualification independently
exercises generated root installation and composed V1-to-V2 conversion. The
probe alone must not be described as changed-schema conversion qualification.
The retained comparison excludes the anchor, transient/static areas and spare
Wasm capacity, so it is not a whole-linear-memory image comparison. Logical
snapshot equality separately checks both exposed lengths after the trap.
The executed comparison covers 1,077,248 exposed retained bytes and the complete
1,114,112-byte stable image. Separate actor tests exercise a roughly 4.105-billion
instruction conversion over three observed rounds, queued calls, late failure
and old-binary preservation. The async fixture executes 64 callback-trap cleanup
cases, held-Store rejection, in-flight upgrade rejection and successful calls
after draining and upgrading.

Source inspection and completed historical tests do not substitute for executing
the new artifacts. Performance comparisons must use this round's verified
artifacts and preserve regressions, capacities and allocated-byte statistics.
Capacity and allocator accounting do not measure peak transient memory, physical
resident pages or copied bytes. Isolated typed-access experiment ratios remain
separate from these complete rooted workload results.

## Existing Map regression gate

The standard Map cohort contains 336 verified observations and exactly three
identical trials for all 112 configurations. Its 245 source hashes, four executed
Wasm hashes, runner and exact PocketIC hash match; the report's archived raw JSON
is byte-identical to the measured output. All 112 CSV summary rows independently
recompute from raw observations. The format-6 comparator is byte-identical to
the archived `before/` cohort.

All upstream controls, construction traces and memory/allocator/capacity records
match the previous production cohort exactly. Existing benchmark endpoints and
services are unchanged; only the workspace manifest/lock gained the separate
module-field application. Every one of the 56 RSX method-body cases slightly
regresses, from 0.0064% to 0.9063%. The three cases above 0.5% are retained single
hits at 100 entries (+0.9063%) and 1,000 entries (+0.5236%), and stable single hits
at 100 entries (+0.5209%). Every single-hit sample adds exactly 1,037 instructions.
This is a small measured fixed regression, not evidence of faster tree access.

The automatically generated standard Map report retains explicitly labeled
historical PocketIC-10 mo:fast columns. Those are not the current matched
comparison. The consolidated conclusions must use the new PocketIC-16 cohort
and keep different counter boundaries and fixtures separate.

## Collection cohort

The collection runner, server hash, toolchain, workload, sizes and trial counts
match the format-6 baseline. All timed canister/service/protocol source files
match. These services bind collection handles directly at startup; their costs
must not be confused with the module-field benchmark that projects the handle on
every call. Deque removal is one front pop per item. Ring overwrite is one push
and implicit eviction into a full ring. Log removal is one prune call removing
32 entries, normalized per removed item. Blob units vary by operation (bytes for
build/prefix, ranges for reads); Cell population is payload bytes and each read or
write is a whole-value operation. A Deque scan of 32 values is one page scan
normalized per returned entry, not 32 separate API calls.

The final cohort has 846 observations across 282 configurations, each with
exactly three identical counter and memory observations. All 16 final Wasm and
245 source hashes match; the 16 archived baseline Wasm and 217 archived runtime
source inputs also match. All nine selected sequence/Deque instruction rows and
the consolidated footprint values recompute independently.

There are 113 improved and 169 regressed method-body cases. Of 28 regressions
above 0.5%, only retained AppendLog pruning 32 entries at a 10,000-entry population
exceeds 1%: 9,597.6875 to 11,401.5 instructions per removed entry, or +18.7942%.
The next-largest body regression is the retained 100-byte Blob prefix read
(+0.9734%). Other body-counter regressions stay below 1%; this is not true of
inner-loop counters. Twenty-three loop cases regress by at least 1%, including
pruning (+27.62%), the small Blob prefix read (+3.70%) and sequence misses
(approximately +1.60–1.69%). Neither counter supports describing every collection
workload as improved.

At 100,000 entries, all three sequence families and both placements reduce
allocated block bytes from 3,326,976 to 1,673,216, or 49.7076%. The allocated-block
count remains 3,243 and live resources remain three. Retained Wasm capacity falls
from 21,102,592 to 18,939,904 bytes; stable placement's stable capacity falls from
4,259,840 to 2,162,688 bytes. Other backing capacities stay unchanged. Every
Set/NodeStore/RTree/Cell/Blob saved memory/state/capacity record is unchanged;
RTree traversal counts also match. Allocation savings therefore do not imply
that total canister memory halves, or that unrelated structures changed layout.

## Final matched mo:fast comparison

All 432 observations form 144 configurations with three identical trials. The
review independently reconstructed all 54 build traces and checked all 378 point
observations. Every one of the 144 Motoko observations exactly matches the
original cohort. All 48 body, ten loop and 18 memory rows in `TABLES.md`, plus the
consolidated report's ten rows (30 medians and 20 ratios), match the raw data.
The 20 Map/collection Wasm artifacts in the final benchmark archive also match
their recorded execution hashes.

At 100,000 entries, Queue construction still costs 10.1084× retained and 10.1065×
stable versus mo:fast in the measured body interval. Push32 ratios are
41.5912×/40.8525×; pop32 ratios are 22.5030×/39.8252×. The sequence implementation
has improved, but these results do not establish parity with mo:fast. Map's
distinct-hit ratios remain favorable within the measured interval while its
construction cost remains approximately 5.5× higher.

The report correctly separates total module-field batches from per-operation
collection counts, method-body deltas from inner loops and whole-message costs,
and repeated-key batches from a separately warmed lookup. Candid decoding and
encoding are outside the matched intervals; root scope setup and some result
construction are inside. No universal cold-cache or whole-message billing claim
is supported or made.

The original matched archive's entire 152-entry final manifest remains exact.
Its result hash is `9788a7b373003292d7a302b816bd67393029eedfeee928547362cd0672c74b1f`.
The accepted candidate's result hash begins `4e83ec4e` and its executed runner
hash begins `b30d8699`; complete hashes are in the candidate provenance. The
cached-runner incident was resolved without changing any original evidence bytes.
