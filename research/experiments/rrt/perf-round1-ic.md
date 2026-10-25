# Round-one actual IC comparisons

**Dependency-provenance audit in progress.** A later combined native test exposed
stale local proc-macro reuse in an mtime-only target shared across worktrees.
The recorded IC measurements remain measurements of their saved artifacts,
but source snapshots alone cannot establish that every cached dependency came
from those snapshots. We are checking build logs and fresh artifact identities
before relying on source-to-performance attribution for subsequent acceptance.
No stale dependency has yet been demonstrated in these IC artifacts.
A guarded content-freshness rebuild now reproduces all seven phase-three Chat
canonical outputs byte-for-byte, directly validating that saved artifact. Other
artifacts retain their individual audit status.
The [build-log audit](build-provenance-audit-2026-10-18/README.md) records explicit
recompilation in phase builds and the remaining cached-control uncertainty.

Acceptance requires the same Motoko behavior. Implementation choices may change;
the workload, payloads, graph visits, reducer effects, topology, arrival/drain
rules, scheduled waits, deadlines, admission limits, instruction budgets and
callback limits must stay matched. A candidate that needs changed deadlines,
limits or caps to improve its result is rejected as a performance win. Exact
work and empty application/transport state are required before comparing drain
throughput. Offered or arrival-window rate alone does not establish capacity.
Known parity failures remain explicit and separate from passing workload counts.

The matched whole-pipeline observer now measures **192,093,730,828 Motoko
instructions** for the full eight-cell heavy workload. The phase-two Rust
artifact uses **7.5326 times** that total. The remaining gap needs substantial
implementation work; the percent-scale candidates below do not meet the target.

Phase one is guarded integrated source `308b0a80`, combining the initial Reactor,
Rechain and Takt candidates without SDK changes. Phase two at `1453216f` adds
only the SDK unchanged-reference and control-refresh candidates. Each
canonical build captures source before compilation, checks it unchanged after,
and passes ordinary SDK prepare/inspect/check-candid. Separate outer-observer
artifacts measure returning update/timer/callback instructions; ordinary cycle
debits are never converted into instruction totals.

## Phase-one exact heavy workloads

Every row below completes 18,000 roots plus 1,200 children, 594,000 graph visits,
180,000 request/notification deliveries, 27,600 permanent blocks and 360,000 wire
frames. The 30 arrival rounds are 600 ms each, with 1,000 offered roots/s, batch
limit 1,024, soft instruction budget 500M, concurrency 4,096 and callback limit
40. There are no rejected admissions, traps, reoffered frames or final pending
work/transport. These are full feed-plus-drain rates in simulated IC time.

| Cells | Artifact | Rounds | Deliveries/s | Batches | Frames/batch | Latency p50 / p95 |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 8 | Fresh Motoko | 54 | 5,555.56 | 1,317 | 273.35 | 7.2 / 15.6 s |
| 8 | Original native RSX | 305 | 983.61 | 4,972 | 72.41 | see baseline evidence |
| 8 | Native prepared-call priority | 325 | 923.08 | 5,812 | 61.94 | 180.0 / 188.4 s |
| 8 | Phase one | 315 | 952.38 | 4,976 | 72.35 | 172.2 / 181.8 s |
| 16 | Fresh Motoko | 50 | 6,000.00 | 2,133 | 168.78 | see baseline evidence |
| 16 | Original native RSX | 269 | 1,115.24 | 4,973 | 72.39 | see baseline evidence |
| 16 | Native prepared-call priority | 255 | 1,176.47 | 6,002 | 59.98 | see baseline evidence |
| 16 | Phase one | 232 | 1,293.10 | 5,261 | 68.43 | 111.0 / 130.2 s |

Phase one improves throughput by 3.17% / 9.91% over the priority candidate for
eight / sixteen cells, with 14.38% / 12.35% fewer batches. Relative to the original
native artifact, eight-cell throughput regresses 3.17% while sixteen-cell
throughput improves 15.95%. This mixed result does not establish an acceptable
combined candidate or a twofold Motoko win. Observed cycles are 3,194,636,786,782 /
3,189,322,696,097, 3.71% / 3.34% below the priority artifacts; these remain prices.

