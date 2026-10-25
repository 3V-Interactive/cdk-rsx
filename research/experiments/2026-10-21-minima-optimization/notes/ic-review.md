# Minima instruction and memory review — 21 October 2026

IC source and retained-evidence review. Parent-authorized executor, inline
codec, Store handle-placement and inline-annotation prototypes and leased warm
native tests were confined to the isolated review worktree; all are now rejected
shared experiments. Notes, offline probes and receipts are under this results
directory. No guest/IC builders were used. The sole actual IC probe here was the
parent-authorized bounded noop capture, with owned server/instance shutdown
recorded below. The protected draft was not opened, hashed or staged. The parent
owns all actual Wasm compilation and canonical IC measurements.

## Exact evidence and source identity

Measured PocketIC 16.1.0 SHA256 is
`2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`.
All 31 unique files in its retained embedded source catalog still match the
read-only `/srv/shared/ic` working files. HEAD is
`ee8086a9773725fd1058832a9400297cf0990112`; HEAD is not complete binary-build
provenance. Three additional directly reviewed source files are separately
hashed without claiming catalog inclusion. See `source-pins.json`.

The paper baseline uses installed good-v1 Wasm SHA256
`223a7922409eda959fa1d252d1619d7f4f181d9a82baf7593090b49c78a3f3b0`
and raw debug Wasm SHA256
`45dc87dddcebdabc6181267a5144698d9d3a08d2cb63738f8b6c5953e5fdc242`.
`origins.py` maps all thirteen baseline profile page charges through each exact
trace's original operator table, then through the SDK raw/installed body map.
It verifies the exact installed/raw hashes and source archive contents. It never
treats the instrumented module offset as a raw DWARF PC. The resulting
`baseline-page-origins.json` retains every charge, evidence class and source
limitation, including unmapped charges. Inline frames are compiler context,
not reconstructed dynamic callers.

## Actionable IC semantics

The checked Linux target has 64 KiB growth/charged regions and 4 KiB stable
logical bookkeeping pages. First access and first write each charge 80,000
instructions in the selected configuration. A cold update write therefore
charges 160,000 per touched region. Allocation size is not charged geometry.

The `stable64_read` replacement computes `[floor(offset/4096),
ceil((offset+len)/4096))` and chooses the direct PageMap helper only if **every**
logical source page is untouched. There is no destination-alignment condition.
The helper then writes `Heap::get_mut` through `Buffer::read`, which splits by
logical source page and performs deterministic forward copying. Destination
alignment can change the number of heap regions touched, but cannot restore
source first-read eligibility. API/copy pricing still includes `len + 20`, and
heap destination writes remain charged. Native fallback uses the mapped source
and can charge its 64 KiB source region; further reads in that region share that
transition fee for the physical execution.

Consequences: a narrow header followed by a body on the same logical source
page loses helper eligibility for the body; a source-unaligned 4096-byte read
can consume two logical pages. A first narrow read followed by another narrow
read does not make both reads first reads. A direct one-span scan, whole-page
batch or bounded node reuse must be judged on complete call work. Fewer copied
bytes are evidence about bytes, not automatically lower instructions.

Fresh `DeterministicState` initializes both access/dirty bitmaps false, and
each physical execution constructs new trackers. Earlier committed calls can
change placement/data but cannot carry warmth. DTS suspension resumes the same
execution; restart is a new epoch. No new DTS measurement is claimed here.
Zero initialization is a real write even when final contents are zero. Native
read/write origin evidence must remain separate from logical source ranges.

## What the paper baseline's 720,000 heap instructions mean

Across the twelve scalar-footprint family profiles, these first charges recur:

| Region | Bytes | Charge | Exact first-origin context |
| --- | --- | ---: | --- |
| 15 | `[983040,1048576)` | 160,000 | executor `MethodHandle::for_method` linear stack |
| 17 | `[1114112,1179648)` | 160,000 | panic-hook `Once` read; executor method-table `RefCell` write |
| 33 | `[2162688,2228224)` | 160,000 | executor `METHODS` SlotMap insertion |
| 34 | `[2228224,2293760)` | 160,000 | Store module directory resolution and lab Data `RefCell` borrow |
| 16 | `[1048576,1114112)` | 80,000 | Minima root-identity/static read context |

