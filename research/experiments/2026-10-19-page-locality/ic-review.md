# IC review: actual Rust page-locality experiments

Ongoing review. Production selection waits for the actual candidate's source,
matched Heavy16 results and lifecycle evidence. The Python study is a hypothesis,
not evidence of a Rust speedup. Sibling `/srv/shared/ic` stays read-only.

## Custom-server preflight and tiny actual calibration

[Server preflight](server-preflight.json) pins the user-provided custom binary
`ee3ef3cd56bf6d08f13242f239b0f489cdeb1c75fcdd942eba7c5dc1d5a7f1f2`,
which reports 16.1.0. Its reported build source is the dirty local tracing branch
on `ee8086a9…`, not the official 16.1 release. That correspondence remains
user-reported; experimental use is authorized without rebuilding IC. Existing
16.0 matched results keep their original pin. See the
[API/source review](../page-profiling/pocketic-memory-access-tracing.md).

[Actual calibration](calibration/actual-01/results.json), SHA-256
`6dd1431bd0930a9e202a76960a1ed84d007fe794bf30011f329b4867e7dde72b`,
passes **58 assertions** with 18 recorded executions. Binary, fixture and host
source pins match before/after. The isolated server exited normally and was
reaped. No IC or Rust compilation was needed: one existing Wasm64 body fixture
was reused and an 836-byte fixture was compiled with WABT from the local tracer
source test. The exact command and input hashes are saved in the preflight.

- Five heap cases, each in two separate entries, have identical body Counter0
  spans with tracing off/on. First/repeat deltas confirm 80k access, another
  80k dirty transition, and no repeated charge within one entry.
- Identical-address copies show the actual read-only source-region behavior,
  not the logical write-range model's overestimate. Argument/reply page zero
  still dirties. Overlapping copies dirty their source/destination region.
- Native ranges, `80k*(A64+D64)`, per-entry resets, ordinary-query dirty-ignore,
  self-call and callback separation, call-context linkage, timer and trapped
  writes match expectations. Stop retains records and excludes a later short
  update. Trace-control HTTP operations create no canister execution rows.
- Composite queries, long DTS, aborts and install/upgrade hook coverage remain
  source-reviewed, not additional actual-test claims. Small-body equality is
  not zero host overhead or a whole-workload scheduling proof.

The host analyzer's four tests pass and it consumes these actual records:
16 successful replicated entries, one ordinary query and one trapped update
are separated correctly. The successful entries have A=37, D=27 and 5,120,000
heap instructions. This intentionally memory-heavy fixture is not a Heavy16
page-share estimate; composite callback separation is unit-tested only.

Reproduce the tiny fixture run with `calibration/trace-conformance.mjs` and the
explicit paths in `calibration/actual-01/launch.json`. It uses its own ephemeral
server and never clears another experiment's trace records.

## Trace windows and measurement interpretation

Native records are **heap accessed and dirty regions**, not all reads or stable
memory attribution. All heap arenas and system-call heap buffers share one
64KiB region coordinate system per complete execution. New calls/callbacks get
fresh sets; DTS continuations retain them. Do not add fees already included in
execution instructions or infer avoidable cost solely from first ownership.

The selected detailed slice is three busy rounds, while the ordinary workload
continues through its normal publication/maintenance tail. Preserve exact start/
stop round, IC time, sequence boundary and before/after useful work. Changed
packing can put unequal steps/frames in the same round window. Compare functions
and comparable work cohorts; do not extrapolate the slice's fee share to the
whole workload or claim lower latency from it.

Tracing is selected at **execution start**. A selected paused DTS execution can
finish and append after stop; an execution already running before start can be
absent. Export again after ordinary completion to capture late-finished selected
entries. Stop is not a promise that the recorder can never append again.
Traps that finish have rows; aborted attempts can be absent. Keep these outcomes
separate. Composite callback API strings lack the word `query`; the host analyzer
now excludes `composite reply callback`, `composite reject callback` and
`composite cleanup` with all query/inspect outcomes.

Heavy16 mainly exercises workflow execution, scheduling, queues, transport,
callbacks and allocation/reclamation, with minimal/scalar reducers. The separate
populated-ledger workload is needed for tree-layout policies. Neither that
simulation nor a page-address slice proves production upgrade safety.