The phase-one four-cell heavy smoke completes 64 workflows, 1,980 visits, 600
deliveries and 92 blocks in 13 rounds and 80 batches. The unchanged original
Fourcans source suite retains its known seven passes and seven failures: six
rich-history assertions lack the port's corresponding data, and the original 1M
absolute budget does not drain on this runtime. The separate, explicitly labeled
5M case completes all 240 visits in 21 rounds. No original assertion or budget
was replaced. The missing source behavior remains a parity gap.

The eight-cell outer-only observer completes the same 315 rounds and 4,976
batches. Its **1,474,249,233,831 complete returning-entry instructions** are
3.653% below the priority control's 1,530,140,048,331. All 7,368 SDK callbacks
close 4,976 peer calls plus 2,392 continuations, and all 143 timer scope callbacks
close 143 timer executor calls; cleanup/traps are zero. Observed cycles differ
from ordinary phase one by only 0.000495%. This keeps instruction reduction,
packing and simulated-time throughput separate.

| Complete entry | Count | Mean metered instructions |
| --- | ---: | ---: |
| Scheduler continuation | 2,392 | 502,490,028 |
| Reactor receive | 4,976 | 18,896,102 |
| Workflow admission | 18,000 | 5,939,733 |
| SDK reply/reject callback | 7,368 | 9,042,136 |
| Timer executor | 143 | 28,854,848 |
| Global timer | 715 | 697,030 |
| Timer scope callback | 143 | 725,907 |

The continuation includes all scheduled business/storage/transport work; its
large share is not scheduler overhead. Samples cover the full original returning
Wasm entry with tiny observer overhead, excluding post-sample observer
bookkeeping and replica-only round charges. The [outer-observer receipt](phase1-ic-results-2026-10-18/outer-observation-receipt.json)
pins source/artifact identity, endpoint totals, callback closure and overhead.

## Same-boundary Motoko instruction control

The Motoko observer uses the same end-of-original-Wasm Counter0 boundary as the
Rust observer, including scheduled execution, reducers/blocks, wire processing,
reply callbacks and runtime teardown. It covers all update and global-timer
exports plus every compiler callback target. Its static audit resolves all 112
IC callsites to 15 wrapped table slots, with no unknown or unwrapped site and no
direct/ref.func executable use of selected callback functions. Original function
bodies and business signatures stay byte-identical. The existing private Candid
service and full constructor DID each add only the diagnostic query.

The exact full workload retains the control's 54 rounds, 1,317 batches and
7.2/15.6-second p50/p95 latency, with all work/queues drained and zero traps or
cleanup calls. Observed cycles increase only 0.002012%. All 1,317 peer calls have
typed acknowledgement callbacks, and all 2,035 async-helper self-calls have
1,959 unit plus 76 boolean callbacks. The complete instruction total covers
24,978 returning entries.

| Exact full-work observer | Metered instructions | Relative to Motoko |
| --- | ---: | ---: |
| Motoko | 192,093,730,828 | 1.0000 |
| Rust prepared-call priority | 1,530,140,048,331 | 7.9656 |
| Rust phase one | 1,474,249,233,831 | 7.6746 |
| Rust phase two | 1,446,966,902,918 | 7.5326 |

These are observed whole-pipeline totals over the same exact work, not a ratio
of receiver body timers or inverted cycle prices. The phase-two observer changes
its schedule slightly, as described below. [Motoko artifact, coverage, callback
closure and control perturbation](instruction-profile/2026-10-18/motoko-outer-8-receipt.json),
[small exact-work qualification](instruction-profile/2026-10-18/motoko-outer-small-receipt.json).

The fixed trial offers 18,000 roots over 18 seconds and produces 180,000 logical
deliveries. Its maximum possible full feed-plus-drain rate is therefore 10,000
deliveries/s: at most 1.8 times the eight-cell Motoko result, or 1.667 times the
sixteen-cell result. A twofold capacity claim requires an additional matched
higher-offer sweep for both runtimes after candidates approach the current
control. Existing workload, timing, deadlines, admission limits, budgets,
callbacks and full guarantees remain unchanged.

## Phase-one populated Chat

The original 15 API scenarios pass. The small smoke completes all 66 messages in
nine rounds and 22 batches; its two-round arrival window cannot qualify capacity.
The populated trial keeps the original 100,000 users, 2,000 channels, seed 42,
128-byte payload, eight subnets of eight canisters, 40 warmup plus 80 measurement
rounds of 333 ms, 300-round drain cap, 500M budget and 130 callback units.

