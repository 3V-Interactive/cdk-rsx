# IC review of the compute-reset experiments

Reviewed 2026-10-20 against SDK/RRT `8836ac6e3c45d3543022999fc39480d924d5a758`
and read-only IC source `ee8086a9773725fd1058832a9400297cf0990112`.
No production source, server, instance, build or test was changed for this review.
The measured server is binary SHA256
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`;
its correspondence to this local IC checkout remains user-reported, rather than
a reproduced binary build. Source findings below are therefore source-qualified.

## What the present measurement establishes

The [qualified ordinary Heavy16 comparison](../2026-10-20-motoko-current/README.md)
reports RSX 386.486B complete instructions, including 69.844B heap-page charges;
the remaining 316.643B includes Wasm execution, system API instruction charges,
copying, allocation and other runtime work. It is not a pure CPU measurement.
`reactor_turn` accounts for 313.474B total / 284.749B remaining instructions.
This is a strong place to investigate, but the trace cannot attribute that work
to Store, graph ownership, workflow logic or codecs individually.

The subsequent [existing-feature profile audit](profile-review.md) passes exact
work/trace/delta checks. It places 208.327B primary instructions in WorkflowStep
bodies and 53.534B in WorkflowCompletion, while all operation entry+exit spans
total 9.152B. This narrows the next investigation to work inside those bodies,
with the measurement limits and complete-versus-primary distinction retained.

Use the unchanged qualified `af2eb51d` RSX artifact as control. Selection is on
the matched ordinary 16-canister workload: 19,200 workflows, 594,000 visits,
202,800 attempts, 180,000 deliveries, 360,000 accepted frames, 27,600 blocks,
final publication and the ordinary maintenance tail. Keep the timer scheduler,
500M cooperative cutoff and normal DTS settings. A focused probe can screen a
design; it cannot qualify Heavy16 performance or behavior.

## KEEP permits a lean heap, with an explicit retained contract

The [IC execution-state constructor](/srv/shared/ic/rs/execution_environment/src/hypervisor.rs:243)
creates the new module's execution state and then substitutes only saved
`wasm_memory` and `stable_memory` when KEEP is requested. Old Wasm globals and
function tables are not carried forward. The [upgrade path](/srv/shared/ic/rs/execution_environment/src/execution/upgrade.rs:286)
deactivates the global timer and runs the new start/post-upgrade entrypoints.
KEEP validates the orthogonal-persistence marker, not application memory ABI.

The current [SDK startup contract](../../../ver1/tools/wasm-retain/README.md)
adds stricter behavior: check the bootstrap before any Rust call, clear
`[0, 2 MiB)`, replay initialized data, then recover the allocator. The
[allocator recovery](../../../ver1/crates/cdk-rsx-store/src/memory/page_pool.rs:542)
releases every old Runtime-owned run. Saved Store/control runs survive. Retaining
the old bytes does not make ordinary `Vec` or `BTreeMap` allocated from the
current RuntimeAllocator persistent.

A closed native arena is a worthwhile experiment if it obeys these constraints:

1. A fixed bootstrap identifies the installed root, allocator geometry, physical
   format and accepted compiled contract before reset or typed dereference.
   Missing/incompatible installation traps; reopening never silently initializes.
2. Persistent roots, container allocations and their free metadata use retained
   allocation authority that startup does not reclaim. Transient arguments,
   replies, services, futures and callback state use a disjoint lifetime/domain.
   Containers must keep allocating and freeing in their original domain even
   when dropped or grown outside the initial allocation scope.
3. Guest pointers are linear-memory offsets; a relocated host mapping does not
   invalidate them. They must still designate initialized, aligned live storage
   outside replayed statics, stack, bootstrap and transient runs. The existing
   [platform backing](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs:36)
   uses the same offset property for retained Store windows.
4. Persist no vtables, function pointers, futures, runtime `Rc` services,
   execution-local references or borrow guards. Rebuild service bindings and
   scheduler drivers once after root validation/conversion. Restore timers from
   durable pending work; reset pump flags alone are not evidence of no work.
5. Native `Vec`/`BTreeMap` internals have no frozen cross-build Rust ABI.
   Exact-artifact KEEP can test the architecture with that limitation recorded.
   Matching an outer record's size/alignment is not a complete layout contract.
   A merge needs an explicitly accepted physical representation and a checked
   source-to-target root conversion; incompatible images reject before access.

This does not require preserving the current per-object metadata design. A
closed arena can replace it, provided module opacity, supported sharing/moves,
bounded reclamation, safe explicit upgrades and allocation lifetimes survive.
An experiment that initially omits dynamic detach or conversion must label
those omissions, rather than claim that exact-binary KEEP establishes them.

## Traps and asynchronous boundaries

IC update rollback covers heap and stable mutations throughout one execution,
including earlier successful Store scopes. It does not roll back earlier
messages or undo an already dispatched remote effect. A returned business error
does not itself request rollback: reject before mutation or trap on a failed
persistent operation. Store needs no local undo journal.

The [IC response algorithm](/srv/shared/ic/rs/execution_environment/src/execution/response.rs:48)
keeps the pre-callback canister, discards a trapping callback's changes, then
runs cleanup. The [SDK call implementation](../../../ver1/crates/cdk-rsx/src/call.rs:829)
depends on this when transferring its callback-state `Arc` to the IC; callback
and cleanup each operate on the pre-callback ownership state after rollback.
Neither native `Drop` nor a borrow flag should be expected to run during a trap.

Keep a capability/borrow local to one synchronous scope. No retained slice,
`&mut` root, Store guard or pointer-backed view crosses await/call submission.
The current [SDK gate](../../../ver1/crates/cdk-rsx/src/wasm.rs:146)
rejects call submission while Store is open and upgrades while callbacks/tasks
remain. Preserve equivalent gates in replacements. A workflow deadline cannot
cancel an IC callback or release the physical transport slot. An exact saved
request and unresolved address retain their identity across retry and upgrade.

## Attribution without rebuilding the replica

| Mechanism | Available evidence / useful next action | Limit |
| --- | --- | --- |
| Existing native memory trace | Keep ordinary whole-entry totals and charged 64 KiB heap regions as the selection metric. | Entry method or callback-table index only; no internal Rust function call tree. |
| Existing `instruction-profile` feature | First diagnostic: operation root entry/body/exit plus WorkflowCommand, SchedulerReconcile, ControllerTurn, frame/ACK storage and Wire encode/decode. | Metered spans include observer overhead and any charges within them; nested spans overlap. Diagnostic scheduling can change. |
| Fixed-array Store counters | Add diagnostic counts for descriptor/cache hit/miss, block/private-slot admission, direct window, revision publication, reference delta, disposal finalization and allocation/free, indexed by current coarse phase. | Counts expose multiplicity, not cost; do not infer instructions from counts alone. |
| Sampled coarse Store timers | After counts identify repetition, time one expensive helper/phase or one in N invocations with `performance_counter(0)`. | Every counter syscall costs 200 instructions in this source, before observer instructions and extra page touches; avoid timing every tiny accessor. |
| Host `perf`/pprof | Can locate host CPU spent in Wasmtime, faults/copies or replica code if needed. | Wall time samples do not equal metered instructions. Current embedder disables Wasm address maps and configures no profiling strategy; internal guest Rust symbols are not an existing server capability. |
| Function instrumentation | A later diagnostic transform can inject selected function-entry counts or sampled metered spans into the existing artifact tooling. | Inlining obscures original Rust functions; broad function timers are expensive and change code shape. Not the first experiment. |

The existing [Reactor profiler](../../../rrt/crates/cdk-rsx-reactor/src/profile.rs)
already provides the second row, and the
[host snapshot helper](../../../rrt/bench/chat-rsx/bench/instruction-profile.mjs)
reads before/after queries without advancing rounds. Prefer this reuse to a new
profiler framework. Use one diagnostic artifact on the common base to separate
Store root entry/finalization from workflow body work before interpreting lane
speedups as causal ownership or access improvements.

The current [benchmark host](../../../rrt/bench/fourcans-rsx/bench/benchmark.mjs:330)
takes its final `instructionProfile` snapshot before `measureMaintenanceTail`.
These spans cover primary load/drain only and align with
`nativeMemoryTrace.primary`; complete native totals additionally contain the
tail. Intervening inspection/profile calls are read-only and assert unchanged
IC time. Label this window explicitly. A normal scoped operation makes six
counter syscalls (1,200 direct instructions plus observer work), while a phase
makes two. The memory tracker subtracts charges from the same instruction
global read by the counter, so spans include page charges incurred inside them.
An entry-wide page total cannot be subtracted from a single phase. Counter
updates also occur outside the measured spans, leaving observer work in the
unlabelled remainder.

Store counters should be transient fixed-width cells, compile away in ordinary
builds, use no dynamic maps/strings and export once through an existing diagnostic
snapshot. Avoid adding per-call Wire events, logging or stable writes. Count
root scopes, not merely low-level calls, so batching changes remain visible.
Keep an explicit unlabelled remainder and do not add inclusive parent/child
spans. A simple observer-on/off short matched run can bound disturbance; final
selection must use the ordinary artifact.

Source anchors: the [native tracer](/srv/shared/ic/rs/embedders/src/wasm_executor.rs:514)
records only entry data;
[trace_execution](/srv/shared/ic/rs/config/src/embedders.rs:232)
logs slice instructions/duration; the
[Wasmtime configuration](/srv/shared/ic/rs/embedders/src/wasm_utils/validation.rs:1745)
disables address maps; the
[syscall costs](/srv/shared/ic/rs/embedders/src/wasmtime_embedder/system_api_complexity.rs:76)
and [linker](/srv/shared/ic/rs/embedders/src/wasmtime_embedder/linker.rs:860)
charge `performance_counter` directly. Heap charges in the qualified trace are
already included; stable-memory/syscall charges do not disappear when its heap
component is subtracted. OS pages, 64 KiB Wasm growth pages and metered tracking
regions are distinct units.

## Screening and merge decisions

| Lane | Useful experiment | Required before merge |
| --- | --- | --- |
| Scoped native access | Admit a block/owner once and use typed access while the capability excludes reuse or incompatible mutation. | Prove scoped aliasing, bounds, liveness/incarnation and cache invalidation; trap rollback and actual wasm64 lifecycle; same APIs, sharing and ownership semantics. |
| Coarse graph ownership | Replace per-field ref traffic with a module/arena boundary or batched edge change while preserving logical ownership. | Shared aliases, moves, final detach, stale transient handles, cycles where supported and bounded retirement/reopen must remain safe. No live-data eviction or hidden unbounded debt. |
| Workflow scheduling | Reduce repeated readiness/reconciliation/typed-root scopes and batch logically adjacent work. | Preserve fairness, order, timeout/admission clocks, callback accounting and durable identity; restore timer/work state after upgrade; retain budget checks and complete tail accounting. |
| Minimal typed runtime | Closed root-owned retained arena, rebuilt transient services, exact-artifact KEEP first. | Replace the omitted guarantees with an explicit compiled physical contract/root upgrade, allocator isolation, module opacity, bounded cleanup and real rollback/KEEP/quiescence tests. |

For a promising candidate, run focused native safety/behavior tests, a small
populated application screen, actual wasm64 trap/KEEP/callback tests, then the
canonical ordinary Heavy16 run. A populated-app regression is a documented
tradeoff, not alone a veto over a real Heavy16 instruction reduction. Compare
all complete instructions, page charges, throughput, latency, logical memory and
completed work. Equal successful counters alone do not establish ordering,
recovery, retries or arbitrary-input behavior.

Report experimental omissions separately from measurements and from merge
qualification. Reuse unchanged control/source/build evidence; no replica rebuild
is needed for the first attribution pass.

## Scheduler candidate source review

Read-only review of the scheduler lane's revised uncommitted `cdk-rsx-takt`
patch on `8836ac6e` (Engine-owned indexes, rather than a Runtime identity cache).
Reviewed Takt+Fourcans wiring diff SHA256
`04451a0ee99c9b4581032fc54b192bcfb4f67c1f4e086fe934b71b27062fbc25`;
new `indexes.rs` SHA256
`dae5967e7f2c56a145b52cd10868890af616242593c6c368e92a3bb2adee3c93`.
This replaces persisted ready/call queues and the wake map with transient
`VecDeque`/`BTreeMap` indexes over saved phases, requests and wake keys.

No IC lifecycle blocker found in that source. Generated `driver::start` already
calls recover before registering readiness; recover installs an empty index
before updating nodes; ordinary queue initialization precedes its saved queued
flag change. `run_due` still prioritizes due wakes over addressed completion.
Each Engine owns one `OnceCell<RefCell<Indexes>>`, avoiding identity lookup on
the hot path and releasing the queues with that service instance. Source and
target Engines sharing a Runtime keep independent queues without namespace
collisions. Preserve the existing startup-only single service binding for each
concrete memory: two independently bound Engines over the same saved handle
would otherwise maintain divergent queues.

Reviewed new native test sources for source+target engines sharing one Runtime
after a typed transition, cold receive cancelling its wake before readiness, and
rebound prepared-lane FIFO without preparing twice. Test execution belongs to
the implementation lane. Actual Wasm trap after a queue pop remains required:
IC rollback restores transient queues too, whereas a native test restoring
only Store bytes does not. This is a provisional source review, not behavior,
upgrade or performance qualification.

The lifecycle probe subsequently identified a recovery gap in the existing
implementation: a fired timed wait can be saved as `Waiting` with no wake and
its continuation queued. Both explicit recovery and a reconstructed index must
restore that continuation. The scheduler lane is adding this case separately;
successful ordinary runs without upgrades do not test it.

## Other lane source screening

NativeTable working source: tracked Store/Takt diff SHA256
`cc33e827fdd73d0eb4900fde7be1b42d59ac60cea7ca2f780aed042c1462f332`,
new `native_table.rs`
`d9eeef7c45c29a7cbd2c0e3fd2135f50a2ad922d4cf71288a4cd736be895f5d6`.
No blocker found in first source review: native lowering, allocation and reference
changes precede the root/arena loan; directory and chunk mutable loans are
sequential; operation-local offsets survive directory growth; maximum numeric
keys remain representable; the native contract includes the complete slot graph.
Requested focused directory-growth/chunk-free/reuse with owning values and
actual wasm64 rollback/growth evidence. Combined region adoption must select
the destination lifetime before lowering dynamic values.

Region working source: tracked Store/Collections/Takt diff SHA256
`a7bbd5449766c2ad312c7c66b53f9e307596573d51ee3a58299e48b616192ff0`,
new `regions.rs`
`12edceebdd9f90677c9bc069176d236183290faa4d3cdcf0fa6f09e630fd04ab`.
External graph leaves store the effective region identity; members have no graph
edges/incoming pins, so detachment can clear membership before normal bounded
retirement without running internal-edge releases. Native origin reuse additionally
requires the same destination lifetime. The existing convention explicitly
permits delayed descendant revocation: active member bytes can remain readable
before sweep, but retirement must reject new external pins and stale incarnations
must never redirect to a reused region. Requested before-/partial-sweep tests.

The closed-region Takt experiment rejects input/error owning handles from other
regions or independent resources. This is a generic-payload limitation beyond
the Heavy16 DTO workload, and must remain an explicit experimental omission until
the authoring contract or implementation handles those supported lifetimes.
These are source screenings of evolving patches; native execution, final frozen
source review and actual IC/performance qualification belong to later gates.

Minimal runtime source screening: `retained.rs` SHA256
`3a88061f9a1484ac3011aafc140234ee97ffc7d2e2a135746db135146f3d046a`,
`srrt-store/src/lib.rs`
`7a0abc59ce12cf4326c3a24d688ad29b1f59366e4b5f5b26d1b23d3fb97ea977`,
transformer diff `14a118a23f3bfcca1556a37e312e1019b089199ff7c9387531be91ea7f48a4fe`.
The raw-artifact digest guard precedes reset/Rust calls. The Heap control and
module directory are in the protected bootstrap page, and all backing runs use
Store ownership, so normal runtime recovery does not reclaim them. All allocations
use that retained heap; inaccessible old transient service/callback allocations
leak across KEEP. This is an explicit exact-raw-artifact/full-drain experiment,
not a versioned root-upgrade implementation or bounded upgrade-memory solution.

Review found a directory aliasing bug where an initializer could recursively
construct a module while an outer mutable Slot reference remained live. The
lane fixed it with an allocation-free constructor guard and copied directory
records, leaving no directory reference across user initialization. Remaining
actual-Wasm gates were subsequently exercised by the separate
[arena probe and Fourcans reports](minimal-review.md): same-artifact KEEP,
append/allocation/free/reuse, changed-raw-artifact rejection, pending-work rejection
and late update-trap rollback pass. These reports do not claim a distinct callback
trap test or a general typed changed-layout conversion.

## Completed gates and final measurement interpretation

The [strengthened scheduler gate](scheduler-review.md) passes actual IC due-wake
and ready-pop rollback, immediate retry before reconstruction, fired-continuation
KEEP recovery, preservation of a future deadline and restoration of its timer.
Fixture source `92b6d2f8` has the same Takt runtime as qualified Heavy16 source
`05e7991e`; the implementation and corrected fixture are integrated in `e4883a4f`.
The first fixture's pump interleaving and an initial strengthened-script work-item
assertion are preserved as test failures, not runtime qualification results.

The [completion review](completion-review.md) subsequently passes complete
Heavy16 plus an actual-IC mapper-trap/immediate-replay and unresolved-identity
KEEP/late-reply gate. It saves another 6.07% from the qualified scheduler, giving
312.052B instructions, 19.26% below original af2. The source change is the
authenticated synchronous completion boundary; it preserves mailbox visibility
during the mapper and the original unresolved address/request across timeout.

The isolated [region run](region-review.md) saves 3.15% complete instructions with
worse observed latency, but keeps its explicit unbounded allocation-history and
closed owning-payload limitations. It is not selected for general Engine use.
The [closed native root](minimal-review.md) completes the matched workload in
121.861B instructions, 15.81% below current Motoko, while taking 51 versus 47
rounds. It establishes that the old measured compute gap is not an unavoidable
cost of Rust or KEEP. This whole-runtime rewrite does not isolate ownership,
accessor or codec costs, and does not solve its deliberately omitted general
upgrade/lifetime guarantees.

Source `ee8086a9` explains the precise heap charges used in all these audits.
[Deterministic tracker marking](/srv/shared/ic/rs/memory_tracker/src/deterministic.rs:333)
expands the first accessed or dirtied 64 KiB region into its constituent OS pages,
then subtracts `num_os_pages * page_overhead` from the instruction counter.
[Application subnet overhead](/srv/shared/ic/rs/config/src/subnet_config.rs:142)
is 5,000 per OS page. On this Linux configuration, sixteen 4 KiB pages produce
80,000 for first access and another 80,000 for first dirtying. The per-execution
bitmaps suppress repeated charges for the same category. This is per tracked
region per entry, not per byte or every load/store. The
[trace calculation](/srv/shared/ic/rs/embedders/src/wasmtime_embedder.rs:1069)
reconstructs those charges, and the
[finished-entry tracer](/srv/shared/ic/rs/embedders/src/wasm_executor.rs:575)
reports instructions already including them. They must not be added a second
time or interpreted as a separate cycle debit.

The source-qualified KEEP mechanism remains the same: only saved memories replace
the newly constructed execution state's memories; new globals/tables and startup
still apply, and upgrade deactivates the global timer. The raw-artifact guard,
allocator bootstrap protection, rebuilt services and restored drivers are therefore
application/runtime responsibilities. An exact-artifact success is evidence for
that accepted contract, not an ABI promise for changed native Rust layouts.

The later typed foundation replaces that experimental exact-artifact limitation
with closed compiled admission and explicit module/root conversion. Its current
[integration review](minimal2-integration-ic-review.md) separates changed-Wasm
conversion, full-app KEEP, real awaited callback recovery and matched Heavy16
evidence. The 147.933B/51-round typed result remains 2.204% above frozen Motoko;
the earlier 121.861B result belongs to the different, restricted foundation.

## Timer dispatch, failure isolation and rounds

The frozen Motoko `4b161464` control **also uses self-calls**. Its audited trace
has 487 global timers, 3,625 `__motoko_async_helper` updates and 5,950 reply
callbacks, compared with typed Rust `84f8084c`'s 492 global timers, 856
`timer_executor` updates and 856 timer reply callbacks. Motoko's global timers
consume only 0.485B instructions; its async helpers consume 82.098B. Rust's
timer-executor entries consume 68.367B, including the actual workflow/scheduler
work. These entry totals do not isolate dispatch overhead. The Rust global
timer and its reply entries together consume 0.952B; that is not a predicted
direct-mode saving, since a direct entry must still execute and track its work.
Exact figures are in the existing controlled `summary.json` and typed Heavy16
audit, rather than a new trace packet.

The [frozen Scheduler](../../../rrt/tmp/perf-round11/motoko-current/source/reactor/src/Scheduler.mo:241)
registers `() -> async ()` jobs. The compiler's
[`@timer_helper`](/srv/shared/code/motoko_experiments/motoko_sha/src/prelude/internals.mo:520)
is itself async and invokes the expired jobs asynchronously;
[async lowering](/srv/shared/code/motoko_experiments/motoko_sha/src/ir_passes/async.ml:292)
turns ordinary async bodies into self-calls. Both compiler files are byte-equal
to Git `9f6ebeedc`, the installed control compiler revision, and absent from its
recorded dirty-source list. Their SHA256s are respectively
`69401d3d2c95913f55a29ea570215d484fc6a21fea135858eb2a8c6204d5ca47`
and `f18ace9ec6a9a8973065477eafacf665be5fac399894af879a7f7ab24a50d683`.
The runtime trace independently establishes that these self-calls occurred.

The SDK's [self-call boundary](../../../ver1/crates/cdk-rsx-timers/src/global_timer.rs:142)
exists to isolate traps. Dispatch commits the timer pop, repeat rescheduling and
call ownership before the [future executes](../../../ver1/crates/cdk-rsx-timers/src/timer_executor.rs:95)
in a new update. Its reply/reject callback releases the dispatch counters,
requeues transient rejection or removes a terminal one-shot; a distinct cleanup
handles a trapping response callback. Each call also pays call/response cycle
fees; those fixed fees are not instruction counts.

Direct global-timer execution is allowed by the IC, but is not equivalent for
arbitrary futures. The IC [deactivates the timer before entering Wasm](/srv/shared/ic/rs/execution_environment/src/execution/call_or_task.rs:422),
as specified by the [system interface](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#global-timer).
If the initial poll traps, heap/queue edits and a rearm performed in that same
invocation roll back, while the physical timer remains inactive. A system task
[has no response recipient](/srv/shared/ic/rs/execution_environment/src/execution/common.rs:92);
`call_on_cleanup` does not install a cleanup for the system task itself. Thus
"rearm first" does not provide equivalent failure isolation. Replacing the
boundary requires a separately established recovery mechanism, not assuming
application code cannot trap. The qualified awaited-callback fixture does not
test this distinct initial-timer-poll failure.

There is also no one-call/one-round correspondence. The pinned scheduler
[inducts local messages between inner iterations](/srv/shared/ic/rs/execution_environment/src/scheduler.rs:615),
including [self-calls](/srv/shared/ic/rs/execution_environment/src/scheduler.rs:991),
so a request and its callbacks can progress within one replica round while
resources permit. A rearmed global timer is considered at a later round's timer
selection. The 47-versus-51-round difference needs a concrete readiness, budget
or batching explanation; these call counts alone do not establish one. No
direct mode or weaker trap-recovery contract is proposed by this review.

The bounded first-wake follow-up finds a concrete source-level scheduling
mechanism, without claiming the whole round gap is explained. Both timer APIs
schedule zero delay at `now`, and IC eligibility is `now >= deadline`. However,
the IC's [method rotation](/srv/shared/ic/rs/execution_environment/src/scheduler.rs:1995)
chooses among GlobalTimer, Heartbeat and Message only at round start. If Message
is next and input exists, that round skips the eligible timer; the next timer
selection occurs in a later round. Its [initial phase](/srv/shared/ic/rs/replicated_state/src/canister_state/execution_state.rs:272)
is GlobalTimer. In the observed `84f` control, Rust driver registration
conservatively invokes the wake even for empty drivers; the initial refresh can
cancel the logical registration while the then-current SDK `clear_timer` leaves
its stale heap head and physical timer for dispatch.
Motoko bind instead samples through `arm`, arming immediate work only when
ready. Thus setup can change the timer/message phase before measured arrivals.
The measured traces show first start at round1 in both, first global timer at
round2 in Motoko and round3 in typed Rust. Setup timers and the initial replica
rotation field are not archived, so the causal phase connection remains a
source-derived hypothesis pending focused evidence. The authorized SDK
cancellation experiment preserves self-call trap isolation and reconciles the
physical timer after pruning canceled heap heads.

The [current ingress-page analysis](minimal2-start-page-review.md) also separates
an observed 2.88B static-placement saving from the net 2.56608B ingress page-fee
change. Exact static addresses are artifact-specific; pages33/34 have no saved
object map. The natural 1304-byte RuntimeHeap is source-qualified and actual-IC
qualified, but its selected parent already co-locates hot SDK/allocator statics,
and the two complete runs are instruction-identical.

Direct-completion `f8f4ab0b` replaces detached row cloning with private short
edits, preserving authenticated mailbox order, original mapper visibility and
fresh reply fencing. Review found a concrete error-path ownership issue: a
closure-owned fresh reply could drop application data under State/Nodes loans
when the history loan failed. Follow-up `d2ea2429` keeps that owner in an outer
Option and takes it only after all loans succeed. The actual held-history-loan
regression verifies the failing path drops once after Nodes can be borrowed.
Native pure-size and mapper reentry tests preserve original-node visibility and
reject an outer reply after reentrant positive resolution. The fresh actual-IC
callback [packet](../2026-10-20-minimal-upgrades/direct-completion/evidence/callback/receipt.json)
(`a901c77e`, source `f0f745c8`) repeats all eleven gates and four
awaited trap logs. Independently compared 677-input maps differ from the ordinary
artifact only in the callback fixture's SharedSlice source-policy correction;
all output hashes match. The unchanged collector's old 668f scope label is
explicitly annotated; dynamic result/manifest identity binds this new artifact.

SDK timer cancellation `8a2931af` prunes only invalid heap heads and reconciles
the exact physical deadline, including later deadlines or zero. It preserves
timer ordering, dispatch limits, self-call trap isolation and retry/cleanup
ownership. The heap loan now ends before dispatch/error release; capture Drop
runs outside both tables, and noninitializing probes preserve teardown. Actual
`35b233aa` timer fixture/source `706d8a6c`
[receipt](../../../rrt/tmp/perf-round12/timer-cancellation/actual-timer3/actual-ic.json)
passes five gates: physical earliest/
last cancellation, reentrant cancellation, no empty global timer over 180s and
eight ticks, live once/repeated/serial native calls surviving cancellation and
rejected KEEP until one completion/drop, and terminal one-shot trap cleanup.
The final script-only [collector evidence](../../../rrt/tmp/perf-round12/timer-cancellation/actual-timer3/timer-trap-logs.json)
saves exactly one intended trap through
timer_trap_probe→timer_executor→poll_all plus one code 5 rejection echo; successful
Drop counters alone are not used to prove that branch. Existing eleven awaited
callback gates and four corresponding trap logs separately pass. These focused
checks do not establish the initial setup rotation field or a performance win;
the ordinary matched run remains its performance authority.