Independent replay of the existing RRT raw exports checks every compressed/raw
hash, native fee formula and dirty-subset relation. The completed workload has
25,528 successful replicated entries, 528,371,423,672 instructions and
131,531,120,000 heap-page instructions (A=908,835, D=735,304); 1,646 query rows
are separate and no error row is present. The three-round cohort has 2,120
successful entries, 21,500,568,070 instructions and 9,467,760,000 heap-page
instructions (A=66,932, D=51,415), plus 40 queries. Its 1,855 admissions and only
20 workflow turns make its approximately 44.0% page share unrepresentative of
the complete workload's 24.89%. These are unchanged-artifact baseline findings,
not allocator-candidate results.

The HRRT slice independently matches all 16 raw/index hashes: 2,248 successful
replicated entries, 13,852,803,671 instructions and 8,443,840,000 heap-page
instructions (A=60,083, D=45,465), with 48 queries and no errors. Its 60.95% share
is also cohort-only. HRRT completed 77,919 workflow steps during these rounds,
versus RRT's 6,977. Matching round numbers does not make these equal-work page
or per-entry comparisons.

## Runtime allocator source gates

The proposed transient frontend keeps the existing codec arena and raw large/
overaligned paths. Review origin tags independently of the current codec scope:
allocations may outlive that scope or an await. Realloc must preserve the old
allocation on failure, copy the required prefix, route deallocation to its real
owner, and respect requested alignment. Descriptor-offset tags need checked
width/range encoding. The current candidate stores both descriptor and backing
offsets in u32 and statically limits the whole transient extent below 2GiB,
keeping its tag bit disjoint from raw Arena offsets. It does not establish a
general allocator for backing addresses above 4GiB. No byte loan may cross
a growth, callback or relocating operation. No reset at message boundaries.

Compact descriptor fields and list transitions must cover actual allocation,
free and empty-page release without calling the global allocator recursively.
Retained capacity and startup/KEEP reset policy remain protected. Native gates
alone cannot establish actual Wasm startup, rollback or future-buffer lifetime.
The lifecycle fixture's impossible realloc size and returned pointer are now
opaque, preserving the failure check against the earlier LLVM-elision issue.

The revised metadata reservation shrinks only a free terminal raw-Arena extent,
preserving its predecessor tag and excluding the bank from future coalescing.
It fixes the first draft's interleaved permanent-bank capacity obstruction.
Each warm-empty pressure pass inspects at most 71 class heads and detaches a
row before freeing its backing. A failed segment request followed by raw fallback
can invoke two such passes. Banks remain reserved until startup, including
an unused bank claimed before backing allocation fails; this is high-water
capacity, not fully returned memory. Their dense tail placement can still touch
a cold 64KiB region. Source inspection establishes these invariants, not a
measured locality gain or the final candidate's lifecycle qualification.

Exact source review of frozen `f1244b00ffd0e8ec70c2e5b8cfe828261c876326`
matches the five runtime-file hashes reported by its owner and finds no source
safety blocker. Repeated tail reservation, failed-reservation preservation,
live predecessors, terminal coalescing/resize and upper-origin bank tests are
present. The owner reports 25 normal and 26 page-profile native tests passing;
these were not rebuilt in this review. Spare descriptor rows are consumed before
another bank is requested, so the permanent reservation follows metadata
high-water use rather than leaking a bank per allocation or message.

The exact runtime candidate's actual Wasm lifecycle gate passes independent
review at `rrt/tmp/perf-round9/lifecycle/candidate/`. Result SHA-256 is
`7de237435165aae4bfc535c288feeb5367f2a364b33cb69665e5257ec5711f10`.
All 17 input guards, 490 source-manifest hashes, distinct V1/V2 Wasms and equal
DIDs match. On the official pinned PIC16.0, 65 size/alignment/realloc/failure/
zeroing cases run before and after changed-binary KEEP; decoded and ordinary
general buffers survive await with competing pressure, queries and traps.
Quiescent KEEP resets transient state and allocator metadata together while
preserving the retained root. This is not live-future persistence across an
upgrade. The owned server is reaped; no additional run was needed for this audit.
The ordinary Heavy16 candidate artifact `98b88d4e…` also matches its build/output
receipts and all 675 archived source files match frozen Git and current bytes.

## Frozen runtime candidate: measured decision

The fresh feature-disabled control is exact `296f6309`, artifact `4cb1d6f0…`;
all 674 archived files match Git/current source and the canonical output hash.
The final control and `f1244b00` candidate run unchanged ordinary artifacts on
the same custom server, with tracing enabled before admissions and through the
normal publication tail. Only the final raw trace is archived. Every primary
JSON snapshot can be reconstructed exactly from the final per-canister sequence
prefix: its recorded raw byte length and SHA-256 match, and primary plus tail
totals close. Queries and errors are separate; no error row was recorded.