All 79,920 workflows and destination commits finish in 129 rounds, with zero
traps/errors/rejections/failures/pending transport. Measured commits are
1,998.686/s at 2,000/s offered; backlog changes from 2,926 to 2,915 and passes the
existing finite-window sustainability test. Measured commit latency has an
885.89 ms mean and histogram p50/p95 upper bounds of 1,200/2,400 ms.

The original native baseline also takes 129 rounds. Phase one sends 118,447
physical batches versus 114,710, a 3.258% increase; observed cycles increase
2.342%, from 5,335,071,981,312 to 5,460,002,304,896. The matched outer-observer
comparison confirms a **2.379% complete-instruction increase**, from
1,738,251,305,140 to 1,779,596,144,510. It completes exactly the same work in 129
rounds with empty transport and no traps/cleanup, including returned async tails.
The observed original/phase-one runs use 114,718/118,435 batches, 3.240% more.
Their small packing differences from ordinary runs mean the observed cycle
difference cannot be called pure probe overhead. The combined phase-one
candidate fails the no-regression gate at this point. Timing, packing, placement
and individual library causes have not been isolated.

| Complete entry | Original mean instructions | Phase-one mean instructions |
| --- | ---: | ---: |
| User send | 4,507,736 | 4,604,510 |
| Reactor receive | 3,029,414 | 3,112,718 |
| SDK reply/reject callback | 2,569,081 | 2,686,704 |
| Timer executor | 181,608,778 | 178,395,950 |
| Global timer | 750,736 | 749,579 |
| Timer scope callback | 570,581 | 559,208 |

All 114,718 / 118,435 peer calls have corresponding SDK callbacks, and all
4,022 / 4,033 timer executions have corresponding timer scope callbacks. No
continuation calls are needed at this offered rate. [Exact comparison and
endpoint totals](phase1-ic-results-2026-10-18/chat-outer-comparison-receipt.json).

## SDK-only phase-two increment

Phase two passes all 15 original Chat API checks and the same 66-message smoke.
The populated 79,920-message trial again drains in 129 rounds, with no errors,
traps, failed work or retained transport. Its outer observer reports
**1,761,809,891,045 instructions**, 0.9995% below phase one and 1.3553% above the
original baseline. Observed physical batches are 118,407, versus 118,435 in phase
one. All 118,407 peer callback pairs and 4,037 timer callback pairs close; no
continuations or cleanup callbacks occur. The ordinary artifact sends 118,484
batches and uses 5,423,436,861,952 observed cycles, with the same drain rounds.

The SDK increment reduces instructions in this combined workload, while the
candidate still fails the no-regression gate relative to the original baseline.
Equal rounds at this offered load establish neither saturation nor a capacity
win. [Phase-two Chat sources, API, exact work, endpoint totals and hashes](phase2-ic-results-2026-10-18/chat-comparison-receipt.json).

Both phase-two heavy trials complete all original work and drain with zero
traps/rejections. Eight cells take 307 rounds and 4,933 batches, improving
ordinary throughput 2.61% from phase one's 315 rounds. Sixteen cells take 242
rounds and 4,894 batches, regressing throughput 4.13% from 232 rounds despite
fewer batches. These results remain far below the matched Motoko controls.

The phase-two eight-cell outer observer measures 1,446,966,902,918 instructions,
1.85% below phase one's 1,474,249,233,831. It takes 305 rounds and 4,979 batches,
which differs from its ordinary 307-round/4,933-batch schedule. Its instruction
total covers the exact complete work, but its throughput must stay diagnostic;
the cycle difference is not a pure observer-overhead estimate. This mixed result
fails the combined no-regression gate. [Heavy counts, source hashes, callback
closure and endpoint totals](phase2-ic-results-2026-10-18/fourcans-comparison-receipt.json).

Evidence: [phase-one counts, provenance and file hashes](phase1-ic-results-2026-10-18/complete-workloads-receipt.json),
[Chat API and small qualification](phase1-ic-results-2026-10-18/chat-qualification-receipt.json),
[original controls](rsx-native-comparison-2026-10-18.md), and
[complete instruction attribution methodology and baseline](instruction-profile/results-2026-10-18.md).

## Combined phase-three Chat increment

