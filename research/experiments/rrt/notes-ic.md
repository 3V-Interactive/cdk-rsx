# IC/benchmark lane notes

These are implementation findings, integration checks and source/tooling issues
to keep visible while porting.

1. The remembered approximately 6,500 messages/s result is sixteen heavy-workload
   cells during a selected arrival window, not eight physical IC messages/s.
   Preserve the eight-cell benchmark separately; do not manufacture a comparison.
2. Historical controls used patched PocketIC 10, current RSX qualifies on 16. Run
   both languages on one server before ranking. The custom replica-profile API
   may be unavailable and must remain explicitly unavailable. Pinned source has
   7B versus 4B per-partition round budgets and different memory-access metering.
3. RSX 1 GiB runtime-address prefix consumes logical main-memory capacity per
   canister even with sparse accesses. Report capacity separately from payload;
   check 64-canister resource/cycle settings before a large chat run.
4. Physical callback weight differs from logical workflow concurrency. The
   source's two-unit Reactor exchange lease is now exercised by the actual IC
   two-peer cleanup test below. A native async handler also has a source policy
   reservation of two units, but arbitrary user code can create additional
   parallel IC calls. That fixed policy is not proof that arbitrary handler
   fanout consumes at most two callbacks; extra fanout must share coordinated
   permits or an explicit declared bound. Keep the handler's physical slot
   until its real future exits, even after logical timeout.
5. Timer handles/native futures are transient. Restore durable scheduler intent
   after KEEP, refuse unsafe live callback upgrades, and qualify real callback
   cleanup/trap behavior. Native tests alone cannot prove replica rollback.
6. Client `awaitCall` can add unwanted rounds; fkinchat has an explicit tick
   single-submission adapter. Preserve it and test a failing result poll.
7. Muck's ELF interpreter points to a collected Nix path. Read-only loader
   workaround via `python3 -B` and fkinchat's `native.py` succeeded; no installation
   was changed.
8. Rechain license metadata conflicts with its MIT LICENSE. Takt/fkinchat have no
   explicit root license; retain attribution and resolve packaging notices.
9. The first Reactor adapter launched all peer exchanges with protected `spawn`.
   SDK callback-trap cleanup cancels all protected tasks attached to that method,
   which could prematurely release another peer's still-live physical lease.
   The adapter now uses `spawn_migratory`; require a real two-peer callback-trap
   test before declaring this path qualified. `ExchangeGuard` must retain the
   exchange until finalization succeeds, so rolled-back callback work can be
   retried by cleanup. Cleanup may write storage, read time and arm the IC global
   timer; it cannot issue new calls or spawn tasks. A queued timer is permissible.
    Actual PocketIC qualification now passes: one peer's finalization trap leaves
    the other peer's two physical callback units held until its own callback.
    The failed frame retries without duplicate destination delivery. Both an
    observed failed-contact outbox and a separately proven never-sent outbox
    survive KEEP; the latter records zero batches before upgrade. The first
    offline-test timeout was a clock/test predicate issue: a frozen-time tick
    cannot make a later retry deadline due. Evidence is in
    `qualification/reactor-ic.json`, with exact runner/Wasm/server hashes.
10. The SDK's default 128 KiB endpoint argument limit cannot admit Reactor's
    valid near-1.9 MB batches. Candid's additional RSX 1M decoding quota also
    rejects a valid large blob. The selected fix restores upstream CDK defaults:
    no extra SDK byte limit, decoding-work quota or 128-entry type-table cap;
    keep upstream's skipping quota of 10,000 and the codec allocator optimization.
    IC limits depend on context: same-subnet requests permit 10 MiB, cross-subnet
    requests 2 MiB, replicated responses 2 MiB and ordinary non-replicated query
    replies 3 MiB. An initial proposal to make 2 MiB a universal SDK cap was
    incorrect and is discarded. Reactor's own 1.9 MB portable batch policy is
    independent. See [the primary-source audit](ic-message-limits.md).
11. PicJS 0.16.1 nanosecond-to-Number conversion causes sub-microsecond time
    rounding at current timestamps. The copied control harness rounds readings
    to milliseconds with a <0.001 ms assertion; integral requested advances and
    the source exact round-time assertion are preserved. Setting the clock into
    the past is rejected by PocketIC and is not a solution.
12. The shared chat harness keeps missing Rust RTS instruction/heap fields
    `null` through aggregation and deltas. Management `query_stats` is query-only
    and delayed; it cannot replace cumulative update/callback instruction counts.
    Standard `canister_status` memory snapshots are available outside measured
    rounds. Their Wasm/stable sizes describe logical allocation, not live object
    bytes or physical residency. Management calls may execute rounds, so the
    common harness collects them only after population and complete drain.

