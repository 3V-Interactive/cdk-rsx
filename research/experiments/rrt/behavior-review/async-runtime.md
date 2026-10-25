# Async execution boundaries: RSX and Motoko

2026-10-18. **Read-only source review; no builds, tests or measurements run.**
This report identifies execution boundaries and possible budget/fairness/error
mismatches. It does not rank runtime costs. References use these roots:

- **SDK**: `/srv/shared/code/icrustmem/ver1/crates/`.
- **RRT**: `/srv/shared/code/icrustmem/rrt/crates/`.
- **MO**: `/srv/shared/code/motoko_experiments/motoko_sha/src/`.
- **CORE**: `/srv/shared/code/motoko-core/src/`.
- **REACTOR**: `/srv/shared/code/reactor/src/`.
- **IC**: `/srv/shared/ic/rs/` (local implementation, not a claim that every
  source line is identical to the pinned PocketIC executable).

## Main conclusion

Rust `spawn_migratory` and `spawn_protected` enqueue futures for polling in the
current execution. They do **not** create an IC message or reset its instruction
counter. The executor drains those queues after the endpoint/callback closure
returns. Reactor's synchronous scheduler budget therefore does not bound all
work performed later in the same execution: first polls of queued transport or
handler futures, and their callback continuations, can fall outside its measured
turn. The IC still meters that work.

Motoko's `async*` is local continuation composition; an ordinary local `async`
body is lowered to an actual self-call. Its default timer implementation also
introduces async self-calls. The code therefore supports neither “Motoko runs all
timer work directly in global_timer” nor “Rust spawn gives every task a fresh
message budget.” Whole-entry observations are needed before attributing costs.

## One-shot zero-delay wake in RSX

1. `RRT/cdk-rsx-reactor/src/ic.rs:107–116` coalesces wake requests and installs
   one `set_timer(Duration::ZERO, future)`. This only registers a future and arms
   the IC timer; it does not execute `pump` inline. Timer registration is at
   `SDK/cdk-rsx-timers/src/lib.rs:66–77`, and arming at
   `SDK/cdk-rsx-timers/src/state.rs:96–115`.
2. The IC invokes exported `canister_global_timer` in a new execution
   (`SDK/cdk-rsx-timers/src/global_timer.rs:29–79`). It selects due timers and
   issues a self-call to `<cdk-rsx internal> timer_executor`, passing an eight-byte
   timer ID (`141–188`). This call exists to isolate timer-body traps from timer
   bookkeeping; it is not a call to the application endpoint and does not use a
   Candid request envelope.
3. The internal timer endpoint verifies the caller, extracts the ID, removes
   the one-shot task and queues a protected executor future
   (`SDK/cdk-rsx-timers/src/timer_executor.rs:28–80`). The executor's enclosing
   context subsequently polls it, so `pump` begins in **this timer_executor
   execution**, not in global_timer.
4. `pump` runs the first synchronous scheduler turn locally. If more ready work
   remains, it awaits a guarded self-call to `reactor_turn`
   (`RRT/cdk-rsx-reactor/src/ic.rs:160–176`). Each successfully dispatched
   continuation endpoint is a separate IC execution. The originating pump resumes
   in the ordinary Call reply/reject callback and decides whether to request
   another turn. There is one serial continuation owner, not an independently
   spawned controller per turn.
5. When the timer future completes, timer_executor replies. Its original timer
   self-call eventually enters `timer_scope_callback` to release bookkeeping
   (`SDK/cdk-rsx-timers/src/global_timer.rs:233–284`). Failed callback cleanup
   uses a different callback at `310–337`.

For a successful isolated one-shot wake that completes its pump without a
continuation, this source path contains **one outgoing internal timer self-call**
and its later response callback, in addition to global_timer. This is a
source-inferred path count, not a measurement. Timer coalescing, cancellations,
rejections, outstanding callbacks and further ready work change observed totals.

## What Rust future polling actually does

`SDK/cdk-rsx-executor/src/machinery.rs:100–108` executes the entry closure and
then `poll_all`; callback entry does the same at `137–146`. `poll_all` at
`225–274` repeatedly drains ready tasks until no eligible wakeup remains. It has
no instruction-budget argument or performance-counter check.