The frozen phase-three source (`8dc4eeae`) passes all 15 original Chat API
checks and the 66-message smoke. The same populated low-load trial completes
all 79,920 workflows and unique destination commits in 129 rounds, with empty
transport and no traps, rejections, failures or ingress errors. Its complete
returning-entry observer reports **1,689,978,131,923 instructions**, 4.077% below
phase two and 2.777% below the original native baseline. This includes all
111,461 peer callback pairs and 4,014 timer execution/callback pairs; no
continuations or cleanup callbacks occur.

The ordinary artifact sends 111,439 batches and uses 5,202,041,212,800 cycles;
the observer sends 111,461 batches. Their host execution times are 351.35 and
352.57 seconds, separate from the 42.957 simulated seconds. Ordinary mean
commit latency over all messages including drain is 778.88 ms. Equal drain
rounds at the fixed 2,000/s offered rate do not establish capacity, and the
small packing difference prevents treating the cycle difference as pure
observer overhead. The full heavy and exact current-main Chat comparisons below
complete the measured performance selection gate. This low-load point alone
does not establish capacity. All original workload, timing,
budget, admission, callback and drain settings are preserved.

[Phase-three sources, API checks, raw results, exact counts, endpoint totals
and file hashes](phase3-ic-results-2026-10-18/chat-comparison-receipt.json).

## Phase-three full heavy comparison and source identity

Phase three completes all 19,200 workflows, 594,000 visits, 180,000 logical
deliveries, 27,600 blocks and 360,000 wire frames in both heavy trials. All
workflow, event, transport, physical-call and callback backlogs drain, with
zero traps, failures or rejections. Ordinary eight-cell execution takes 296
rounds (177.6 simulated seconds), 4,674 batches and 3,066,412,367,544 cycles.
Sixteen cells take 235 rounds (141 seconds), 4,569 batches and
3,037,847,518,887 cycles. P50/p95 admission-to-completion latency is
161.4/171.6 seconds at eight cells and 117/132.6 seconds at sixteen.

The relevant current-main control is the prepared-priority artifact: all 253
captured Rust files match `59e3bfa1` byte for byte. Against its 325/255 rounds,
phase three improves ordinary throughput **9.797% / 8.511%**. The historical
original native control (305/269 rounds) differs only in Takt engine code and
lacks that ordering correction. Phase three also improves both points versus
phase two (307/242 rounds), while remaining 1.277% slower than the historical
phase-one sixteen-cell best (232 rounds). These baselines are distinct.

The eight-cell whole observer records **1,413,640,522,887 instructions** over
32,779 returning entries, 2.303% below phase two and 7.614% below current main59.
Its 297 rounds and 4,681 batches differ slightly from the ordinary schedule.
All 6,940 SDK callbacks close (4,681 peer calls plus 2,259 continuations), as do
125 timer callback pairs; no cleanup callbacks occur. Its total remains
**7.359 times** the matched Motoko control's 192,093,730,828 instructions.
The full fixed feed still cannot establish twice Motoko capacity.

The earlier Chat baseline used above is not main59: it differs in 18 Rust paths.
The exact main59-equivalent Chat control is now measured below; it confirms
a 5.217% complete-instruction improvement. The combined phase-three SDK contains
only the qualified unchanged-reference/control-refresh increment, not the
rejected later cache candidate. Existing port-parity failures remain separate
correctness work; no performance qualification changes the Motoko behavior,
workload, timing, admission, budget or callback conditions.

[Full heavy raw results, endpoint totals, exact drain and source hashes](phase3-ic-results-2026-10-18/fourcans-comparison-receipt.json).
The [short exact-work screen](heavy-screen-2026-10-18.md) now provides a fast
preliminary gate using existing artifacts; it does not replace these full gates.

## Matched Motoko Chat whole-message control

The preserved Motoko Chat artifact now has the same returning-entry observer
boundary, with byte-identical original function bodies, preserved table
positions and an exhaustive 112-callsite/15-slot callback audit. Its original
private metadata and full constructor interface add only the observer query.
The 66-message smoke and the same populated trial pass, with no traps, failed
work, rejected calls or final backlogs.

All 79,920 workflows and destination commits finish in 127 rounds and 110,181
batches. The complete instruction total is **1,435,604,286,075** over 540,359
returning entries. This is separate from Motoko's own RTS counter. All 228,248
reply callbacks close: 110,181 peer receives and 118,067 async-helper updates.
No reject, cleanup or upgrade callbacks execute. Mean commit latency including
drain is 748.90 ms. The same ordinary control takes 127 rounds and 110,179
batches; small scheduling/heap differences prevent interpreting cycle changes
as isolated probe overhead.