| Finished successful replicated entries through tail | Control | Runtime candidate |
| --- | ---: | ---: |
| Entries | 25,528 | 25,546 |
| Complete instructions | 528,369,814,312 | 524,073,531,143 |
| Included heap-page instructions | 131,531,120,000 | 134,396,240,000 |
| Accessed / dirty region events | 908,835 / 735,304 | 922,990 / 756,963 |
| Tail instructions | 15,063,728 | 24,602,245 |
| Primary + tail rounds | 84 + 2 | 80 + 2 |
| Complete cycles | 1,244,164,617,519 | 1,235,660,312,382 |
| Fleet logical Wasm bytes after tail | 17,827,889,152 | 17,822,646,272 |

Both finish exact work, 1,024 canonical block checks and all sixteen final
certified tips at 1,724, with retry bytes preserved, all application/transport/
scheduler tails zero and sent/received/ACK batches balanced. Raw/index hashes,
per-entry fee formula and dirty-subset relations pass independent checks.
Result hashes are `7aec8f900e34a3e92571fc3be2d9e92bf9ce7476972f813991cdcadbca019ace`
and `79f369795d19166fe64d66f77f6c058d75021e06b86ef8d8d4fa47a69b185af6`
under `runs/rrt-feature-off-control-complete/` and
`runs/rrt-runtime-segments-complete/` respectively.

The candidate saves 4,296,283,169 total instructions while **adding**
2,865,120,000 heap-page instructions. The remaining instructions fall by
7,161,403,169; this does not identify one algorithm or exclude other IC API
costs. This is not a measured page-locality improvement. Host recording adds no
Wasm probe, but its overhead and source/binary correspondence retain the
preflight limitations above.

The populated SDK screen independently matches all 96 intervals / 856 updates
per arm, artifact hashes, source/execution guards, observer counters and business
actions/outcomes/state. Summed instruction regressions are **+27.6474% heap,
+33.0983% retained and +45.6133% stable**; the upstream control is exactly
426,177,970 in both arms. This blocks broad SDK adoption of the frozen candidate,
despite its Heavy16 improvement and lifecycle pass. The compact-directory layout
must be revised and measured again; no production allocator is selected here.

Short, populated SDK traces then isolate three calls on the unchanged screen
artifacts. All 78 guards, exact before/after HTTP sequence deltas and tracing
off/on/historical outcomes, state, memory, cycles and wrapper totals match.
The native complete-entry total equals the wrapper observer for these three
artifacts/calls only. Added heap regions are both accessed and dirtied:

| 100k populated call | Added 64KiB heap offsets | Added heap instructions | Other instruction change |
| --- | --- | ---: | ---: |
| Retained preview | 33, 34, 255 | 480,000 | −644 |
| Stable transfer | 33, 34, 35, 255 | 640,000 | −856 |
| Stable preview | 33, 34, 35, 255 | 640,000 | −668 |

No old region is removed. These measured regressions are explained by heap
footprint; they do not establish the objects at each address or a prebody phase.
Prefix metadata alone cannot remove all three/four extra regions. The raw and
comparison live at `rrt/tmp/perf-round9/sdk-screen/native-trace/`; comparison
SHA-256 is `e52777d204cd5e7f974490d88d7255e253213bd0c7e3c47a7ab32e60a049a820`.
All owned servers are reaped. A new unified extent/slot allocator is authorized
for source work; its gates are separate from this rejected prototype.

The tracer omits aborted DTS attempts. Source defaults allow only four paused
executions and abort excess low-priority ones; application checkpoints also
abort paused work every 500 batches. The earlier complete baseline's maximum
finished entry is 525,965,375 instructions, well below the default 2B slice, so
no observed long execution suggests this trigger fired. This is not an abort-
counter proof. Report finished execution totals rather than all replica work.

## Retained private-slab source gates

The current proposal uses actual 256B–4KiB buddy backings including the 64B Store
and 64B slab headers, starts each resource/class with its smallest fitting slab,
uses 4KiB refills, and never moves
live slots. Release searches one aligned two-byte live-start word for the
pointer's **arena-relative** 4KiB window. Valid backing non-overlap means no
other live Store start can intervene inside its extent. The candidate then
checks independent live authority, header/alignment/incarnation, owner, kind,
actual extent, stride, live slot and control before mutation.