Harness copies and test inventory are captured. Three archived-artifact workload
smokes and fifteen JS harness tests passed on PocketIC 16. Fresh current-source
builds also passed JSON regeneration/typechecking and the same three workload
smokes. The unchanged 15-check fkinchat actor correctness suite then passed,
including actual retention eviction and expected negative cases. All 415
captured input/source hashes remained unchanged. At this initial gate, no large
benchmark or Rust throughput comparison had run. Use the fresh controls as the
performance baseline; archived heavy telemetry differs from current defaults.

The adapted `bench/chat-rsx` harness also ran the fresh Motoko chat artifact on
PocketIC 16: 256 users, 16 channels, 757 memberships, 66 admitted/committed/done,
20 physical batches and full drain in six rounds. All content checks passed.
The same counts and round shape held before and after adding outside-measurement
management memory snapshots. Seventeen harness tests pass, including explicit
unavailable-metric propagation. See `current-control-smoke-2026-10-18/chat-common-harness.json.gz`.

The first Rust chat artifact completed the same small workload with all 66
destination commits and workflow completions, no failures, 22 physical batches
and nine rounds; the matching Motoko control took 20 batches and six rounds.
These tiny cases expose different admission/driver wake timing, not a saturated
throughput ranking. At round two Rust had two commits versus 39 in the control.
Source `Scheduler.runInline` flushes dirty registrations and yields only to a
higher priority. Rust initially deferred whenever *any* registration was dirty,
including the newly admitted workflow itself. The Reactor owner is investigating
safe static priority bounds without re-entering a root scope.

The same Rust artifact passed the first 14 chat actor checks, including actual
3,001-message channel and 301-message DM retention. The last source check found
missing standard `get_chain_info`/`get_blocks` exports. This is an application
wiring omission to fix and rerun; the source check remains intact. The successful
small smoke is separately recorded in `qualification/chat-rsx-smoke.json.gz`.

The fresh Motoko Fourcans original actor suite passed 13/14 cases on PocketIC16,
including 16 cells at exactly 1,000 ingress/s, retries and offline-child upgrades.
Its original 1M absolute soft-budget case cannot enter work under this replica's
entry/memory metering: 104,909 empty scheduler turns per cell and zero steps.
The source failure is archived without relaxing its assertion; a separate
explicit higher-budget qualification uses the same workload. See
[instruction observation and budget scope](workload-instruction-observation.md).
The existing Wasm benchmark observer covers selected update exports, not timers
or callbacks, so it cannot yet supply complete asynchronous workload totals.

The later full heavy Motoko controls have now passed on the shared runner: both
8 and 16 cells completed 18,000 roots, 1,200 children, 594,000 visits, 180,000
logical endpoint deliveries and 27,600 canonical blocks. Full drains took 54
and 50 rounds respectively. Their arrival-window backlogs grew, so the faster
window rates are not sustainable throughput claims. Exact compressed results are
in `matched-large-2026-10-18/`; the current summary is
[the Motoko baseline](motoko-baseline-2026-10-18.md). The first stable Rust
comparisons are recorded separately below.

The first stable RSX Fourcans artifact now passes the full eight-cell heavy run
with all expected counts and no traps, but needs 402 rounds versus Motoko's 54.
The [matched comparison](rsx-motoko-comparison-2026-10-18.md) records exact
artifacts, cycle/memory distinctions and remaining qualification gaps. The
source's five currently eligible actor checks and separate 5M qualification
also pass. The first stable chat artifact passes the small workload and its
fourteen business checks; the final source check exposes snake_case versus
source camelCase Rechain settings names. Keep the assertion intact until the
wire contract is corrected and rebuilt. The sixteen-cell stable heavy run also
passes every benchmark count/content check, taking 324 rounds versus Motoko's
50. The frozen stable 100k-user chat workload also passes every workload check
and qualifies at the offered 2,000 sends/s, with 129 versus 127 total rounds
and 3.78% more observed cycles. Its separate API inspection gap remains recorded.
Retained placement uses the exact initial frozen sources, avoiding later fixes
as a confounding change. The completed eight-cell retained heavy run takes 386
rounds versus stable's 402, and sixteen cells takes 326 versus 324. Both use
slightly more cycles. Independent source/build/Candid checks verify placement
propagation and isolate the two constructor edits; results are in
[the placement comparison](rsx-placement-comparison-2026-10-18.md). This does not
test the specialized native retained collections or later optimized implementations.