Phase-three Rust uses **1.17719 times** this Motoko complete total; the earlier
Rust baseline uses 1.21082 times. Rust and Motoko have different entry counts
and amounts of scheduled work per entry, so individual endpoint means do not
replace the complete total. This fixed low offered rate still establishes no
capacity ratio. [Raw results, callback closure, exact source/interface coverage
and endpoint totals](instruction-profile/2026-10-18/motoko-chat-outer-100k-250-receipt.json).

A [read-only SDK message-finalization feasibility review](ic-message-finalization-2026-10-18.md)
now maps all returning entry, async-poll, cleanup, trap and upgrade boundaries.
It proposes experiments and required proofs; it changes no implementation.

## Phase-three selection against exact current main

Phase three passes the measured performance selection gate against the current
main runtime at `59e3bfa1`. The new main Chat control captures all 216 Rust input
files byte-identically to that reference, separately recording the approved
build/environment-tool differences. Its canonical Wasm SHA-256 is
`fa07e44b2e2af41a5626cd65af4881ffc0ab7611026c769d4ad10cd1cd03f885`.
The later const-evaluation build optimization is independently qualified as
contract-equivalent; it was not part of these frozen benchmark inputs.

| Complete workload | Current main | Phase three | Change |
| --- | ---: | ---: | ---: |
| Heavy, 8 cells: ordinary drain rounds | 325 | 296 | +9.797% throughput |
| Heavy, 16 cells: ordinary drain rounds | 255 | 235 | +8.511% throughput |
| Heavy, 8 cells: complete instructions | 1,530,140,048,331 | 1,413,640,522,887 | −7.614% |
| Chat: ordinary drain rounds | 129 | 129 | Same fixed offered load |
| Chat: complete instructions | 1,783,000,029,680 | 1,689,978,131,923 | −5.217% |
| Chat: ordinary physical batches | 115,216 | 111,439 | −3.278% |
| Chat: mean commit latency including drain | 835.36 ms | 778.88 ms | −6.76% |

All counts below cover the complete arrival-plus-drain interval and divide by
simulated IC seconds. Physical batch rates are transport work, not logical
throughput. Chat business dispatch is unrecorded and creates no permanent blocks.

| Pipeline metric per simulated second | Main, heavy 8 | Phase 3, heavy 8 | Main, heavy 16 | Phase 3, heavy 16 |
| --- | ---: | ---: | ---: | ---: |
| Logical deliveries | 923.08 | 1,013.51 | 1,176.47 | 1,276.60 |
| Wire frames | 1,846.15 | 2,027.03 | 2,352.94 | 2,553.19 |
| Physical batches | 29.81 | 26.32 | 39.23 | 32.40 |
| Permanent blocks | 141.54 | 155.41 | 180.39 | 195.74 |
| Workflow visits | 3,046.15 | 3,344.59 | 3,882.35 | 4,212.77 |
| Workflow completions | 98.46 | 108.11 | 125.49 | 136.17 |

The exact current-main, phase-three and Motoko Chat trials all execute 323,676
workflow visits, 83,916 task attempts, 78,676 Reactor logical requests and
78,676 results (157,352 wire frames), as well as the same 79,920 workflows and
unique commits. The 1,244 local deliveries need no Reactor request. For both
Rust ordinary trials, the full interval is 42.957 simulated seconds: visits
7,534.88/s, logical requests 1,831.51/s, wire frames 3,663.01/s, and completions
and commits 1,860.47/s. Physical batches fall from 2,682.12/s to 2,594.20/s.
These fixed-load rates demonstrate equal complete work, not maximum capacity.

The main control passes all 15 original API cases and the 66-message smoke. Its
115,239 observed peer callback pairs and 4,023 timer pairs all close. Both
ordinary and observed trials finish with zero rejected admissions, failed work,
ingress errors, traps, pending workflows or transport/callback/physical debt.
Ordinary/observed batch counts differ slightly, so their cycle delta remains
separate from observer overhead. Host execution takes 355.30/356.81 seconds;
canonical build wall time is 355.80 seconds, separately recorded.