A 16-start word cannot straddle a 64KiB tracking region and contains the old
one-byte authority read. This avoids a new scattered search, but does not prove
an instruction reduction. Neighbouring owners/nonpool blocks, stale interior
headers, every slab order and first/last slots need focused tests. The saved
format changes and rejects the abandoned format; no compatibility reader is
required. Frozen `67a893de` Store/pool hashes match the source reviewed here.
Its owner reports 920 Store/Collections native tests and doctests passing.
Independent actual Heavy16 checks pass exact work/certificates/tails and native
trace arithmetic. It takes 86 + 2 rounds, with p50/p95/max 34.2/45.0/49.8s,
versus the reused control's 84 + 2 and 31.8/43.8/47.4s. Fleet logical Wasm
allocation falls by 35.75MiB; that does not establish an acceptable latency
tradeoff or FORMAT12 KEEP safety. No actual lifecycle qualification is claimed.
These collection-private slot addresses still rely on a current trusted
collection path; the change does not add independent generational identities to
raw slot pointers.

## Replacement source review and server requalification

The unified allocator frozen at `67ea420455a86157bf8d86500259ff409d79e375`
removes the old Arena/CodecHeap backend layering. One 32-byte external row owns
each physical extent or slab; one pointer tag selects that row for release and
realloc. The 32KiB codec preference, bootstrap gap and scope-independent
allocation lifetimes remain. The first metadata bank occupies the lower prefix;
overflow banks shrink only terminal free extents. Separate prefix/overflow spare
heads avoid making every later small allocation consult a cold overflow bank.
Exact-fit allocation does not require a spare row. Metadata growth reloads the
selected free extent before publication. No source-safety blocker was found.

Reviewed SHA-256s are `32e3a2a05ceb5fcc0a89ec937cb4e1c4bf2c1df41b2a0d8638f05d2de0d95baa`
for `transient.rs`, `4025e74d5230638db628f17c3cec4fb916f4030519e5a518ea9d33fbac77a469`
for `codec_heap.rs`, and `c48484b4e7c1e505cd021b28e16e2b0589cb2ff881d156be58a8c62fc8a66e2f`
for `wasm.rs`. The native receipt reports 16 default and 17 profiling tests
passing. This source review and those native tests do not reuse the rejected
`f1244b00` lifecycle pass as proof of the new allocator.