The exact region-16 operator has no DWARF source line in PHOBIC, Ribbon and ZOR;
their physical functions and unknown line status are retained. Other profiles
resolve its first fault to `Collection::validate` / `storage.same_root`.
These are the first charged origins of shared regions, not exclusive ownership
of every byte in those regions.

This baseline's 720k is already shared SDK/Store footprint. NodeBuffer and
authority-vector accesses do not add separate charged regions in those scalar
profiles. The older core good-v3 artifact did have separate Root/Owner/Slot
regions; that evidence supports testing authority compaction there, but is not
a page-saving proof for this paper artifact.

Aeris has an additional 640k heap footprint: region 32 allocator/provider
control read/write, region 35 zero allocation fill, region 36 decoded u64 Vec
`read_boxes().collect()`, and region 37 `native_fault_pc_unmapped` (unknown).
All four cost 160k. The first three have exact source context; region 37 must
remain unknown. Direct Aeris scanning can remove avoidable allocation/copy
paths, with exact page savings left to the rebuilt trace.

All thirteen ledgers reconcile with zero unexplained instructions. QSketch,
ExaLogLog and Aeris retain the existing explicit partial physical stack scope.
Page-origin mapping does not expand that claim to complete dynamic call stacks.

## Authority candidates reviewed

Candidate A `8bf15119021959ed3ef246e02d444afbf012c89e` passes source proof review:
only Arena allocation constructs private move-only Block; only Block Drop
releases its slot. A live safe `&Block` therefore proves physical ownership and
generation. Exact Root identity, inline owner equality, current Owner liveness
and full generation, and dynamic byte bounds remain checked. The new tests
exercise separately allocated Block survival after Collection retirement,
owner-id reuse, wrong-root/owner and invalid ranges without provider I/O.

Candidate B `3cda4c14a058c00eeb188867909a79bad9cdb87c` passes source proof review:
full u64 generations remain; intrusive free heads/links replace extra retained
Vecs; exhausted entries are retired without being relinked. Slot owner copies
are redundant with the Block ownership proof. Hylix's private Page values are
never released through Block Drop. Allocation/release checks remain.

Candidate C's reviewed working diff places the first 32 Owner records inline
with a retained overflow Vec. `get/get_mut` reject indices >=len before selecting
the prefix or overflow, and generation/free-list semantics remain. It imposes
no fixed owner cap. The 131-owner retirement/reuse/reopen test crosses both the
prefix and vector capacities. Larger Root placement remains a performance
hypothesis requiring the actual artifact; no native-to-IC saving is claimed.

C was frozen as `dae3b46b`. Candidate D `d58ebb16` adds one inline owned Block
and a normal retained rest Vec to Collection. All constructors/mutators preserve
`first == None => rest empty`; get maps zero to first and positive indices to
rest[index-1]. Truncate/clear and Drop preserve the unique physical ownership
proof, and range checks still precede reads/writes. Its focused regression
crosses seven blocks, move, first/rest truncation, regrowth zeroing and boundary
reads. This source proof passes; larger Collection slab placement remains an
actual-artifact performance question.

## Reusable shared executor candidate

`executor-lazy-context.patch` is the existing isolated study's two-file patch,
byte identical SHA256
`78f9721c5ad19474921b8c0fa596f599beafdb7ae26247d37977b3ddb272d4a2`.
It applies cleanly (`git apply --check`) to this task's base `9ede538d` review
worktree. It changes executor `lib.rs` and `machinery.rs` only; no codec,
canonical stack profile, application fixture, panic-hook omission or saved
memory change is included. The current executor bodies match the patch base,
so no mechanical adaptation is necessary.