Together with the independently completed SDK regression gates—1,024 original
API cases, 857 native tests, and the [2,568-call populated application screen](performance/sdk-phase3-app-screen/receipt.json)
with no per-case instruction regression—this supports the phase-three
performance increment, adopted in main as `d1a14f8d`. The frozen measured
artifacts remain pinned to `8dc4eeae`; their source and build receipts are
unchanged. The 16-cell historical phase-one best remains recorded
above. The newer parity fixes, ranked-edge representation and inline-payload
changes stay separate until their combined behavioral and performance gates
pass. The target of twice Motoko throughput is not achieved.

[Exact current-main Chat comparison and hashes](main59-chat-results-2026-10-18/comparison-receipt.json),
[complete Chat graph/transport work parity](main59-chat-results-2026-10-18/work-parity-receipt.json),
and [phase-three heavy comparison](phase3-ic-results-2026-10-18/fourcans-comparison-receipt.json).

The isolated ranked-edge candidate now passes a [focused actual IC lifecycle gate](qualification/perf-round1-ranked-edge/receipt.json):
fresh format 11, shared aliases, late-trap rollback, two same-format KEEP
upgrades, and atomic rejection in both format 10/11 directions. Its 78.32-second
small fixture build and 2.61-second execution qualify those specific boundaries,
not a full RRT performance result. The combined candidate below follows that focused qualification; its full
performance and combined lifecycle evidence remains separate.

## Phase-four combined screen

Frozen combined source `3a2c1606` adds the corrected behavior, ranked edges and
inline payload representation. The canonical Fourcans build captured 334 inputs
and verified them unchanged with both Cargo content-freshness controls active.
It reused the now-warm Chat target serially with 16 jobs: 618.315 host seconds,
including native 4m30s and Wasm 5m46s, with no target-cache waiting.

The separately named three-arrival-round heavy screen completes the same 1,920
workflows, 59,400 visits, 18,000 deliveries, 2,760 blocks and 36,000 wire frames.
All application/transport debt, rejection, failure and trap checks pass.

| Matched short heavy screen | Phase 3 | Phase 4 |
| --- | ---: | ---: |
| Complete returning-entry instructions | 128,791,306,459 | 109,746,636,650 |
| Feed plus drain rounds | 22 | 20 |
| Physical batches | 557 | 525 |
| Completion latency p50 / p95 | 10.8 / 12.6 s | 9.6 / 10.8 s |

The short screen uses 14.7872% fewer instructions and completes 10.0% faster in
simulated time. Its measured host execution is 11.976 seconds, with 16.607
seconds of process wall time, separate from compilation. All 700 SDK callbacks
close 525 peer plus 175 continuation calls, and all 28 timer pairs close.
These results selected the candidate for the separately measured full gates below;
they did not predict those results or establish capacity. The canonical Chat
build also passed its guard, original 15 API cases and 66-message smoke; its full
ordinary/observer workloads and selected combined lifecycle gates pass below.
Root reports the same SDK source passes 1,017 native tests and the
2,568-call populated app screen with exact behavior and no instruction regressions.

[Phase-four source, observer and short-screen evidence](phase4-ic-results-2026-10-19/comparison-receipt.json).

## Phase-four full heavy comparison

The candidate completes all 19,200 workflows, 594,000 visits, 180,000 deliveries,
27,600 permanent blocks and 360,000 wire frames with zero rejected admissions,
reoffers, traps, failures or application/transport/physical/callback debt. Existing
canonical block sample and certificate-prefix checks pass without adding ticks
to flush the original fixed-deadline certification tail.

| Full heavy | Main59 priority | Phase 3 | Phase 4 | Fresh Motoko |
| --- | ---: | ---: | ---: | ---: |
| Ordinary 8-canister rounds | 325 | 296 | 217 | 54 |
| Ordinary 16-canister rounds | 255 | 235 | 195 | 50 |
| Ordinary 8-canister batches | 5,812 | 4,674 | 4,610 | 1,317 |
| Ordinary 16-canister batches | 6,002 | 4,569 | 4,465 | 2,133 |
| Whole 8-canister instructions | 1,530,140,048,331 | 1,413,640,522,887 | 1,196,059,712,206 | 192,093,730,828 |

Throughput improves 36.4055% / 20.5128% over phase three, with 15.3915% fewer
complete eight-canister instructions. Relative to main59 priority, throughput
improves 49.7696% / 30.7692% and instructions fall 21.8333%. These remain saved
control comparisons with individual dependency-provenance status recorded above.
The candidate still uses 6.22644 times Motoko's instructions and achieves only
24.8848% / 25.6410% of its drain throughput. Twice Motoko is not achieved.