The requested next implementation uses specialized native retained collections
throughout the RRT libraries and applications, including tracked owning values
and variable payloads where needed. It is not another placement-only switch.
The original Motoko 3,000 sends/s/subnet high-load control continues; encoded
retained high-load and further stable high-load runs are paused until the native
implementation has a qualified shared revision. The current source constraints
and upgrade/ownership acceptance checks are recorded in
[the native retained IC review](native-retained-ic-review.md).

The native implementation review found and resolved two concrete safety gaps
before Wasm qualification: generated enum slots needed a private child-module
boundary so safe application code could not forge the active union tag, and
raw native handle identities needed a physical layout fingerprint beyond their
encoded Codec contract. The current source has both fixes. Native continuation
records now preserve owning child graphs and cold byte validation; ordinary-heap
controls reject owning slots at compile time. Empty dynamic vectors no longer
allocate a resource. The exact reviewed source hashes are recorded in
[the source-review receipt](qualification/native-retained-source-review.json);
this receipt does not claim tests or final IC artifacts were run.

The first high-load Motoko control encountered host ENOSPC while PocketIC wrote
state overlays during post-drain management memory observation. The final run
record had not yet been saved, so its final throughput, cycles and memory are
unavailable. Exact failure diagnostics, progress log and original harness are
archived under `matched-large-2026-10-18/motoko-chat-100k-3000-host-failed*`. The
adapter now checkpoints raw measurements before later profile/verification/status
observations, with an explicit observation phase. Workload/time/counting rules
are unchanged; pending observation is never described as complete qualification.

After cleanup restored more than 230 GiB of free host disk, the same Motoko
3,000/s/subnet control was restarted at `2026-10-18T20-20-55-135Z` using the
unchanged frozen source artifact, workload, topology, 300-round drain cap and
normal PocketIC 16 configuration. Only the adapter's failure-safe result
checkpointing and already-documented observer settings differ. It completed all 959,040 workflows/messages in 191 rounds (63.603s), using
21,564,719,576,576 observed cycles. Verification and empty-queue checks pass.
Measured arrival-window throughput is 17,317.79 commits/s, while backlog grows
by 205,010; the full feed-plus-drain average is 15,078.53/s. Thus it does not
sustain the offered 24,000/s. The complete result is archived in
`native-retained-results-2026-10-18/motoko-chat-100k-3000.json.gz`; the earlier
host-failed attempt remains separate.


Generic native value/ownership qualification now passes on actual pinned PocketIC
16. The final five canonical fixture artifacts pass all thirteen checks: native
segment boundaries, external string slots inside a bounded vector, opaque module
aliases, post-scope trap rollback, KEEP, same-size nested ABI rejection and
explicit root/child conversion. The extension also checks inline/external
BoundedNat transitions and rollback, bounded numeric ABI rejection, and a mixed
encoded/native type whose stable codec stays identical while its native field
layout changes. That incompatible KEEP is rejected atomically. Earlier
three-artifact results remain archived separately. See `qualification/native-safety-ic.json` and its unchanged-source
build guard. This is not a throughput measurement or a replacement for RRT's
own callback/recovery/upgrade qualification. The typed runner follows the SDK's
generated multiple-result Candid signature; no Candid or SDK changes were needed.


## Native Chat high-load investigation: prepared-call ordering

The frozen native Chat at the original 3,000 sends/s/subnet load shows a large
workflow backlog with little transport work outstanding. Query-only inspection
at one unchanged IC timestamp recorded 298,783 admissions, 6,804 completions,
291,979 pending executions, and 636 instruction-budget yields over 764 scheduler
turns. All 64 controllers were armed. There were 914 incoming frames, 244 outgoing
frames and 32 physical calls, with no failed calls. `scheduler.ready` is a
published backlog estimate from eligible drivers; it is not a directly runnable
work-ticket count. The scheduler coalesces roughly five drivers per canister.

Independent code review found a real ordering difference. Motoko
`src/Engine.mo:881` selects one due wake, then an external reply, then an eligible
prepared call, and only then local ready work. The frozen Rust `run_one` selects
one due wake, then pops local ready work and returns, before considering prepared
native/coordinated call queues. Continuous local admissions can thus starve
launches even while physical permits are available. This is a port behavior issue,
not evidence that native retained memory inherently scales worse. Takt owns the
source-order restoration and regression, to be measured separately after the
unchanged baseline is preserved. The high-load runs are continuing with original
artifacts/settings; no code, scheduler knobs or drain windows were changed.

Snapshots are archived in `native-retained-results-2026-10-18/` as
`chat-native-high-live-{1,2}.json.gz` and `chat-motoko-high-live-1.json.gz`.
The diagnostic adapter uses the existing picjs query codec and performs no ticks,
updates or time changes. Samples taken at different workload stages are not a
throughput ratio. Full Rust callback/timer instruction accounting remains a
separate unimplemented observer; these phase/counter facts are not total counts.


