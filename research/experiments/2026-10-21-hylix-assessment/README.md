# Hylix optimization results

21 October 2026. This optimization batch is closed. The selected bottom-up
single-search insertion from `5a9cee40` is integrated at actual MAIN `691ea2f9`.
Hylix **4698ffea** uses **382,011,879,541 instructions
/66 rounds**, **2.40% fewer** than previous removal
MAIN's 391,405,250,500 /66. Admission is 21.0/29.4/33.0s and receipt
22.2/30.0/34.8s; changes versus removal are +0.6/+0.6/+1.2s and
0/+0.6/+1.8s. Grown stable memory is 285,736,960 B.
Hylix matches the selected `5a9cee40` comparison vectors/configuration, with
**670 higher complete cycles**; exact cycle equality is not claimed.
Nyxus **43e09f4f** retains **105,264,785,076
/49**, all protected audit/workload vectors and replicated rows
within the stated scope. Both exact artifacts pass life5. Fresh SDK/RRts suites
pass **345 native/doc checks**, with 958 source guards unchanged.
See [final qualification](../2026-10-21-hylix-bottomup/README.md).
Further experiments and population runs are cancelled.

Previous removal MAIN `3e3215de`, Hylix `98597273`, remains historical at
391,405,250,500 /66, admission 20.4/28.8/31.8s, receipt 22.2/29.4/33.0s and
279,511,040 stable bytes. Its cycle total differed by −11 from the isolated
removal candidate. Previous Nyxus `9e826bdc` already retained 105,264,785,076 /49.
Both passed life5 and 340 native/doc checks under their own source receipts;
those counts do not substitute for final actual-MAIN qualification.

Previous MAIN encoded insertion at `69297887…` remains frozen component evidence:
Hylix `0069950f…9535` used 461,760,732,091 instructions /78 rounds, with its
selected experiment's latency and memory vectors. All 25,247 replicated rows
matched except sequence IDs; complete cycle charges differed by +807. Nyxus
`8292eb70…b477` was already protected at 105,264,785,076 /49. Both passed life5,
with 333 fresh native/doc checks. Query equality was never claimed. Its separate
independent audit verified 89,139 raw rows, 36 outputs and 1,278 source/archive
rows. These are previous-artifact counts, not a new qualification receipt.

The [renamed control packet](../2026-10-21-engine-naming/receipt.json) records Hylix
`96fb4fa8…` at 513,930,901,471 instructions / 85 rounds and Nyxus `2a939027…`
at 105,264,785,076 / 49. Independent review verifies all 17 linked hashes,
1,276 source/archive rows, 36 build outputs, both five-gate lifecycle receipts
and 89,566 complete raw trace rows. The full configuration matches the previous
controls on pinned `1fc9e6f5…`; Nyxus's 25,091 replicated rows match after
excluding sequence numbers. Hylix's small instruction decrease has mixed latency:
admission p50/max rise from 31.8/43.8 to 32.4/45.0 seconds, with p95 unchanged
at 41.4; receipt p95/max rise from 42.0/45.0 to 42.6/46.2, with p50 unchanged
at 33.6. Naming is not a general performance win.

The controls' included heap fees are 67,241,760,000 and 61,367,040,000. Of the
408,666,116,395 instruction gap, subtracting the heap-fee difference leaves
402,791,396,395 containing guest
instructions, bulk operations, API work and unexported stable fees. This is not
a pure-computation estimate or a savings forecast. Exact artifacts and scope
remain in the control packet; the
[earlier packet](../2026-10-21-db-layout/selected-main.json) is historical.

The post-rename control’s [bounded source report](../../../rrt/tmp/hylix-round1-20261021/control-profile/source-profile.json)
uses a diagnostic build of naming commit `a093354c…`: installed `fbcb5643…`, raw
`f1ba85bc…`, distinct from the complete-run artifact. Its
[build manifest](../../../rrt/tmp/hylix-round1-20261021/control-debug-build/manifest.json)
verifies all 21 outputs and 12,521 archived source rows. Diagnostic server
`2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`, generation
`a518b258-1c43-4226-bafc-f4c37e5233f2`, captured one canister after five normal
600-root arrival rounds. The initial [trace](../../../rrt/tmp/hylix-round1-20261021/control-profile/trace.json.gz)
is 8,550,470 raw bytes / 413,437 gzip bytes, SHA-256 `0e47cbf8…` compressed and
`288371ab…` raw. It retains eight executions and two instruction profiles.