- `spawn_migratory` stores a boxed future and appends its task ID to the migratory
  queue (`389–412`). Its logical executor context is unbound; it can resume in an
  eligible update/callback execution that wakes it.
- `spawn_protected` attaches the task to the current method and queues it
  (`419–448`). It is polled only in that method's executor context and is cancelled
  when that context has no live handles (`284–307`). SDK `spawn` additionally
  panics if an unfinished protected task outlives its method, whereas `spawn_weak`
  allows cancellation (`SDK/cdk-rsx/src/futures.rs:91–140`).
- A Pending poll is not by itself a message boundary. An IC call becomes a real
  outgoing message only when CallFuture is polled and `call_perform` succeeds
  (`SDK/cdk-rsx/src/call.rs:887–947`). A future that self-wakes can be polled again
  in the same `poll_all` loop.
- Protected wakeups for the current method are drained before migratory wakeups
  (`machinery.rs:232–245`). This queue order is independent of Reactor's
  Control/Interactive/Background/Maintenance fairness. It is not evidence that
  current well-behaved futures starve, but arbitrary self-waking/long-running
  futures do not inherit Reactor fairness or cooperative limits automatically.
- Synchronous endpoint macros decode, call the function and construct its reply
  inside the context closure; async endpoint macros enqueue their body there
  (`SDK/cdk-rsx-macros/src/export.rs:255–334`). In both cases, the exported
  function returns only after the executor epilogue has run.

### Concrete budget and profiling boundary

Reactor checks absolute Counter0 before selecting/performing another driver step
(`RRT/cdk-rsx-reactor/src/scheduler.rs:354–375`). Its `ControllerTurn` diagnostic
span encloses `scheduler.run` (`src/ic.rs:148–155`). Neither includes the whole
enclosing IC entry automatically.

The transport send step prepares an exchange and queues a migratory future
(`src/ic.rs:239–269`). Its Candid packet construction/encoding at `249–257` happens
when that future is first polled **after** the synchronous scheduler returns.
Similarly Takt queues native calls and arbitrary handler futures at
`RRT/cdk-rsx-takt/src/driver.rs:132–174`. Handler initial polls can execute user
code at `172`, after its launch was counted as one scheduler step.

Thus a turn can stop at its soft budget, then spend additional instructions on
already-admitted launches, their encoding and executor bookkeeping. It may even
queue its `reactor_turn` continuation before those migratory tasks are drained.
Callback permits bound outstanding work counts; they do not bound instructions
per future poll. One synchronous step can also exceed the soft budget because
the checks occur between steps, which is true of the source scheduler too.

**Actionable risk, high confidence about the boundary, unmeasured magnitude:**
do not treat the scheduler budget as a hard endpoint limit or the ControllerTurn
span as total endpoint work. Qualify a bounded amount of first-poll work per turn
and leave headroom, or execute/admit that synchronous launch work where the same
budget can account for it. Do not add an unbounded second scheduler or silently
change task/remote-effect identity. Any executor-level yield requires a real
future wake owner and must preserve method/callback lifetime; simply exiting
`poll_all` can leave tasks with no next execution to poll them.

## Call reply, rejection and trap cleanup

The normal SDK call path registers one common reply/reject callback and one
cleanup callback (`SDK/cdk-rsx/src/call.rs:828–837`). The callback at `987–1023`
copies the response or rejection, marks the future complete and wakes its task
inside the originating method's executor context. That context then drains
eligible tasks. Decoding performed after `.await`, saved-result publication,
lease release and subsequent ready polls are charged to this callback execution.

If a callback traps, its changes roll back and the IC invokes cleanup. The
cleanup at `1035–1082` enters trap-recovery context, drops the waker, cancels
protected tasks and the originating task. Trap-recovery context at
`machinery.rs:149–157` does **not** call `poll_all`. This is disposal, not an
ordinary successful continuation. Source code explicitly accounts for rollback
before cleanup (`call.rs:824–827,1051–1052`). Timer callback cleanup has the same
separate role (`timers/src/global_timer.rs:317–337`).