## Completed native Fourcans baseline and measurement equivalence

Both full heavy runs pass exact business/drain/hash/certificate checks. Eight
cells finish 180,000 deliveries in 305 rounds (183.0s), at 983.61 deliveries/s
and 3,626,215,514,289 observed cycles. Sixteen finish in 269 rounds (161.4s), at
1,115.24/s and 3,414,881,087,513 cycles. The matched fresh Motoko controls finish
in 54/50 rounds. Native improves on earlier encoded RSX, but remains materially
slower than Motoko. The confirmed prepared-call priority divergence remains in
this immutable baseline; candidate runs must keep their own artifact/results.
The comparison and raw provenance are in
[the native report](rsx-native-comparison-2026-10-18.md).

The unchanged original Fourcans fourteen-case suite has seven passing cases.
Six failures concern missing rich inspection/visit history; the seventh is the
source 1M soft-budget case that also fails Motoko on PIC16. The separate 5M case
passes; no assertion or original budget was silently replaced. Offline-child
parent KEEP completes the business recovery before failing its rich-history
assertion. Full source API parity therefore remains unfinished even though
throughput correctness passes.

For behavioral audits, keep these boundaries explicit:

- Heavy JSON graphs, arguments, expected visits/actions/children, 30 arrivals of
  600ms and exactly one replica tick per loop are matched. Read-only stats and
  ingress-status reads add no ticks. Source scheduled waits remain 2s. No extra
  round gap was inserted to favor either runtime.
- Both schedulers compare IC performance counter zero with their soft whole-
  message budget. Entry, Candid and memory tracking can consume the same budget
  before useful work; equal limits do not imply equal useful work per message.
- Throughput runs leave tracing off. Rich-history failures do not establish a
  speed cause without profiles. Runtime fields/counters are not fabricated to
  match Motoko's RTS. Separate qualified Fourcans diagnostic artifacts cover
  complete Rust update/timer/callback entries; ordinary artifacts and Chat still
  report the instruction total as unavailable.
- Logical delivery rate excludes result/event frames and physical batch
  envelopes. Total observed cycles are not instructions. Full-drain throughput
  is distinct from offered/arrival-window throughput and sustainable capacity.
- Management memory observations happen after timing. RSX reserves one GiB of
  logical Wasm address space per canister; neither it nor subtraction from total
  allocation establishes live payload. Native and old encoded ports also differ
  in correctness fixes, so their comparison is not storage-only causality.


## Native Chat high-load baseline reached its original cap

The unchanged native artifact admitted 959,040 requests, then reached the source
420-round limit (139.860 simulated seconds) with 809,898 destination commits,
804,895 completed workflows and 154,145 workflows pending. Transport retained
112,786 queued items and 579 active calls. There were no recorded traps, failed
workflows, call failures, rejected admissions or ingress errors. The measured
arrival-window rate was 527.85 commits/s; the workload did not drain, so there is
no full-drain native throughput rate. Observed cycles were 102,056,503,362,944
over this longer, incomplete interval; they are not comparable as equal-work
efficiency to the completed Motoko run. No post-drain memory observation was
performed. Exact raw results, harness, final counter sums and provenance are in
[native high-load evidence](native-retained-results-2026-10-18/chat-100k-3000-receipt.json).

This frozen artifact retains the confirmed prepared-call ordering mismatch. The
separate Fourcans priority candidate restores source order but has mixed speed
results; full message instruction profiles now cover all update/timer/callback
entrypoints for that candidate. Those measurements are recorded in
[the instruction profile](instruction-profile/results-2026-10-18.md); they do
not retroactively supply instruction totals for this uninstrumented Chat run.

## Full heavy instruction attribution

The corrected fine profile completes the same 19,200 workflows, 594,000 visits,
180,000 deliveries and 27,600 blocks as its ordinary priority candidate. Complete
returning-message samples total 1,656,943,458,461 instructions with 8.287% probe
overhead versus the outer-only control; the probes also change rounds from 325
to 351 and batches from 5,812 to 6,412. Attribution therefore remains separate
from ordinary throughput. Disjoint exclusive costs are led by native Cell get
(10.82%), ownership release (8.28%), Map read sessions (8.02%), reclamation
(6.90%), ownership retain (6.29%), allocation (5.87%) and module get (5.08%).
Exclusive scheduler run is 2.56%; inclusive continuation/container totals must
not be called scheduler overhead. All successful callback tails close, final
durable queues and physical calls are empty, and traps/cleanup/overflow are zero.
The [full profile](instruction-profile/results-2026-10-18.md) links exact sources,
Wasm identity, raw counters, callback balances and probe-overhead controls.