The lazy entry stores Update/Query context kind without allocating a MethodId.
Protected spawn and external callback handles materialize that identity before
they need it. Initially zero lazy-root handles equal the old root handle count
after its final drop. Callback handles retain their real identity and reference
counts. Cancel on an unmaterialized lazy root has no protected tasks to cancel;
each protected task's constructor necessarily materializes first. End cleanup
still cancels/removes only a materialized context with zero outstanding handles.

Update entries still drain pending migratory wakeups; queries defer them.
The QueryExecutionGuard begins before user code and remains until callback/task
cancellation destructors complete. Shutdown/is_idle include an active lazy
context, so no in-progress call can be mistaken for a drained boundary. Null
migratory task context remains unable to spawn protected work. Borrow-existing
wakeup probes avoid creating tables on no-work entries. Panic-hook setup stays
at every original entry, preserving direct executor API behavior and panic
diagnostics.

Expected reusable result: avoid synchronous MethodContext backing page 33 and
its insertion/refcount/removal work. It cannot by itself eliminate page 17:
CURRENT_METHOD, QUERY_EXECUTION and existing-wakeup RefCells still use TLS even
if the panic-hook Once read were removed. Prior study's extra page reduction
required stack/static co-location in a small artifact. This paper artifact has
approximately 94 KiB rodata, so blindly copying the old +16 KiB stack shift is
not a proof that active stack and executor controls share a charged region.
No panic-hook removal or linker-placement patch is recommended without an
independent semantic/address guarantee and qualification.

The patch's native tests cover no-work nonmaterialization, protected pending
cancellation, saved query callback identity and lazy update polling/query
deferral of dormant migratory tasks. Existing shutdown and query cancellation
tests remain relevant. The old actual IC study additionally checked awaited
calls and drained KEEP, but it is historical evidence for that artifact.
Before shared integration, root should run native executor tests serially
(the panic hook is process-global), current async/callback trap+cleanup/query
fence and SDK KEEP/rollback fixtures, then matched complete Heavy16 for Nyxus
and Hylix. Async entries continue to materialize, so a no-work win does not
establish a Heavy16 gain. Current-source/current-artifact qualification remains
with the parent.

At the parent's explicit request the exact two-file patch was applied to the
isolated review worktree and committed as `eaf439b0`. The focused pinned native
gate passed under the shared exclusive native.lock and warm target: 11 unit
tests and 2 doctests, with test threads=1. Scoped diff checking passed.
`executor-candidate.json` pins the full commit, files, patch, native log and
remaining qualification boundary. No code or configuration outside these two
executor files was staged.

## Trial control archive verification

The revised `trial.mjs` uses each original manifest's hash-validated immutable
source archive for archived source records, then exact on-disk bytes for all
other records, including tools and outputs. An independent offline replay on
good-v1 passed 8,303 manifest records: 8,285 archived and 18 checked from original
paths. Only the present collections-minima README differs from original source;
its archived bytes match the original manifest, so that documentation drift
does not invalidate the unchanged artifact. The baseline manifest/installed
hashes remain pinned. See `trial-control-archive-audit.json`.

This is a narrow source-evidence policy, not an unchecked stale-input override.
Current-source candidates still require their exact manifests/artifacts, and
host-driver/import provenance is a separate qualification input. The setup
includes Rateless reset before decode and per Rateless measured row; initial
failed attempts remain separate evidence.

## Ranges working-diff review

RunMetadata's rank of occupied canonical slots minus run ends strictly before
canonical selects the correct future run end; the preceding selected end gives
start=max(canonical, preceding+1). Aeris's configured displacement bounds its
copied flags to 65 metadata groups; payload views end before workspace reuse.
SlotReader's two decoded scalars cover adjacent/compression lookahead at node
boundaries. Breadcrumb's full (mini,remainder) threshold follows its sorted
prefix eviction/promotion invariant, and direct unary/select binary bounds
operate on the same sorted valid payload. Querying only selected runs does not
claim global unrelated-payload validation; mutation decoders retain it.