**Error-isolation difference to keep explicit:** Rust spawning does not isolate
the first poll's trap from the spawning endpoint/timer execution. A trap in a
queued future's initial poll can roll back earlier work in that same execution.
Motoko ordinary `async` body execution is a later self-call, so its synchronous
prefix is isolated by that boundary. This is not a claim of a current trap in
the benchmark; bounded nontrapping scheduler work remains a required contract.
Removing timer/self-call boundaries must preserve their failure isolation and
rearming behavior, not just their successful path.

Store borrows do not cross the send: `SDK/cdk-rsx/src/call.rs:800–801` checks
`assert_store_released`, implemented at `wasm.rs:134–137`. The generated
pre-upgrade guard also requires callback and executor drainage
(`wasm.rs:140–147`; `executor/src/lib.rs:55–60`). Futures and timer registrations
are transient; their existence does not provide durable workflow recovery.

## Motoko timer and async lowering

`CORE/Timer.mo:46–47` calls the primitive timer implementation. The compiler's
default global timer body invokes `@timer_helper`
(`MO/lowering/desugar.ml:948–955`). The helper itself is ordinary `async`
(`MO/prelude/internals.mo:520`); it gathers at most ten jobs, updates/rearms the
timer, then invokes each ordinary-async job (`527–573,606–609`).

This is backed by lowering/code generation rather than inferred from syntax
alone:

- Ordinary `CPSAsync(Fut)` becomes `selfcallE`
  (`MO/ir_passes/async.ml:292–313`). `CPSAsync(Cmp)`, corresponding to `async*`,
  becomes a local continuation function (`315–326`). `await*` applies the
  computation locally (`286–289`); it does not force a message break.
- `SelfCallE` compiles to `ic_self_call`
  (`MO/codegen/compile.ml:13512–13536`), which uses `call_new`, callback
  continuations, `call_on_cleanup`, argument serialization and `call_perform`
  (`10334–10406`). The compiler-owned async endpoint authenticates self and runs
  the saved closure (`10453–10481`).
- Async lowering precedes the listed tail-call optimization
  (`MO/pipeline/pipeline.ml:808–819`). No claim is made here about measured final
  artifact callback counts or optimizer cost.

Consequently a normal isolated Motoko default timer path has a helper async
self-call and a job async self-call before the job's body. This is a
**source-inferred boundary count**, not an observed runtime trace. In Reactor,
the timer job uses `await* pump()` (`REACTOR/Scheduler.mo:250–254`), so pump itself
does not add an ordinary-async message boundary. Its next full turn explicitly
uses `await async { ... }` (`327–344`), providing a real self-call much like RSX's
`reactor_turn` continuation.

Motoko scheduler launch work returns to the outer scheduler loop after a
`#Launch`/prepared launch (`Scheduler.mo:288–320`), while Rust may batch the same
driver for up to 32 steps (`scheduler.rs:369–380`). More specifically, Motoko
transport's `exchange` is ordinary async (`REACTOR/Transport.mo:377–421`), so its
encoding/send prefix is in that later execution. Its response processing is
also outside the scheduler turn. **Neither language's scheduler budget covers
all later callback work.** The distinction is which work shares a message and
how many launches are admitted before it runs.

There is also an enqueue-order difference: a full Rust pump can submit its
`reactor_turn` self-call before the executor first polls the queued outbound
exchange futures. The source submits exchange async self-calls during launch
(`REACTOR/Transport.mo:447`), before the pump continuation at
`Scheduler.mo:338`. This establishes source-level submission order only; it
does not establish replica execution order, extra rounds or throughput.

Motoko callback entry also contains compiler/runtime work around the application
continuation: reply deserialization and continuation lookup at
`MO/codegen/compile.ml:10235–10270`, rejection/cleanup at `10273–10331`, and
message cleanup/possible GC at `10052–10085`. A source-level body timer omits
these surrounding costs just as an RSX controller span omits its executor tail.

## Counter0, Counter1 and observer coverage

The local IC linker reads its instrumented instruction counter and dispatches
counter type 0 or 1 (`IC/embedders/src/wasmtime_embedder/linker.rs:198–212`).
Counter0 returns `message_instructions_executed`; Counter1 adds already-recorded
call-context instructions (`system_api.rs:3226–3240`). Message instructions
include the previous deterministic-time-slicing slices (`1966–1969,3270–3281`).