One populated SDK timer executor reconciles **491,978,690** instructions:
362,983,020 prepaid Wasm; 100,973,441 guest bulk lengths; 5,965,207 API;
6,297,022 stable API; 6,800,000 heap page fees; 8,960,000 stable page fees.
Every block equation, dynamic category, API total and page record agrees;
adjustment and unexplained instructions are zero. In this execution, prepaid
Wasm is 73.78%, bulk lengths 20.52% and combined page fees 3.20%. These are
selected-execution shares, not complete Heavy16 shares. Unlike the older complete
control traces, this diagnostic server exports stable fees separately.

The [flat function report](../../../rrt/tmp/hylix-round1-20261021/control-profile/flat-functions.json)
allocates 25.72M exclusive instructions to WorkingSet `load`, 25.68M to the
Completion Map `decode_node`, 22.73M to Arena `read_with`, and 18.24M to WorkingSet
`write`. Static/bulk allocations reconcile completely. Symbolization checked
563 of 600 selected source points against exact archived sources, including
1,702 inline-frame line/hash checks. Prepaid block boundary locations do not
assign every opcode to one source line; compiler inline frames do not establish
dynamic caller stacks. Stacks and the origin dictionary are capped; API/page
charges remain separate. The
[follow-up trace](../../../rrt/tmp/hylix-round1-20261021/control-profile-turn/trace.json.gz)
preserves the same first eight rows and adds two approximately 15M callbacks,
but `trace_truncated=true` and the tenth execution has truncated detail. It
cannot establish whole-round coverage even though its dropped counters are zero.
The [older source capture](../2026-10-21-explain/capture.md), artifact
`fac30ed5…`, predates the selected node-prefix and allocator changes and is
historical evidence only.

1. **Encoded mutation is implemented and qualified.**
   Map/Set insertion and removal move initialized live planes without
   materializing unchanged owners; Queue/Vec use checked byte transfers. Current
   MAIN selects the bottom-up search/split policy, with exact final qualification
   above. Previous removal `3e3215de` used 391.405B /66. Retirement and typed conversion
   still decode owners intentionally. Remaining node workspaces and their copies
   are candidates, not evidence that ordinary mutation still decodes whole nodes.

2. **Measure immutable-carrier repetition before adding a cache.**
   The isolated `6baa5c62` diagnostic instruments actual cold initializers by
   full frame, Block generation, extent and carrier family, with bounded identity
   tracking and explicit overflow. Same-alias hits, direct buffers and final
   retirement remain separate. No decoded cache or ownership change exists.
   Ordinary builds omit the observer. Its canonical diagnostic built, but the
   capture failed a host assertion before any planned trace ticks. The partial
   receipt and query-only inspection contain no two-tick capture. Fresh counter
   snapshots from all 16 canisters are archived; the planned repetition comparison
   and cache savings remain unqualified. Further capture is cancelled.
   A frame cache would still need real borrow authority, stable backing,
   invalidation before retirement/reuse, and no observable sharing of arbitrary
   interior-mutable payloads. SharedCell requires mutable coherence and is not
   covered by immutable identity reuse.

3. **Remove measured cache-path work while retaining safe loans.**
   Dense fixed controls reduce populated-map page fees but the first `8313ac1e`
   screen adds computation and regresses complete Heavy16 by 1.32%. Follow-up
   `82cb9ca3` removes copied-read pinning under a callback-free State borrow and
   duplicated zero-pin checks confirmed in linked Wasm. Resident callbacks retain
   slot pins; scoped/crossing/empty callbacks retain View. Native/source review
   passes, but its complete IC screen still regresses by 0.524% at 69 rounds
   with worse latency, so it remains unselected. The independent smaller-leaf prefix API
   experiment reduces the 3M business-map screen by 6.55% and stable capacity by
   46.87%, but Heavy16 is +0.033% with two more rounds. Both completed leaf/insertion
   combinations cost more instructions than original bottom-up and remain unselected.