The user-managed custom server changed to SHA-256
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`
(still reporting 16.1.0). Its immutable copy is pinned by
`server-preflight-1fc9.json`. All ten previously pinned tracer source files
remain identical, but the binary and whole tracked source-diff hash changed;
there is still no reproduced binary/source build correspondence. The fresh
58-check calibration and every off/on body span match the earlier server.
The unchanged SDK control matches all 96 intervals / 856 updates exactly.

The fresh unchanged Heavy16 control also matches every per-canister execution
field except the recorder's cross-canister sequence ordering. Independent raw
hash and primary-prefix reconstruction checks pass: 25,528 completed successful
replicated entries total 528,369,814,312 instructions, including
131,531,120,000 heap-page instructions. Its primary totals are 528,354,750,584
and 131,517,120,000 respectively. Work, round series, cycles, latency, memory,
certificates and all 1,024 samples match the previous server. This establishes
equivalence for these measurements, not arbitrary source/build equivalence.
The fresh result under `runs/rrt-feature-off-control-complete-server-1fc9/` has
SHA-256 `0bd10f5c5d0b4203d140574007338a72cebe4f684a7ea21ec4e22c55dbec183c`.

## Unified first screen and compact correction

The unchanged `67ea4204` SDK artifacts still regress: the matched populated
100k screen contains 24 intervals / 214 updates. Retained totals rise from
227,980,733 to 245,526,582 (+7.6962%); stable totals rise from 204,473,617 to
223,225,472 (+9.1708%). Business actions/outcomes/state, observer deltas,
artifact hashes and execution/source guards match. Three short native probes
each add only heap region 33, both accessed and dirty, with no removed region:
+160,000 page instructions. Other instructions rise by 18,466 for retained
preview, 20,350 for stable transfer and 18,810 for stable preview. All 72 native
input hashes, raw HTTP sequence deltas and off/on/historical call comparisons
pass. These are observed call footprints, without object or phase attribution.
The comparison hashes under `rrt/tmp/perf-round9/unified-screen/` are
`832b5da7ba17767f24f365c179350fd85a299e3ea5885737c431a54087acde94`
(`cheap`) and `ae164b22d1107d8a131d34f9113a4779079689972ca1044ae73a7d8783fc0e41`
(`native-trace`). This checkpoint is not selected.

The next source-only correction, `8eee166787b91e698ea0b509483a78f00a913d88`,
uses `max(128, stride)` for a first extent and retains an empty first extent
only for strides at most 256 bytes. A larger first extent clears its starter
bit, unlinks from the class list and uses the existing row/coalescing path on
last free; no live address moves. Full-to-available reinsertion before removal
is coherent, and live starters still prevent duplicate starters. The frozen
`transient.rs` hash is `2f10cc138599cee5f717f2937f1a0b277fb8a5bceb2e5e0e1b7d29644468e0c7`;
other runtime hashes above are unchanged. Native 17/18-test receipts match;
source review finds no new blocker. The native all-class locality test does
not establish actual SDK page totals, lifecycle safety or Heavy16 performance.

The subsequent unchanged `8eee1667` SDK screen and three native probes pass
independent artifact/guard, business-state, observer and raw sequence-delta
checks. The 24 intervals / 214 updates total 234,166,404 retained instructions
(+2.7132%) and 206,376,404 stable instructions (+0.9306%) against the same fresh
control. Retained preview still adds only region 33 accessed and dirty:
+160,000 heap-page instructions and +20,441 other instructions. Stable transfer
and preview now have exactly the baseline page sets, with +25,189 and +22,638
other instructions. The residual is not a CPU-only measurement: the tracer
isolates heap-page fees, not every IC API or stable-memory cost. These probes
support the reduced-footprint mechanism without qualifying the remaining
regression. All 72 native input guards and cleanup checks match. Comparison
hashes are `0ee5bc40d70a8520347371da4eb7e7fa8c2e8bc6ff2fbbfec405ac51dde9e181`
(`unified-screen/compact`) and
`5cbb5c5f2d2d172f2e1a88c66b70fe7842d81745434d866827760b4ef3896a87`
(`unified-screen/native-trace-compact`). Actual lifecycle and Heavy16 gates for
this correction remain separate and pending.

## Diagnostic allocation evidence and computation lanes

The first allocation diagnostic accidentally ran the page-profile transform
over the recorder's scratch and is invalid. The corrected diagnostic uses the
separate `allocation-trace` feature at `a09edf4c`, retaining ordinary final
validation. Its final source is `817dacc3`; the prepared artifact has no
page-profile metadata or observer exports. Independent checks match all 55
execution inputs, 429 source guards, artifact hashes and raw HTTP sequence
deltas. Recorder-off preview has the ordinary `8eee1667` page sets; enabling
recording adds only scratch region 257 accessed and dirty. Outcomes, state and
memory agree; diagnostic instructions are not ordinary performance results.

The recorder captures 116 events without overflow, exporting four region-33
matches and three preceding context events. A 64-byte request lands at
`0x2115e8` in a 4KiB bulk extent following a 16KiB slab used by a 1600-byte
request. The larger slab's event reports three live/bumped slots; it is not
evidence that the entire slab was created during this call or can be reclaimed.
Only the matching subset is exported, not the full allocation history or
source call stacks. Results at `unified-screen/allocation-diagnostic-final/`
have SHA-256 `24b00f81996630e4bca56d0b6e9cf444456d7b8d85d0b283e98791a0771d17ee`.

IC source at pinned `fc21803c` and local `ee8086a9` agrees on application bulk
metering: emitted `memory.fill` and `memory.copy` cost 100 plus the runtime byte
length, in addition to operand/control instructions and tracking fees. The
dynamic helper subtracts the size once; Wasm64 does not double this component.
Scalar Wasm64 loads/stores cost two. See
`rs/embedders/src/wasm_utils/instrumentation.rs:414`, `:950` and `:1258` in the
read-only IC source. Repeated overlapping fills still pay their byte component;
they share the execution's page unions. Splitting a fill into many tiny bulk
operations adds a fixed charge per emitted operation. Actual emitted code and
paths, rather than native byte counts alone, determine the saving.

Native writer simplification frozen at `5207f4a2` covers record gaps/tails and
enum/Option tag padding and inactive payloads, delegating each active child's
complete-slot write. All active production manual writers reviewed either
write their entire padding-free representation or delegate to a complete
writer. Two previously accepted partial-writer fixtures were corrected; a
nested manual padded writer exercises the stronger unsafe author contract.
Inlining lower/lift changes no ownership or ABI rule, but emitted copies,
spills and measured performance still require qualification. The earlier
focused test receipt predates the final manual-fixture changes.

Store graph simplification frozen at `1d0aeda22725861440ea2b8dbc1048e75dd13eb3`
retains constant-space parent/grandparent/leaf facts, re-reads its already
admitted insertion path before mutation, and carries no backing loan across
allocation. Narrow publications patch still-present exact cache entries;
allocator-changing operations still refresh the source descriptor first.
Reviewed `graph.rs` SHA-256 is
`65d394257e49fdaba59ab645e9e4e47599e6d4a8619342d32c0fe6125a34067e`.
No source blocker was found. Its owner reports the complete 917-test native
gate passing, including collision/growth, branch promotion and bounded cleanup;
actual SDK, lifecycle and Heavy16 qualification are distinct pending evidence.

## Combined simplifications and populated-heap follow-up

Independent reconstruction of the combined ten-change run matches every saved
completed trace and per-canister primary sequence prefix. The complete matched
Heavy16 instruction total is 426,824,884,238 versus 528,369,814,312 (−19.2185%);
the included heap-page component is 117,049,360,000 versus 131,531,120,000.
Primary and ordinary maintenance take 69+2 versus 84+2 rounds. The exact workload,
1,024 block checks, all sixteen final tips at 1,724, saved retry bytes and
transport/callback closure pass. Complete cycles are 1,035,131,069,160 versus
1,244,164,617,519; p50/p95/max latency is 24.6/33.0/38.4 versus
31.8/43.8/47.4 seconds. These are finished replicated executions; the recorder's
aborted-DTS omission and the non-CPU nature of the residual remain unchanged.
The existing run is `runs/rrt-simplification-ten-combined-server-1fc9/`.

The independent focused lifecycle check matches all seventeen before/after/current
input hashes, two distinct final Wasms and unchanged build-source records.
Result SHA-256 is
`4159eb71578566393e7aedd8a2342cad2171531f53f07cda7af2855f279943f3` at
`rrt/tmp/perf-round9/lifecycle-combined/candidate/result.json`. All 65 allocator
transitions repeat after changed-binary KEEP; compact/fallback pins, held general
buffers, query discard and active/late-trap assertions pass. This gate uses the
reported pinned PocketIC 16.0, separately from custom-server performance runs.

The populated SDK screen still reports a heap regression. A targeted diagnostic
uses the unchanged control and combined heap Wasms on custom server `1fc9e6f5`;
no Rust or Wasm build is involved. Each business case starts with the exact
historical shuffled 100,000-account/stock and 10,000-receipt population, verifies
every seeded record, performs one unmeasured no-op, then traces the first two
historical distributed actions without intervening warmups. All outcomes match;
the sum of finished native entries equals the wrapper-counter delta. Ten listed
inputs remain unchanged, and the owned private server exits and is reaped.
The two preceding host-only failures (typed-array comparison and unavailable
client deletion convenience method) are preserved separately.

| Case | Additional heap-page instructions, calls 1 / 2 | Other instructions, calls 1 / 2 |
| --- | ---: | ---: |
| Transfer | 400,000 / 240,000 | 21,755 / 3,222 |
| Checkout | 480,000 / 400,000 | 26,089 / 3,685 |
| Preview | 480,000 / 400,000 | 21,067 / 3,402 |

Region 242 (`0xf20000` relative to Wasm memory) becomes accessed and dirty on
all six candidate calls; region 255 does so on five. The new allocator's tail
metadata is a source-supported explanation, but payload regions also move, so
the aggregate difference cannot be assigned entirely to metadata. Across these
six calls, 2,400,000 of 2,479,220 extra instructions are the measured heap-page
component. This is direct evidence for these calls, not an extrapolation to all
214 heap updates or an instruction estimate from page counts alone. The result
is `rrt/tmp/perf-round9/unified-screen/native-trace-combined-heap/result.json`,
SHA-256 `cafee2cab06b5b618c90ff6f4213255227dcc2564355eb0b4224f884613d846f`.
The author/source review and successful lifecycle proof do not erase this
measured workload tradeoff.

## Shared physical-page provider: architecture review

The next proposal replaces the fixed 1GiB runtime partition with one provider
of pinned 64KiB runs for runtime and retained allocation. The existing global
address maximum remains a platform limit, shared by both clients; it is neither
a runtime reservation nor a request to grow memory to that address. Stable
memory remains a separate IC address space. This is an accepted implementation
direction, not source, lifecycle or performance qualification.

The revised common page at `STATIC_LIMIT` is entirely reserved: Store may expose
only its first 512 bytes, while provider metadata, the owner table and exact
run-boundary bitmaps occupy other bytes. Runtime receives separately owned pages.
This resolves an earlier mismatch between a proposed half-page seed and the
runtime heap's whole-page ownership/release contract. Dense 17-page Store runs
preserve the 1MiB block ceiling without reserving 2MiB alignment gaps. Provider
admission must stay outside already admitted native node traversal.

Implementation review must establish all of these contracts:

- Safe retained windows, indexing and reborrows reject runtime/free/control
  holes; raw native pointers cover only admitted live Store spans. A common-page
  owner bit alone cannot authorize Store access to provider bytes.
- Owner and run-boundary updates are allocation-free and non-reentrant. Release
  uses exact current-run authority; unrelated runtime activity cannot release or
  relocate a Store loan. Native test backing must also remain pinned.
- Fresh provider installation precedes Store formatting when necessary: current
  root initialization Wire-decodes arguments before opening the Store. KEEP's
  raw guard rejects absent/old formats before static replay; first allocation
  validates saved bounds and reclaims only old runtime pages. Existing upgrade
  quiescence still excludes active futures and unresolved callbacks.
- Recycled Store pages are initialized before exposure. Fresh `memory.grow`
  pages are zero, but recycled runtime pages are not. Alignment uses absolute
  Wasm offsets and byte-address arithmetic remains checked above 4GiB.

Runtime allocation during a Store callback may mutate disjoint provider fields,
so capabilities must not retain broad Rust references to the entire owner table
or common page. Only actual bounded byte loans may become references. IC rollback
must restore provider and Store changes together on traps. Page growth can also
trap on IC memory or reservation limits; recoverable allocation failure is not
promised for every host limit. Actual page unions and complete workload results
will determine whether the new geometry improves charged access costs.

The revised design keeps the bootstrap at its protected 16MiB address, with a new
platform format identifying the provider. A guard at a newly chosen heap address
alone could mistake old application payload bytes for the new header. Checking
the known protected old anchor rejects the old format before writes. Its full
64KiB page must remain excluded from allocation; surrounding initial capacity
can still be shared freely. The coherent provider/platform source now follows
this ordering: raw format guard, full saved-pool validation, one-time recovery of
old Runtime pages, then decoding and Store reopening. A runtime-ready flag keeps
newly decoded upgrade arguments live through reopening. Store's frozen sparse
capability change (`bfb4c6c7`) preserves bounds in safe windows and Map reborrows,
and clears derived admissions before returning a whole arena run. No source
blocker was found; the integrated Wasm, old-format rejection and lifecycle gates
remain separate pending qualification.

The revised physical-high fixture claims only a 2MiB+128KiB run beginning at
absolute Wasm offset 4GiB. Its markers cover a control-relative 4GiB boundary;
the raw 512-byte prefix saves the exact run without opening a Store catalog.
Release/read rejection, zeroed reuse, trap rollback and changed-binary KEEP are
explicit fixture assertions, not completed-run claims at this source review.

## First public-Wire Heavy16 gate

The archived first public-Wire artifact `396d8865…` passes independent review of
its 679-file source archive, packaged outputs, all sixteen compressed/raw trace
hashes, primary sequence prefixes, range/formula checks and complete work/closure.
It uses Wire 0.5 with the one-pass encoder, before later default-budget, bulk-byte
or Store follow-ups. Complete finished replicated instructions are
422,412,084,249 versus the first ten-change result's 426,824,884,238 (−1.03387%);
included heap-page instructions are 114,645,280,000 versus 117,049,360,000.
The new run has 24,390 successful replicated entries, 1,449 separate queries,
no errors, and 68+2 rounds. Its normal tail contributes 22,657,503 instructions.
All 1,024 block checks and sixteen final tips at 1,724 pass with empty transport
and callback state. Complete cycles are 1,023,099,513,645.

Measured function-total changes are start −2.865B, receive −0.939B, reply callbacks
−0.300B, Reactor turns −0.165B and timer-executor −0.154B instructions. Global
timers increase 0.011B. These totals include IC charges and changed packing/code
layout; they do not isolate the encoder's instruction cost. The run is
`runs/rrt-public-wire-first-complete-server-1fc9/`. Later source changes require
their own qualification.

## Shared-page actual lifecycle audit

The four Wasms built from frozen `b4294990` pass the independent declared-scope
lifecycle audit. All 515 build-source hashes match that commit; all 561 execution
inputs remain unchanged. The 27-file artifact checksum manifest and both
nine-file application manifests match. The gate uses pinned PocketIC 16.0
(`69e324bd…`), separately from the custom-server performance runs.

The final async-v2 Wasm's exported post-upgrade wrapper checks the known 16MiB
anchor and format before calling static reset or Rust. The immutable format-2
image rejects KEEP with `CanisterTrapped/unreachable`; its original module,
capacity, root, decoded pins and retained/stable growth remain intact, and its
old code then accepts fresh writes and allocations. The positive gates repeat
65 allocation and 24 layout-boundary cases across KEEP, preserve escaped buffers
through await/query/trap/pressure, and retain a 256KiB decoded upgrade argument
through Store reopening. The 100→120MiB initialized buffer is fully checked;
post-KEEP zeroed reuse overlaps 100MiB of previously dirty storage.

The 1.5GiB runtime run checks two volatile endpoints, not full initialization.
The >4GiB fixture owns a 2MiB+128KiB raw retained run without a Store catalog.
These establish address, ownership, rollback and KEEP boundaries, not populated
multi-gigabyte application behavior or performance. Both runners exit zero and
their owned servers are reaped. Compact receipt:
`rrt/tmp/perf-round9/shared-pages-lifecycle/run-b4294990/independent-review.json`
(SHA-256 `58140dd8666496c399b150d2b96223d606031714e17929adb7a41a96288a8fd3`).

## Shared pages, transport and queued-ingress Heavy16

Independent audits pass for candidate Wasm `e7ce6534…` at both recorded budgets,
against public-Wire control `396d8865…`. Each completes 18,000 roots, 1,200
children, 594,000 visits, 202,800 attempts, 180,000 endpoint messages, 27,600
blocks and 360,000 frames. All sixteen raw trace hashes, range/formula checks,
primary sequence prefixes, 1,024 block samples and final transport/callback
closure pass. These candidate results include queued ingress, not the later
deferred Store reclamation implementation.

| Threshold | Artifact | Complete instructions | Included heap-page component | Primary + tail rounds |
| --- | --- | ---: | ---: | ---: |
| 500M | Control | 422,412,084,249 | 114,645,280,000 | 68 + 2 |
| 500M | Candidate | 396,788,750,898 | 76,647,120,000 | 62 + 1 |
| 1.5B | Control | 413,599,245,701 | 103,123,520,000 | 69 + 0 |
| 1.5B | Candidate | 380,981,619,659 | 59,219,200,000 | 66 + 1 |

At matched 1.5B, instructions fall 7.8863% and cycles 6.3937%. Heap-page
instructions fall 42.5745%, while the remaining metered component rises
11.287B; that residual includes other API/stable-memory costs and is not pure
CPU. Increasing the candidate budget separately reduces its instruction total
but raises full rounds from 63 to 67, so it is not uniformly better.

The scheduler checks current physical-execution Counter0 before each next
synchronous step. This is an absolute threshold, not a fresh allowance per
driver or a hard IC trap. Steps and finalization can overshoot: observed maxima
are 509,399,957 at 500M and 1,516,726,008 at 1.5B for the candidate. The harness
enables DTS and ordinary replica limits; the reviewed application configuration
has a 2B slice and 40B message limit. A 1.5B target cannot guarantee avoiding DTS.
Pauses preserve execution-wide counters/page sets; callbacks and self-calls start
new entries. Only finished replicated entries are included here.

Candidate queue-inclusive root latency is 21.0/27.0/33.0 seconds at 500M and
12.0/23.4/33.6 at 1.5B. The control did not archive a matched root-only latency
distribution; its root-and-child admission metric is a different cohort.
Receipts are `shared-pages-deferred-ingress/independent-heavy16-review-500m.json`,
`shared-pages-deferred-ingress/independent-heavy16-review-1500m.json` and
`public-wire-heavy16/independent-heavy16-review-1500m.json` under
`rrt/tmp/perf-round9/`.

The populated SDK packet independently reproduces both 96-row/856-update
comparisons, observer differences, per-call denominators, exact business state,
unchanged external reference and source/artifact guards. Against the first ten
changes, heap/retained/stable aggregate instructions fall 14.0173%/8.7433%/1.3799%.
Against `296f`, the changes are −1.3071%/−7.1003%/+0.9240%; the largest remaining
row is heap 100,000-entry checkout-duplicate at +17.8720%. These combined results
do not isolate allocator or Wire costs. Current 100,000-entry RSX cohorts remain
at 16,842,752 bytes of logical Wasm capacity.