Performance scope: one ReadSpan retains one loaded window, not every visited
node. RunMetadata.locate first probes its target group, scans preceding groups,
then selects future ends; multi-node metadata can revisit a source node and
lose first-read eligibility. The current small metadata fixture may remain in
one node. Likewise a Breadcrumb scan can split a shared source node at the
primary/overflow tier boundary for small bucket counts. Preserve these limits
or change the access ordering only when a measured case justifies it.

The ranges candidate was frozen as `c84c076a`; its final native gate reports
221 unit, 20 integration and 14 doctest passes (one existing ignored test).
The ReadSpan comment was corrected to acknowledge nonmonotonic refetch.

## Sketch source and numerical proof review

`307d9a31` prepares the exact first stage of XXH64 on two little-endian u64
lanes. Its seed/length/round/avalanche operations are identical to the prior
16-byte path. This is transient common-subexpression work, not a new hash or
new persisted sample/identity.

For QSketch, `-ln(u) >= 1-u`; an encoded-rank increase above old e requires
`-ln(u) <= weight * 2^(126-e)`. The rejection uses twice that limit, retaining
a full rank of rounding slack. Its scale is an exact normal power of two for
all valid unsaturated e; underflow of a tiny product does not create a possible
increase. The implemented 52-bit midpoint lane stays strictly inside (0,1):
its largest midpoint is exactly 1-2^-53. Even a hypothetical u=1 would follow
the original Q logarithm path rather than trigger rejection.
Old 254 is already saturated. For SetSketch, `-ln(1-u) >= u`; rejection uses
the page minimum and b times the increase boundary. Minima 0/1 yield cutoff
20 and skip nothing. Possible increases retain the old logarithms/floor/clamp.
Current-source native boundary checks remain the implementation owner's evidence;
this argument is not a new IC floating-point measurement.

`5277bb72` trims Q/Exa likelihood scans while preserving occupied-bin addition
order. Recurring multiplication by 0.5 stays among exact normal powers of two,
so each occupied-bin multiplication uses the same threshold bits as powi.
Stopping bisection when midpoint equals an endpoint yields the same rounded
midpoint as all remaining stalled iterations, including either score branch.
Fused Set joint/cardinality scans preserve each individual accumulator's register
order, exact empty-as-zero semantics and saturation rejection. Read-only source
proof review passes for both commits. Complete actual call gain and estimator
equivalence remain the measured qualification boundary.

## Completed first authority trial audit