See the [round-three assessment](../2026-10-21-hylix-round3/README.md)
for exact metrics, identities and distinct scopes. These experiments are not
current MAIN. Their standalone savings cannot be added.

The completed **SIMD copy/fill screens** were motivated by IC metering, after
removing redundant materialization. At IC source commit
`ee8086a9773725fd1058832a9400297cf0990112`, guest `memory.copy` and `memory.fill`
have a [static debit of 100](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L414)
plus [their runtime length](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L1260),
whose [counter call consumes the i64 amount](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L1361).
Wasm64 [v128 loads and stores cost 2 each](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/instrumentation.rs#L464).
Address arithmetic, locals, control flow and page charges remain additional.
Unrolled vector operations may lower metered cost for necessary Hylix workspace
copies/zeroing; this is an inference, not a host-speed or Heavy16 result. Inspect
the emitted Wasm: Rust/LLVM may turn a source loop back into a bulk instruction.

Preserve [Wasm copy/fill semantics](https://webassembly.github.io/spec/core/exec/instructions.html#exec-memory-copy):
overlapping copies need the correct forward/backward ordering, and zero fills
must initialize every requested byte. Full bounds checks precede mutations;
vector tails must not overread or overwrite adjacent bytes, including at page
ends. Changing opcodes does not remove source access or destination access/dirty
fees. The [IC tracker charges accessed and dirtied regions](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/memory_tracker/src/deterministic.rs#L333);
with the [5,000-per-OS-page default](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/config/src/subnet_config.rs#L142),
the [4 KiB Linux OS-page geometry](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/sys/src/lib.rs#L35)
charges 80,000 per 64 KiB region for first access and
another 80,000 for first dirtying in an execution. Keep touched ranges exact.

Guest bulk pricing is separate from nonempty `stable64_read/write` requests: their native
[fixed overhead is 20](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api_complexity.rs#L100),
and the replacement debits requested length for
[reads](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L590)
and [writes](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L1067).
Do not add another guest `100+n` charge for its injected copy. An untouched
stable-read range can use the [first-access branch](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L632),
whose [host helper still writes the heap destination](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder/system_api/stable_memory.rs#L30).
Every intersected logical 4 KiB stable granule must be untouched; prior read/write
overlap in one granule selects native copying for the whole request. This is
separate from 64 KiB mapping/charging: touching another granule in the same
charged region does not itself mark this granule logically accessed. The helper
still incurs destination heap access/dirtying. Hylix SIMD code cannot vectorize
that injected transport path. The neighboring
checkout has local profiling changes; the frozen links establish source rules,
not recovered build provenance for either measured PocketIC binary.

The first standalone screens use the same complete Heavy16 configuration,
pinned `1fc9e6f5…` server and exact work as the renamed control. Independent
review verifies all 135,202 candidate raw rows, 54 build outputs, 1,814 archived
source rows and unchanged-source run guards. All retain 19,200 completed
workflows, 594,000 steps, 202,800 task attempts, 27,600 dispatches, 360,000 wire
items, exact retry bytes and final quiescence, with zero traps/rejections.

| Screen / Wasm SHA prefix | Complete instructions | Change | Complete rounds | Admission p50/p95/max, seconds | Grown stable bytes |
| --- | ---: | ---: | ---: | --- | ---: |
| Control `96fb4fa8` | 513,930,901,471 | — | 85 | 32.4 / 41.4 / 45.0 | 288,882,688 |
| [Cache path](../../../rrt/tmp/hylix-round1-20261021/cache-path-heavy16/heavy16-audit.json) `9e19b7f4` | 503,908,894,676 | −1.95% | 87 | 35.4 / 43.2 / 46.8 | 290,258,944 |
| [SIMD workspace](../../../rrt/tmp/hylix-round1-20261021/simd-workspace-heavy16/heavy16-audit.json) `556f750a` | 507,805,136,413 | −1.19% | 89 | 36.0 / 45.0 / 48.0 | 292,683,776 |
| [Encoded moves](../../../rrt/tmp/hylix-round1-20261021/encoded-moves-heavy16/heavy16-audit.json) `fcc51893` | 461,760,732,091 | −10.15% | 78 | 27.0 / 37.2 / 40.8 | 292,880,384 |

All four grow 269,484,032 heap bytes. Cache/SIMD/encoded-move receipt p50/p95/max
are 36.6/43.8/48.6, 37.2/46.2/49.2 and 28.2/37.8/42.0 seconds, respectively,
versus control 33.6/42.6/46.2. Their physical call counts are 2,513/2,523/2,415,
versus 2,570; batching may vary while exact logical work stays fixed. Included
heap fees are 66,680,400,000 / 66,425,760,000 / 65,346,080,000. These complete
traces do not export separate stable fees, so subtracting heap fees does not
isolate pure computation. Maximum whole entries remain bounded:
510,930,909 / 511,026,307 / 511,185,399 instructions, all `reactor_turn`.

Source review passes for frozen cache `b023f2fa`, SIMD `0cf7d1a3` and encoded
moves `b5b4cf05`. The cache preserves Rc-pinned slices across slot-vector growth,
FIFO rotation and failed refill holes; its read-only write trapping behavior was
restored before freezing. Encoded moves validate complete live-generation ranges
before mutation, preserve memmove order and zero each newly encoded key/value
span. Structural transfers preserve unchanged bytes without owner retain/retire;
any potentially partial write failure traps. Meaningful native tests cover these
invariants, including padded codecs and zero unchanged-value materializations
through multi-level insertion/splits.

The exact SIMD helper passes 66,700 actual Wasm64 bounds/content calls. In the
[linked application disassembly](../../../rrt/tmp/hylix-round1-20261021/simd-linked-opcodes/summary.json),
all seven workspace bodies retain vector operations and zero bulk operations.
The safe-copy wrapper additionally reserves 16 stack bytes and stores both
lengths for assertion formatting on every call, including zero-length calls;
the tiny extraction optimized those writes away. They add instructions and can
change touched stack pages. Vector opcode counts alone therefore overstate
savings. The standalone SIMD screen lowers instructions but worsens every latency
quantile and grown stable memory; the cache screen has the same tradeoff.

Encoded moves is the strongest standalone screen: 52,170,169,380 fewer
instructions, seven fewer complete rounds and improved latency throughout, at
3,997,696 additional grown stable bytes. Its [exact-artifact lifecycle result](../../../rrt/tmp/hylix-round1-20261021/encoded-moves-lifecycle/result.json)
passes all five gates, including drained KEEP/history/replay preservation, fresh
work after KEEP, pending-work rejection without state loss and continuation of
the original wait. The unchanged-source receipt binds the same `fcc51893…`
artifact and lifecycle script; independent review verifies the final state.
The current bottom-up MAIN selection is qualified above; this encoded-move
screen remains component evidence. The two smaller screens are not general
performance improvements. Keep the diagnostic control and complete control as
distinct artifacts. Subsequent combined candidates need their own exact-source,
Nyxus-protection and lifecycle qualification; standalone savings cannot be added.

A separate [encoded-plus-inline-SIMD screen](../../../rrt/tmp/hylix-round1-20261021/simd-encoded-inline-heavy16/heavy16-audit.json),
commit `9bff217f…`, artifact `7dc1347b…`, verifies 44,853 additional raw rows,
18 outputs and 606 archived inputs. It reaches 454,315,619,156 instructions
(1.612% below encoded moves) but 80 complete rounds, admission 30.6/38.4/41.4
and receipt 31.8/39.0/43.2 seconds, with 299,696,128 stable bytes. Heap size is
unchanged. This remains an unselected tradeoff because every latency quantile and
grown stable memory regress. Linked inlining removes the outer copy symbol and
the copied-read assertion, while a write closure retains the 16-byte assertion
frame. Six workspace helper bodies remain bulk-free; the code section grows
2,742 bytes. Neither complete folding nor additive savings is claimed.

The matched [control](../../../rrt/tmp/hylix-round1-20261021/control-probe/results.json)
and [encoded-move map probe](../../../rrt/tmp/hylix-round1-20261021/encoded-moves-map-probe/results.json)
use 100,000 entries in each of three maps, 438 verified committed sample entries
in total, and identical call arguments/operations. Whole-entry totals decrease
from 502,306,937 to 501,980,008 (0.0651%); grown heap/stable memory is unchanged.
Single insertion improves 1.17% with equal mean heap fees, but distant individual
lookups regress 1.325% and individual transfers 0.624%. The first-lookup gain is
exactly one 80k heap fee minus one extra instruction; three batch32 lookup gains
are 20k lower mean heap fees with three extra instructions. The mixed-map batch
has equal page fees and three extra instructions. This does not establish a
broad computation or read-path gain. No noop subtraction is used. The matched
[one-million-entry-per-map control](../../../rrt/tmp/hylix-round1-20261021/control-map-million-probe/results.json)
and [encoded result](../../../rrt/tmp/hylix-round1-20261021/encoded-map-million-probe/results.json)
use those same build artifacts and verify another 438 entries. Whole-entry totals
rise from 531,130,739 to 535,337,089 (+0.792%), with 4,880,000 extra heap fees.
All returned work, 16,842,752 heap bytes and 409,665,536 stable bytes match.
Insertion saves 1.165% with equal mean fees; read results remain mixed.

The million-entry same-key and neighbor batches isolate a placement effect:
each of their 32 paired calls adds exactly **page 50**, both accessed and dirtied,
with every other page set identical. This region is `[0x320000, 0x330000)`;
one first access plus one first dirtying costs 160,000 instructions, explaining
all but three instructions of the per-call regression. The first lookup has
the same page difference. Mixed-map batches already touch page 50 in both
artifacts and differ by only three instructions. Across all 219 paired entries,
page 50 is the only page whose accessed/dirty membership differs. Both
[probe memory manifests](../../../rrt/tmp/hylix-round1-20261021/encoded-moves-probe-build/page_probe.memory.json)
put the stack below 1 MiB, statics below 2 MiB, provider controls in page 32 and
bootstrap in page 256. Page 50 is a dynamic shared-allocation region, not those
fixed regions. The canonical map traces alone retained no fault origins or heap contents. A
[bounded follow-up](../../../rrt/tmp/hylix-round1-20261021/page50-profile/attribution.json)
now resolves the first touch without rebuilding either artifact. After the same
million-per-map population, lengths-query cache discard, noops and first lookup,
one selected same-key update per artifact exactly matches the canonical result,
instructions and all page sets. Only six prelude/target entries and two profiles
are retained; neither profile nor its full module dictionary is truncated. Both
owned instances were deleted; existing server/viewer traces remain.

For encoded `9e8ff090…`, native fault origins **19111 / 19115** map through the
instrumented-origin dictionary to original function **108**, WorkingSet `load`,
body offsets **281 / 289**. The actual installed Wasm at **0xbe7b / 0xbe83** is an
`i64.load` / `i64.store` around `+1`, following the Rc pointer loaded from the
HashMap bucket. This is the inlined strong-counter increment for
`segments.get(&offset).cloned()` at
[WorkingSet cache lookup](../../../ver1/crates/cdk-rsx-engine-hylix/src/working_set.rs#L310).
The pinned Rust `RcInner` layout puts `strong: Cell<usize>` first; source hash,
compiler-source locations, exact disassembly and both native-fault mappings are
preserved in the attribution receipt. Thus the extra fee is triggered by
**Rc<Segment> control metadata**, rather than cached payload copying. The ledger
also confirms equal 146 bulk, 2,604 API and 8,232 stable-API instructions, with
only +3 prepaid static and +160,000 heap fees. This describes a cheap cached read
sequence after population, not total table storage or Heavy16 cost shares.
The exact Rc allocation address within page 50 and its allocation history are
not retained. General metadata placement/pin bookkeeping is a supported follow-up;
this observation does not justify a benchmark-specific address fix.

A distinct [selected-MAIN diagnostic](../../../rrt/tmp/hylix-round1-20261021/selected-main-profile/independent-ic-review.json)
uses debug artifact `593d03a9…7a76` from `69297887…`, on the same diagnostic
server. Its selected executor reconciles 417,135,717 instructions: 296,588,937
prepaid static, 92,524,551 bulk, 5,965,207 API, 6,297,022 stable API, 6,800,000
heap fees and 8,960,000 stable fees, with zero unknown/adjustment. Independent
review verifies 21 outputs, 12,522 source/archive rows and 1,825 source-frame
hash/line checks; 569/600 selected points resolve. Eight entries/two profiles are
retained with no dropped entries, but stacks and the origin dictionary are capped.
Exclusive targets in that encoded-insertion diagnostic include WorkingSet `load` 25.807M, Arena `read_with`
22.730M, WorkingSet `write` 18.085M / `read` 14.244M, allocation 13.056M,
Wake Map `read_encoded` 12.957M and release 12.795M. Different execution progress
prevents comparing its diagnostic total with the earlier 491.98M control as a
measured saving; full-workload receipts determine savings.

The next [encoded-removal screen](../../../rrt/tmp/hylix-round2-20261021/encoded-removal/independent-ic-review.json),
commit `6f459a30…`, artifact `5378df03…bdec`, passes independent source review,
340 native checks and the exact-artifact five lifecycle gates. All 43,639 raw
rows, 18 outputs and 606 archived inputs verify with matched configuration,
exact work and unchanged-source guards. Measured complete instructions are
391,405,250,500 (15.236% below the qualified 461.76B control), heap fees
62,318,560,000 and complete rounds 66. Admission is 20.4/28.8/31.8 seconds;
receipt is 22.2/29.4/33.0. Grown heap remains 269,484,032 bytes; stable memory
falls to 279,511,040, down 13,369,344. Calls are 2,069; maximum whole entry is
512,635,955 `reactor_turn` instructions. Packed shrink/grow/rotation/merge paths
preserve the same node geometry and transfer owners without retain/retire;
only compared keys and final returned owners decode. Source errors after
mutation still reach the public trap boundary. The source was integrated at
`3e3215de…`; its previous actual-MAIN/Nyxus qualification remains historical.
The distinct ordinary map screens below qualify only their tested calls. No standalone savings are added.

Three further frozen sources pass independent safety/native review. Their IC
screens use separate controls. [Combined Map](../../../rrt/tmp/hylix-round2-20261021/combined-map/independent-source-review.json)
`5a9cee40…` combines removal with a single read-only insertion search: 605 source
hashes verify, SDK 206 (including 30 doctests) and RRts 139 (including five) pass.
Nested ancestor/comparator loans finish before writes or retirement; raw
promotions preserve ownership and incoming codec spans remain zero initialized.
The temporary extra key exists only in a workspace and is split before
publication. Persisted geometry/capacity stay fixed, but bottom-up splitting
changes occupancy and tree shape. Ancestor pins can increase transient residency.
Its [full screen and exact-artifact lifecycle](../../../rrt/tmp/hylix-round2-20261021/combined-map/independent-heavy-review.json)
verify 43,428 raw rows, 18 outputs, 606 archived sources and all five lifecycle
checks, including 680 unchanged outer hashes. Artifact `a44ffb6d…1e18d` reaches
382,011,879,541 instructions, 2.400% below removal, with the same 66 rounds.
Heap fees are 61,634,880,000; admission is 21.0/29.4/33.0 seconds, receipt
22.2/30.0/34.8, and stable memory 285,736,960 bytes. Against removal, admission
rises 0.6/0.6/1.2 seconds and stable grows 6,225,920 bytes (5.94 MiB); heap is
unchanged. This merits qualification under the complete-instruction priority,
with these tradeoffs retained. The exact Map implementation is now integrated
at `691ea2f9`; final actual-MAIN/Nyxus qualification is recorded above. The
matched 100k/1M-per-map mutation screens remain separate older probe artifacts.
No standalone savings are added.

[Segment controls](../../../rrt/tmp/hylix-round2-20261021/segment-controls/qualification.json)
`efb7f4f6…` separates Rc control slots into bounded 64 KiB slabs. Standard Rc
allocator ownership keeps each slab alive through the last pin/Weak, including
after State teardown; all-pinned scratch remains Global. SDK 198 / RRts 139 pass,
including 30 / five doctests. A pin adds one pool-Rc increment/decrement and grows
the handle from eight to 16 bytes; zero Global allocation on a hit does not prove
lower metered cost or fewer touched regions. The [matched IC screen](../../../rrt/tmp/hylix-round2-20261021/segment-controls/independent-heavy-review.json)
verifies 45,064 raw rows / 18 outputs / 606 sources and exact work, but reaches
471,960,555,634 instructions (+2.209% against its 461.761B base), 81 rounds,
67,644,960,000 heap fees and 298,909,696 stable bytes. Admission is
28.8/39.6/42.6 and receipt 30.6/40.2/43.8 seconds; heap stays fixed. Extra heap
fees explain 2,298,880,000 of the 10,199,823,543 instruction increase; the
remainder still includes unexported stable costs and is not pure computation.
Its [million-per-map common probe](../../../rrt/tmp/hylix-round2-20261021/segment-controls-map-million-probe/independent-review.json)
independently verifies 438 paired raw entries / 28 outputs / 659 archived sources,
with identical arguments and final memory. Total instructions rise from
535,337,089 to 552,154,587 (+3.1415%); heap fees rise 14M to 374,640,000.
Same/neighbor batch means add 11,256.375 / 11,243.8125 instructions with equal
mean heap fees. Distant individual calls add 131,536.515625, including 131,250
extra mean heap fees. Every measured case regresses; these unprofiled traces do
not assign an object-level cause. Neither screen supports selecting this allocator.

[Byte edit](../../../rrt/tmp/hylix-round1-20261021/byte-edit/source-receipt.json)
`ef4e4e91…` lends an initialized exact payload span to an infallible callback
after full identity/range and writable-authority checks. Provider failures after
callback entry trap; default wrappers retain observed read/write and frame hooks.
Root-leaf insertion ends comparison loans before editing and preserves raw owner
transfers and zero padding. The 136 native / 19 doctests and final six-test rerun
pass. Its [matched full screen](../../../rrt/tmp/hylix-round2-20261021/byte-edit/independent-heavy-review.json)
verifies 44,918 raw rows / 18 outputs / 606 sources: artifact `6eca20e2…6391`
uses 459,906,333,072 instructions (0.402% below encoded moves), 78 rounds,
65,407,600,000 heap fees and 291,373,056 stable bytes. Admission is
27.0/37.2/41.4 seconds and receipt 28.2/37.8/42.0; only admission maximum rises
by 0.6 seconds, while heap stays fixed. Its exact-artifact lifecycle passes all five gates, with 626 build files and
680 unchanged outer hashes independently verified.
Controls and byte edit start from encoded moves `b5b4cf05…`, so their IC results
are compared with 461.761B, separately from removal/combined Map.

The separate [single-search insertion screen](../../../rrt/tmp/hylix-round2-20261021/single-search/independent-heavy-review.json)
`a0b219ec…` / `e50eb496…` verifies 44,791 raw rows / 18 outputs / 605 sources.
It reaches 453,132,841,335 instructions and 81 rounds against the 461.761B base,
with admission 31.2/39.0/42.6 seconds, receipt 32.4/39.6/44.4 and 294,060,032
stable bytes. This is component evidence; its savings cannot be added to removal.
The measured combined result above is the relevant integration candidate.

A [fresh-slot initialization check](../../../rrt/tmp/hylix-round2-20261021/fresh-read/evidence.json)
is parked without runtime edits. In the bounded 417.136M selected executor,
State `buffer` contributes 1,019,536 static-plus-bulk instructions (0.2444%).
Its two linked `memory.fill` sites at `0x284531` / `0x28467c` account for 221
events and 905,216 dynamic bytes; adding the nominal 100-per-fill tariff gives
927,316 instructions (0.2223%). Independent review verifies both identical
raw/installed function bodies, actual opcodes, source-profile counts and linked
hashes. Dictionary omission makes the instruction profile truncated even though
the trace and these totals remain intact. This is not a whole-Heavy16 saving
bound or guaranteed removable work: setup and destination page charges remain,
and reused slots already skip zeroing. The observed scope does not justify a
public uninitialized-memory contract; retain initialized slices and safe failed-read reuse.

The new populated mutation probe `1d89473c…` retains the old read/transfer/insert
cases and adds five mutation sequences. Its 768-entry totals are distinct from
the earlier 219-entry probes. At 100k per map, independent reviews of
[base](../../../rrt/tmp/hylix-round2-20261021/encoded-base-mutation-map100k/independent-review.json),
[removal](../../../rrt/tmp/hylix-round2-20261021/encoded-removal-mutation-map100k/independent-review.json)
and [combined](../../../rrt/tmp/hylix-round2-20261021/combined-map-mutation-map100k/independent-review.json)
verify all 15 shared probe files, 2,304 raw entries / 48 shards / 42 outputs /
1,004 archived sources. A separate integer model replays every recorded request
and recomputes all three exhaustive final-content hashes. Final lengths are
96,576 / 100,000 / 100,000. Removal exactly preserves the first ten cases'
instruction, heap-fee and observed-cycle totals.

| Additional sequence | Removal versus base, instructions | Combined versus removal, instructions |
| --- | ---: | ---: |
| Distributed single removal | −1.831% | −26.272% |
| Distributed batch32 | −5.398% | +29.659% |
| Absent batch32 | −15.386% | −0.989% |
| Alternating edge single | −1.018% | −3.111% |
| Alternating edge batch32 | −14.390% | −5.650% |

Whole committed totals are 2,450,898,802 / 2,352,710,368 / 2,425,287,244
instructions and 1,240,720,000 / 1,240,480,000 / 1,206,160,000 heap fees.
Combined is 3.085% above removal despite lower heap fees; the remainder includes
unexported stable costs. Base/removal stable capacity is 41,025,536 bytes versus
combined 38,469,632, with equal 16,842,752 heap capacity. Other combined cases
are mixed. These ordinary-map tradeoffs accompany the prioritized complete
Heavy16 result. Capacity observers/export occur only between uninterrupted
groups, final exhaustive queries after tracing, and no noop is subtracted.
Cycle sums are checked as cycles; client wall times are host diagnostics under
concurrent load and do not measure replica application latency.

The matched million-per-map mutation screens have now completed and independent
replay passes all request/results, trace shards and final contents. Over the 753
measured calls, base/removal/bottom-up combined use
3,339,938,845 /3,181,219,348 /2,039,048,378 instructions; the separate 15 loading
noops cost another 7,249,095 each. Combined saves 35.90% versus removal at 3M
rows but costs 3.09% more at 300k. Its distributed batch deletion changes
−60.45% /+29.66%, respectively; absent deletion and edge-single still regress
about 2.13%/2.17% at 3M. First ten base/removal sequences remain exactly equal.
All final content digests match. The
[tables and compact receipt](../2026-10-21-hylix-map-mutation/results.md)
retain both populations, explicit instruction scope and non-additive Heavy16
tradeoffs. The shape-preserving search experiment later completed Heavy16/life5 at
384,735,669,266 instructions /68 rounds; it remains unselected.

The final closed batch adds two independent leaf combinations: shape+leaf
**385,380,186,301 /66** with life5, and bottom-up+leaf **382,888,534,880 /70**
without lifecycle qualification. Both cost more instructions than original
bottom-up. Dense-fast remains **393,455,396,610 /69**, above removal. These are
unselected separate artifacts and no component savings are added.

A new audit of the existing leaf-prefix 300k artifact verifies 753 measured
calls plus 15 separately recorded loading noops. Its 2,274,238,774 measured
instructions are **3.04% below** removal's 2,345,461,273; grown stable capacity is
**21,823,488 versus 41,025,536 bytes**. Several read and single-transfer cases
regress. This useful ordinary-map result does not select the leaf layout for
Heavy16. The exact [review](../../../rrt/tmp/hylix-round4-20261021/leaf-prefix-map-mutation-map100k/independent-review.json)
records all requests, raw shards, final digests and scope.

The [repetition capture receipt](../../../rrt/tmp/hylix-round3-20261021/payload-repetition-capture.receipt.json)
records a host-assertion failure, unchanged inputs and a partial run. None of the
two planned trace ticks executed. Baseline/query-only inspection is not a
within-frame repetition comparison. Fresh counter snapshots from all 16 canisters
are archived, but capture and analysis stopped before the planned comparison;
their availability establishes no cache savings.
The separate older source-profile continuation ticks are not this capture.
Class-fit work stopped before implementation. Population fixtures reached
preparation/native/host checks; their canonical Wasm and matched IC runs were
cancelled. The [batch closure](../../../rrt/tmp/hylix-round4-20261021/batch-closure.json)
records the stop; no further experiments are scheduled.