Therefore Counter0 restarts for a new endpoint/callback execution, **not** on
`spawn`, local function return, Pending poll or a DTS slice. A self-call's callee
execution and its later reply callback are distinct entries. Counter1 follows
an IC call context, not a Rust task or workflow; it is unsuitable for subtracting
two samples across arbitrary migrating tasks and attributing the result to one
operation. Use Counter0 spans only within a synchronous execution/poll, and
whole-entry counters for totals.

The IC profiler was sent this exact production callback/export coverage list:

| Entry kind | Source / target | What whole-entry observation must include |
|---|---|---|
| Global timer export | `canister_global_timer`; `SDK/cdk-rsx-timers/src/global_timer.rs:29–79` | Selection, self-call setup, timer rearming, executor epilogue |
| Internal timer update | `canister_update <cdk-rsx internal> timer_executor`; `timer_executor.rs:20–28` | Authentication/ID decode, timer task handling, pump and queued future polling |
| Reactor continuation update | `canister_update reactor_turn`; `RRT/cdk-rsx-reactor/src/ic.rs:362–364` | Guard, codec, synchronous turn, reply, executor tail |
| Reactor inbound update | `canister_update reactor_receive`; `src/ic.rs:356–360` | Wrapper codec, admission/store scope, reply, executor tail |
| Application updates | Generated exports from `SDK/cdk-rsx-macros/src/export.rs:308–334` | Entire function, including context closure and subsequent task polls |
| Normal call reply/reject table target | `cdk_rsx::call::callback`; `call.rs:987–1023` | Raw reply/rejection copy plus awakened continuation and queue drain |
| Normal call cleanup table target | `cdk_rsx::call::cleanup`; `call.rs:1035–1082` | Trap recovery/cancellation and destructors; no ordinary task drain |
| Timer scope reply/reject table target | `cdk_rsx_timers::global_timer::timer_scope_callback`; `global_timer.rs:233–284` | Semaphore/task handling, retry handling, executor tail |
| Timer scope cleanup table target | `cdk_rsx_timers::global_timer::timer_scope_cleanup`; `global_timer.rs:310–337` | Rolled-back callback bookkeeping recovery and task disposal |

Source search found no other production `call_new`/`call_on_cleanup` callers in
the inspected SDK/RRT crates beyond normal Call and timers. The sys layer is a
wrapper; its one-way calls use deliberately invalid callback entries and no
cleanup (`SDK/cdk-rsx-sys/src/lib.rs:356–381`). Do not redirect an invalid
one-way index to a fabricated observer callback. Raw custom app/system-API
calls would require a new audit.

An observer should sample Counter0 after the original entry returns, without
subtracting a late body-start sample. This captures successful-entry setup and
executor work before that sample. It still excludes its own bookkeeping after
the sample and replica work outside Wasm. A trap prevents that execution's
observer state from committing; a later cleanup measurement does not recover
the trapped instructions. Label trap-free measurements and missing trapped
work explicitly. Never add Counter1 totals on top of per-entry Counter0 totals.

## Separate SDK edge: repeating zero interval

This does **not** describe Reactor's one-shot Timer0 path.

Motoko recurring timers with duration zero expire once
(`CORE/Timer.mo:53`; `MO/prelude/internals.mo:539–540`). RSX accepts zero in
`set_timer_interval` (`SDK/cdk-rsx-timers/src/lib.rs:112–133,201–207`). Successful
dispatch reschedules at `base + interval` (`global_timer.rs:8–15,208–216`). Once
the per-timer five-call cap is reached, it reschedules at `now + interval`
(`112–125`). With interval zero, the timer remains due, so global_timer can keep
skipping/rescheduling it until the dispatcher's instruction guard
(`47–57`) stops the loop or an IC limit intervenes. The serial variant also
accepts zero and can repeatedly queue the still-not-executed timer until the
global outstanding-call cap.

This is a concrete API-policy/edge mismatch inferred from code, not a measured
cost or explanation of the current benchmark. Reject zero repeating intervals
at registration, or explicitly give them one-shot semantics. Changing Reactor's
valid one-shot zero-delay wake is not required to fix this edge.