`authority-trial-audit.json` independently checks baseline-v4 versus authority-v2
for all 33 populated micro rows: 2,112 complete committed primary execution rows
including noops, 1,024 matched measured replies, 32 matched first-operation
replies, identical final logical state and eight complete reconciled bounded
profile ledgers. Semantic comparisons exclude only body-instruction telemetry;
all other result and stable-traffic fields match. Both runs use the same driver
hash. Heap fees are unchanged. The exact observed profile savings are static
Wasm work (48 instructions per owning read; Aeris's five reads save 240).
This first authority artifact is A-only; later representation candidates do not
inherit its source/artifact or qualification. The populated trial setup differs
from the complete prior qualification, as its driver states.

## Heavy16 control reuse

`heavy-control-reuse-audit.json` passes reuse of the exact already qualified
published-main controls. All seven selected allocator files match current main.
The final receipt and its listed files, exact old tool/output records, manifests
and installed Wasms match. Nyxus verifies 12,602 archived source records plus
26 live tool/output records; Hylix verifies 12,534 plus 26. Every compiled SDK,
RRT/RRts source and application manifest/lock matches the qualified source.

Two current archived bookkeeping records differ: SDK `ver1/Cargo.toml` adds the
two Minima workspace members, and its SDK-native tool lock adds those packages,
updates libc 0.2.190 to 0.2.191 and sorts dependency lists. This drift is explicit,
not suppressed. The builder's `source_snapshot` always adds SDK workspace
manifest/lock records independently of the selected application graph. Fresh
locked/offline metadata using the exact qualified application manifest paths
equals each retained application metadata document except target/build output
directories, including all package, resolve-node, feature and root data.
The application graphs already used libc 0.2.191 at qualification time.

Therefore reuse the original exact historical artifact and measurement; do not
claim that a new native tool build is identical. New candidate artifacts still
require actual-byte qualification. The reusable complete replicated totals are
95,877,333,318 instructions for Nyxus and 379,336,556,097 for Hylix. Keep all
original latency/capacity values and prior strict REGRESSION assessment attached.

## Lazy root startup, shutdown and KEEP source proof

The typed pre-upgrade hook runs outside executor context. It first requires
drained physical callback state and `is_idle`, then owner quiescence/shutdown,
SDK timer/executor teardown, registered provider teardown and final drain checks
before publishing the clean marker. Lazy no-work entries clear CURRENT_METHOD;
materialized entries keep real callback handle counts and cannot retire live
method/task work. `shutdown` drops empty backing only after the same drained
checks. A lazy active call correctly fails idle/shutdown tests.

Checked startup still resets the new program's transient static range and replays
its initializers before root restoration. CurrentMethod is transient TLS, so
its changed enum representation does not change a retained memory schema or
preserve old context bytes. Post-upgrade restoration enters and exits a fresh
lazy root normally. QueryExecutionGuard remains active through cancellation
destructors. There is no startup or KEEP bypass. Actual same-Wasm KEEP,
rollback and callback-trap checks on the candidate remain the parent's gate.

## Measurement review criteria

Use unchanged qualified baseline hashes, exact rebuilt candidates, the same
logical replies and payload/API telemetry, and complete physical execution
totals. Keep family scalar/batch/repeated cases and empty/no-payload controls
distinct. Report all page/byte/instruction effects; do not subtract the SDK
floor as CPU. Check the ledger, unknown origins, dropped/truncated fields and
actual generated endpoint lifecycle. Native correctness and software Memory
ledgers do not prove IC first-read paths or memory-charge changes.

One initial origins script run completed/wrote all thirteen profile results,
then its console-only formatter failed on a missing source filename. The
formatter was corrected; the JSON attribution was unaffected. The final run
and its log are retained separately.

## Combined-v2 scalar allocator provenance

`combined-v2-page-origins.json` resolves the exact installed candidate's four
profiles against its own raw Wasm/DWARF and verified recomputed origin map.
The scalar 720k remains five heap regions: 17 panic hook/executor TLS (R/W),
15 query guard stack (R/W), 33 Store namespace/Data RefCell (R/W), 34 Runtime
Heap::acquire_span metadata (R/W), and 16 read-only static/root identity.
Old MethodContext insertion is absent. Store/allocator placement differs from
baseline; the evidence does not prove that inline owners caused that placement.

`combined-v2-scalar-allocator-callers.json` contains the two complete physical
allocator-entry meter paths in the exact PHOBIC profile. The first is
`api::msg_arg_data`'s argument Vec; the second is bounded reply
`GrowingOutput::reserve` during Measurement serialization. Neither path enters
Store FrameRecords, pending Vec or loan bookkeeping. The page fault itself has
no physical stack, so allocator-page ownership remains a source/profile
attribution with that explicit boundary.

## Inline endpoint codec candidate

Parent-authorized shared SDK candidate `40f40c5665f0a4b25e1bd89207244c9c51585aa8`
is atop lazy executor `eaf439b0da504932f3ac7558a378ce40fe9ce372`. Only the new
commit should be cherry-picked onto the parent's combined tree. Exact diff and
source/test hashes are retained in `inline-codec-candidate.patch` and
`inline-codec-candidate.json`; the own worktree is clean.

Typed request bytes up to 256 remain local and decode with DeserializeOwned.
Larger typed requests reserve fallibly and use the existing system API's full
uninitialized-copy contract before set_len, avoiding a new large zero-fill.
The only new unsafe operation is the same set_len proof already used by
api::copied_bytes: the complete destination is initialized or the IC traps.
Raw owned request APIs remain their existing independent path.

Reply encoding serializes exactly once, begins in a 256-byte local buffer and
spills using fallible, byte-capped allocation requests. Copying the accumulated
prefix occurs exactly once at the first spill. The complete value is dropped
before consume, matching the prior owned-encode/send order. Limits and budget
accounting match the ordinary encoder even when no heap output is needed.
Failure never invokes consume; no partial reply reaches IC append. Both
WIRE_DECODE and WIRE_ENCODE profile scopes are preserved. Empty/unit payloads
use the normal bounded codec, without syntactic bypasses.

The synchronous callback cannot return a future borrowing its bytes; the new
compile-fail doctest verifies that boundary. The generated async wrapper decodes
owned arguments fully before its user await, then performs reply encoding after
the awaited result. No buffer, loan or guard survives suspension. No static,
provider registration, retained representation or cleanup protocol was added.
The existing IC append copies bytes synchronously before returning; the local
output remains live through append/reply. A trap uses the existing IC rollback
and does not need a local undo mechanism.

Focused locked/offline native checks under native.lock and the shared warm target
pass 41 unit/integration tests plus 11 doctests, including byte-boundary/spill
differentials against the independent upstream encoder, one serialization visit,
value-drop timing, unchanged rejection budgets, no partial consumption on a
serializer failure, and borrowed-future rejection. The adjusted raw-export
assertion passes a separate focused recheck; rustfmt and diff checks pass.
No Wasm build or PocketIC call was launched here. Small buffers may still
affect actual stack placement, so a 160k allocator-region saving is a hypothesis
until the exact installed candidate is measured.

The source-qualified WIRE_POLICY necessarily changes with this codec source,
although the differential bytes remain unchanged. Same-Wasm candidate KEEP and
lifecycle qualification is required; no baseline-to-candidate persistent-memory
compatibility or migration is claimed.

## Successful lazy-executor Heavy16 controls

`heavy-lazy-artifact-audit.json` independently checks both exact artifacts and
frozen launch inputs: Nyxus768/Hylix700 archived and live source records, all14
outputs each, 841/773 launch guards and four host dependencies each. Application
metadata documents equal the qualified controls after normalizing checkout and
build-directory paths, including180/175 packages, resolution/features and root.
Application locks are byte identical. The only differing common source files
are the two executor files and SDK workspace manifest/lock bookkeeping; the83
new SDK workspace records are outside both application graphs. The exact new
Wasms are3e61cb946cbefca31f1fff412b258c0434673deecd5361cf2f0a567118e87a4e
(Nyxus) and063a85a0faa8099347b33555d0bf5320a9bf55595d6877492b961c90801e79f9
(Hylix). Debug artifacts are disabled; no physical source attribution is
borrowed from another Wasm.

Both successful v2 launches exit0 with unchanged source guards. The frozen full
auditor checks all exact work/drain/retry/graph invariants, raw shard and module
hashes, no dropped/detail-incomplete rows, monotonically unique entries, page
range/cost arithmetic, complete primary/tail totals and capacity. Its source
was reviewed, and saved successful reports/result hashes were checked against
the unchanged qualified-control reports. This review does not claim a second
independent full raw-shard traversal. Both runs preserve19,200 workflows,594,000
steps,202,800 attempts,180,000 endpoint messages,27,600 dispatches,360,000 wire
items,1,024 verified blocks and zero recorded traps/rejections.

Lazy-only Nyxus complete instructions are95,966,847,966, +89,514,648 (+0.09336%)
versus the qualified95,877,333,318; page fees fall11,200,000. Latency and capacity
match. Hylix complete instructions are382,083,278,828, +2,746,722,731 (+0.72409%)
versus379,336,556,097; page fees rise218,960,000. Hylix latency p50/p95 changes
20,400/28,200 to21,000/29,400 ms, max remains31,200; rounds64 to68. Wasm capacity
remains269,484,032 bytes; stable capacity falls282,853,376 to277,348,352. These
are explicit regressions for the lazy-only artifact and are not final codec or
placement qualification. See heavy-lazy-comparison-review.json. Initial
ECONNRESET launches and their empty outputs remain separate failed attempts.

## Exact inline no-op probe and final two follow-ups

The sole parent-authorized actual IC capture used the existing owned-session
and traceCall helpers, exact main-inline-v1 artifact and pinned server SHA.
A fresh installed actor, one unmeasured warm noop and one bounded noop capture
reproduce401,660 total instructions and400,000 heap fees, identical to the
populated trial. This empty body requires no population, and none was done.
All8,310 artifact records were archive/live-hash checked first. The server
exited0, its sole instance was torn down and its temporary directory removed.
The first setup attempt used a no-longer-present suffixed binary path and
failed before starting a server; that failure and directory are retained.

The exact additional region16 read is argument_with_limits::<()> at
wasm.rs19, `if len > limits.bytes`: original function117/body39/operator11,
raw DWARF PC12372. Regions15 and17 remain read/write160k each. Its ledger is
404 static +256 dynamic +1000 API +400000 heap, fully reconciled. This is a
request-limit data access, not an attributed additional zero-fill page. The
main-inline PHOBIC profile also has no executed alloc/realloc allocator basic
blocks; its region34 is now first touched by the empty Hylix backend RefCell
borrow. Old allocator first origins were not exclusive byte/page ownership.

Parent-authorized allocator placement control481735d39b9186dca9b94f319c40d140202912a3
changes only Wasm Hylix handle Rc backing to explicit Nyxus allocation through
a native-testable constructor. Shared RefCell<Option<Box<dyn Storage>>>, late
attachment visibility through preliminary aliases, borrow exclusion, present
using/using_read/finish/discard and native Core Drop remain unchanged. No API,
configuration flag, retained schema, unsafe code or cleanup registry was added.
Nyxus selects placement only: the provider handle remains transient and all
Store aliases must drop in registered old-code roots before KEEP. An empty
Nyxus-placed Rc is no longer counted by SDK Global live_blocks; the existing
explicit root inventory is still required and is not a census of retained
aliases. Source proof is conditional on that normal ownership contract, exactly
as the actor-owned Nyxus scratch experiment. Actual KEEP is the parent's gate.
Native37 unit/integration +12compile-fail doctests pass. The initial test double
omitted mandatory frame hooks; failure and corrected pass logs are preserved.

Separate annotation d47b0ed6ec77aaeb04417a779d9860a6d5cd290a adds only
inline(always) to argument_with_limits so endpoint constant limits can fold.
It does not bypass empty/unit decoding or any allowance. No reply annotation
is justified by the profile, so none was added. Native7 unit+10doctests and
scoped formatting/diff checks pass; cfg(wasm) folding still needs exact Wasm
measurement. Both candidate receipts/patches are separate, source tree is clean
and frozen, and no Wasm build was run here.

## Inline-only Heavy and final placement controls

`heavy-main-inline-review.json` checks the exact successful inline-only main
Heavy artifacts using immutable source archives and current nonarchived tools
and outputs. Saved full-auditor reports/result hashes and successful unchanged
source receipts match. Application metadata/locks still equal the qualified
controls. These artifacts predate the final Rc placement and inline annotation.
Nyxus Wasm275477dcd953e9755cd480be4aade60549ffb1bc75fb614f83c3322117625e45
uses96,464,272,566 complete instructions and52,152,960,000 page instructions.
Hylix Wasm2c0de6e43909516675a3076a0947cb09aa1a41a808ac60169310594f8d60d874
uses382,387,956,191 and55,641,360,000 respectively. Both regress in complete
instructions against the qualified controls; final placement artifacts cannot
inherit their qualification or omit these failed performance directions.

Both final placement-control artifacts have independent exact origin-map
recomputation and all four page-origin ledgers reconciled with complete capture.
Scalar PHOBIC Global730,647/720k becomes Nyxus570,647/560k: region34 disappears.
Its remaining first-origin regions are17 panic/TLS R/W,15 stack R/W,33 Store
Hylix wrapper borrow R/W and16 static/root read. In the Global control, region34
first faults in fixed u64::encode copying into workspace; the Store metadata
has already moved to33. This supports the complete scalar page saving while
avoiding any claim of universal ownership by a first origin.

All96 paired graph cut calls (32 each scalar/8/32) retain region34 and add
region32 read/write in Nyxus placement: Global accessed[15,16,17,33,34],
dirty[15,17,33,34]; Nyxus adds32 to both. Region32 is
[2,097,152,2,162,688), the platform's page-provider control metadata. The
fixture still creates a transient vertices Vec for each graph sample; the
allocator releases empty pages immediately. Removing the pinned Global scratch
therefore fits a new provider claim/release mechanism, but no bounded graph
profile exists in the saved trials, so this dynamic-caller explanation remains
a source inference. The exact region and cost difference is established by
raw committed execution rows, not borrowed attribution from another method.
See control-placement-region-comparison.json and both placement page-origin
reports. Full trial semantics/accounting are the independent authority audit.

## Rejected shared cohort and final Minima-only source selection

The final shared SDK/Store/allocator-placement cohort is rejected, not selected.
Both exact successful Heavy artifacts passed the saved full raw auditor and
source/launch/output review in `heavy-rejected-shared-final-review.json`. That
review checks all immutable artifacts and saved auditor report hashes; it does
not duplicate full raw trace traversal. Nyxus uses96,476,810,479 instructions
(+599,477,161, +0.625254% versus qualified95,877,333,318). Hylix uses381,883,215,545
(+2,546,659,448, +0.671346% versus379,336,556,097), with latency21600/29400/33600ms
versus20400/28200/31200ms. No shared merge recommendation survives those gates.
The exact delta/capacity/round receipts are in
`heavy-rejected-shared-final-comparison.json`; the old source-pin file now
explicitly says REJECTED_SHARED_SELECTION.

The experimental full paper run completed32 primary rows and13 profiles, but
failed normal-to-IO KEEP with `root catalog rejected`; it is not qualified.
`final-papers-catalog-mismatch.json` establishes rejected gate setup: primary
debug2/stripnone/remap flags produce compiled class
8e85e16fec4724d1e0dd9e3bb48e3409af79b7f2c2ba530bd55a8bf8c41a6b69,
whereas IO/reject nondebug flags produce
852fdf0c01aa111053cdabc1e66ac9d8540e62f69c4ed789dda6b4b067a3ef05.
Each class was matched to exact Cargo fingerprint/env flags and located once
in each installed and raw artifact. memory-abi/build.rs hashes exact encoded
flags and catalog_digest includes this compiler class. All430 common project
sources and normal/IO semantic policies match in the independent authority
audit. This gate therefore requires matching build flags/remappings/root and
compiler across normal/IO/reject, not any admission-check waiver.

Selected worktree HEAD954070d93409ab1224af967e4e6541d3669ff44c is a clean20-file
Minima/paper-only change from9ede538d. `selected-minima-only-source-review.json`
pins every changed file and confirms SDK/Store, executor, Wire, all other SDK
crates/tools/manifests/locks, RRT/RRts, public Wire and paper memory-version
source are byte-identical tracked content to baseline. Minima storage is exact
reviewed A+B3cda4c14; range/hash/math source is exact reviewed c84c076a/5277bb72.
Global cached scratch owns two initialized4096-byte slots in transient Lab,
uses one synchronous RefCell guard and disjoint joint slots, and follows normal
App service teardown/restore; original Global Shared/Provider remain. The graph
fixture now constructs[u32;64] inside the measured endpoint and passes the same
1..63 vertex prefix as before. This removes incidental fixture Vec work and
must remain disclosed separately from graph-algorithm improvements. No new
retained compatibility claim or measurement is implied by this source review.
Final restored-main artifacts, exact RRT/RRts byte equality, KEEP/rollback and
full paper IO/profile gates are still required.