Full eight-/sixteen-canister logical deliveries are 1,382.49 / 1,538.46 per
simulated second; wire frames 2,764.98 / 3,076.92; batches 35.41 / 38.16; permanent
blocks 211.98 / 235.90; visits 4,562.21 / 5,076.92; workflow completions including
children 147.47 / 164.10. Latency p50/p95 is 111.6/124.2 s and 97.2/110.4 s.
The ordinary/observer eight-canister placement and latency match exactly; all
6,440 SDK and 160 timer callback pairs close, cleanup is zero, and observed cycle
overhead is 0.0005654%. The [full receipt and endpoint means](phase4-ic-results-2026-10-19/README.md)
keep metered instructions separate from prices, packing and simulated time.

## Phase-four full Chat comparison

Both full Chat artifacts finish all 79,920 workflows/unique commits, 323,676
visits, 83,916 task attempts and 157,352 request/result frames, with zero rejected
admissions, failures, traps, ingress errors or application/transport debt. The
canonical build keeps 290 inputs unchanged and shares all 269 common SDK/RRT/
tool/config inputs with the frozen Fourcans runtime. Original 15 API cases and
the 66-message smoke pass.

| Full 100k-user Chat | Main59 control | Phase 3 | Phase 4 |
| --- | ---: | ---: | ---: |
| Whole returning-entry instructions | 1,783,000,029,680 | 1,689,978,131,923 | 1,614,564,245,103 |
| Ordinary feed plus drain rounds | 129 | 129 | 129 |
| Ordinary physical batches | 115,216 | 111,439 | 111,436 |
| Mean admission-to-commit latency, including drain | 835.3625 ms | 778.8792 ms | 778.2958 ms |

Instructions fall 4.46242% versus phase three and 9.44676% versus main59, while
remaining 1.12466 times Motoko. Equal low-load rounds do not establish a capacity
win. All 111,475 observed peer callbacks and 4,013 timer pairs close; there are
no continuations or cleanup calls. Ordinary/observer batches and latency differ
slightly, so their 0.02236% cycle delta is not a pure observer-overhead estimate.
Exact work, endpoints, host/simulated times and lifecycle status are in the
[combined comparison receipt](phase4-ic-results-2026-10-19/comparison-receipt.json).

The selected combined lifecycle gates are complete. The [ValueSlot actual IC
packet](../../ver1/research/experiments/value-slot-ic/receipt.json) passes 10 checks
for owning aliases, fitting/external fallback, late publication rollback,
two KEEP operations, incompatible-contract rejection and bounded reclamation.
The unchanged [Takt actual IC suite](qualification/perf-round1-phase4-takt/receipt.json)
passes all 16 checks on exact frozen combined source `3a2c1606`, including typed
migration, KEEP, graph blocking, physical handler ownership, late/sibling
callbacks and unresolved ReadOnly addresses. All 497 outer inputs and four
canonical artifact markers pass. IC execution takes 7.943 host seconds,
separate from its archived build/cache-transition time. These gates support
phase-four promotion; they do not prove every API behavior or meet the twofold
Motoko throughput target.

## Fresh phase-four coarse attribution

The [current coarse profile](phase4-coarse-profile-2026-10-19.md) uses exact
adopted phase-four production with diagnostic-only probes and a fresh canonical
interface. All 551 inputs stay unchanged and the exact 1,920-workflow short case
drains with zero failures/tails. Its complete-entry total is 122,413,184,274
instructions, 11.5416% above the whole-only control, with 21 versus 20 rounds
and 568 versus 525 batches. Probe overhead and changed placement remain explicit.

Disjoint instrumented shares include metadata/descriptor reads 14.98%, Cell
get/set 7.89%/4.30%, ownership release/retain 6.72%/5.27%, Map read/write sessions
5.75%/3.58%, reclaim/finalize 5.11%/2.93% and allocation/create 4.68%/4.06%.
The remainder is 22.52%. Metadata counts are invocations, not misses. The
historical prepared-priority fine profile above predates ranked/inline changes
and has different workload/hook boundaries; its shares are not current
attribution or directly comparable. These diagnostics support targeted screens,
not projected gains, and leave the adopted full performance results unchanged.
